"""Tests against the packaged replay fixtures using a real browser."""

import asyncio
import json
import os
from pathlib import Path
from threading import Event
import unittest

from playwright.async_api import Error as PlaywrightError

from browser_runtime import BrowserRuntime, launch
from mvp import CONTENT_TYPE, FIXTURES, Handler, ReplayService, api_handler, fetch, fixture_handler, running_server


CAMOUFOX_EXECUTABLE = os.getenv("REPLAY_CAMOUFOX_EXECUTABLE")
ENGINE = "camoufox" if CAMOUFOX_EXECUTABLE else "chromium"


async def launch_browser():
    if CAMOUFOX_EXECUTABLE:
        return await launch("stealth", executable=CAMOUFOX_EXECUTABLE)
    return await launch("chromium")


class ReplayTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        port = self.enterContext(running_server(0, fixture_handler(FIXTURES)))
        self.origin = f"http://127.0.0.1:{port}"
        baseline_path = Path(__file__).with_name(f"baseline.{ENGINE}.json")
        self.baseline = json.loads(baseline_path.read_text())

    async def test_http_output_matches_browser_and_does_not_start_it(self):
        runtime = BrowserRuntime(launch_browser, limit=2 * 1024**3)
        async with runtime:
            service = ReplayService(self.origin, runtime, self.baseline)
            status, fast_output = await service.render("static")
            self.assertEqual(status, 200)
            self.assertEqual(runtime.launches, 0)
            self.assertEqual(fast_output, await service.render_browser(f"{self.origin}/static"))
            self.assertEqual(service.stats()["http_hits"], 1)
            self.assertIn("e1", fast_output["refs"])

    async def test_access_restrictions_do_not_start_browser(self):
        async def unexpected_launch():
            self.fail("A denied fixture must stop before browser launch")

        async with BrowserRuntime(unexpected_launch) as runtime:
            service = ReplayService(self.origin, runtime, self.baseline)
            for fixture in ("denied", "challenge", "busy"):
                with self.subTest(fixture=fixture):
                    self.assertEqual((await service.render(fixture))[0], 422)
            self.assertEqual(service.stats()["blocked"], 3)
            self.assertEqual(service.stats()["browser_requests"], 0)

    async def test_parallel_fallback_reuses_browser_and_serves_stats(self):
        runtime = BrowserRuntime(launch_browser, limit=2 * 1024**3)
        async with runtime:
            service = ReplayService(self.origin, runtime, self.baseline)
            with running_server(0, api_handler(service, asyncio.get_running_loop())) as port:
                api = f"http://127.0.0.1:{port}"
                paths = ("/render/static", "/render/changed", "/render/dynamic")
                replies = await asyncio.gather(
                    *(asyncio.to_thread(fetch, api + path, timeout=30) for path in paths)
                )
                snapshots = [json.loads(reply.body)["snapshot"] for reply in replies]
                self.assertIn("Version 1", snapshots[0])
                self.assertIn("Version 2", snapshots[1])
                self.assertIn("Rendered by JavaScript", snapshots[2])
                stats = json.loads((await asyncio.to_thread(fetch, api + "/stats")).body)
                self.assertEqual(stats["requests"], 3)
                self.assertEqual(stats["http_hits"], 1)
                self.assertEqual(stats["browser_hits"], 2)
                self.assertEqual(stats["browser_share"], 2 / 3)
                self.assertEqual(stats["browser"]["launches"], 1)
                self.assertGreater(stats["browser"]["process_tree_rss_bytes"], 0)

    async def test_browser_contexts_isolate_storage_and_block_resources(self):
        runtime = BrowserRuntime(launch_browser, limit=2 * 1024**3)
        async with runtime:
            service = ReplayService(self.origin, runtime, self.baseline)
            async with runtime.context(service.origin) as context:
                page = await context.new_page()
                await page.goto(self.origin + "/static")
                await page.evaluate("localStorage.setItem('replay-probe', 'first')")
                async with page.expect_event(
                    "requestfailed", predicate=lambda request: request.resource_type == "image", timeout=5_000
                ):
                    await page.evaluate("(url) => { new Image().src = url; }", self.origin + "/static")
                received = Event()

                class OtherOrigin(Handler):
                    def do_GET(self):
                        received.set()
                        self.reply(200, CONTENT_TYPE, b"<h1>Unexpected navigation</h1>")

                with running_server(0, OtherOrigin) as port:
                    with self.assertRaises(PlaywrightError):
                        await page.goto(f"http://127.0.0.1:{port}/probe", timeout=5_000)
                    self.assertFalse(received.is_set())
            async with runtime.context(service.origin) as context:
                page = await context.new_page()
                await page.goto(self.origin + "/static")
                self.assertIsNone(await page.evaluate("localStorage.getItem('replay-probe')"))
            self.assertEqual(runtime.launches, 1)

    async def test_rss_and_idle_start_fresh_only_when_needed(self):
        runtime = BrowserRuntime(launch_browser, idle=0.05, limit=1, poll=0.01)
        async with runtime:
            service = ReplayService(self.origin, runtime, self.baseline)
            self.assertEqual((await service.render("dynamic"))[0], 200)
            self.assertEqual(runtime.rss_closures, 1)
            self.assertIsNone(runtime.instance)
            runtime.limit = 2 * 1024**3
            self.assertEqual((await service.render("dynamic"))[0], 200)
            async with runtime.condition:
                await asyncio.wait_for(runtime.condition.wait_for(lambda: runtime.instance is None), 8)
            self.assertEqual(runtime.idle_closures, 1)
            self.assertEqual(runtime.launches, 2)


if __name__ == "__main__":
    unittest.main()
