"""Lifecycle for one isolated renderer browser (economy=obscura_forged, stealth=camoufox)."""

import asyncio
from contextlib import asynccontextmanager, suppress
import json
import os
from urllib.parse import urlsplit

import psutil
from playwright.async_api import Error as PlaywrightError, async_playwright

from obscura_forged_runner import ObscuraForgedRunner
from session import warmup_urls


class ChromiumRunner:
    """Plain Chromium for tests, recording and tooling; not a server backend."""

    backend = "chromium"

    def __init__(self, browser):
        self.browser = browser

    async def new_context(self, *, identity=None, proxy=None, **kwargs):
        if proxy is not None:
            kwargs["proxy"] = proxy
        return await self.browser.new_context(**kwargs)

    def is_connected(self):
        return self.browser.is_connected()

    async def close(self):
        with suppress(PlaywrightError, TimeoutError):
            await asyncio.wait_for(self.browser.close(), 8)

    def rss(self):
        return None


class LaunchedBrowser:
    def __init__(self, driver, runner, *, policy, backend, process=None, no_viewport=False, context_limit=None):
        self.driver = driver
        self.runner = runner
        self.policy = policy
        self.backend = backend
        self.process = process
        self.no_viewport = no_viewport
        self.context_limit = context_limit

    @property
    def obscura(self):
        return self.runner if self.policy == "economy" else None

    async def new_context(self, *, session=None, identity=None, proxy=None, **kwargs):
        if session is not None:
            identity = session.identity if identity is None else identity
            proxy = session.proxy if proxy is None else proxy
        return await self.runner.new_context(identity=identity, proxy=proxy, **kwargs)

    def is_connected(self):
        return self.runner.is_connected()

    async def close(self):
        try:
            await self.runner.close()
        finally:
            await self.driver.stop()

    def rss(self):
        children = set()
        if self.process is not None:
            with suppress(psutil.Error):
                with self.process.oneshot():
                    children.update(self.process.children(recursive=True))
        total = 0
        for process in children:
            with suppress(psutil.NoSuchProcess, psutil.AccessDenied):
                total += process.memory_info().rss
        runner_rss = self.runner.rss()
        if runner_rss:
            total += runner_rss
        return total if (children or runner_rss) else None


async def launch(
    policy="economy",
    *,
    executable=None,
    identity=None,
    proxy=None,
    connections=1,
    cdp_port=None,
    stealth=True,
    webgl=None,
):
    """Launch the backend of one policy: economy (obscura_forged) or stealth (camoufox).

    ``chromium`` is a plain browser for recording and tooling only. There is no
    cross-backend fallback: if the requested backend cannot start, the error is
    raised to the caller.
    """
    if policy not in {"economy", "stealth", "chromium"}:
        raise ValueError(f"Unknown policy {policy!r}; expected economy, stealth or chromium")
    process = psutil.Process()
    existing = set(process.children())
    driver = await async_playwright().start()
    runner = None
    try:
        children = set(process.children()) - existing
        driver_process = children.pop() if len(children) == 1 else None
        if policy == "economy":
            if executable is None:
                raise ValueError("Economy policy requires the Obscura executable")
            runner = await ObscuraForgedRunner.launch(
                driver, str(executable), stealth=stealth, connections=connections,
                identity=identity, proxy=proxy, webgl=webgl,
            )
        elif policy == "stealth":
            if executable is None:
                raise ValueError("Stealth policy requires the Camoufox executable")
            from camoufox_runner import CamoufoxRunner
            runner = await CamoufoxRunner.launch(
                driver, executable, identity=identity, proxy=proxy
            )
        else:
            options = {"headless": True}
            if cdp_port is not None:
                if not 0 < cdp_port < 65_536:
                    raise ValueError("Invalid CDP port")
                options["args"] = [f"--remote-debugging-port={cdp_port}"]
            runner = ChromiumRunner(await driver.chromium.launch(**options))
        return LaunchedBrowser(
            driver,
            runner,
            policy=policy,
            backend=runner.backend,
            process=driver_process,
            no_viewport=policy == "stealth",
            context_limit=1 if policy == "stealth" else None,
        )
    except BaseException:
        try:
            if runner is not None:
                await runner.close()
        finally:
            await driver.stop()
        raise


def instance_connected(instance):
    check = getattr(instance, "is_connected", None)
    return check() if check is not None else instance.browser.is_connected()


class BrowserRuntime:
    def __init__(
        self,
        opener,
        *,
        idle=120,
        limit=256 * 1024**2,
        poll=1,
        contexts=4,
        restart_contexts=0,
        restart_seconds=0,
        sessions=None,
        policy=None,
    ):
        self.opener = opener
        self.sessions = sessions
        self.policy = policy if policy is not None else (sessions.policy if sessions is not None else None)
        self.idle = idle
        self.limit = limit
        self.poll = poll
        self.contexts = contexts
        self.restart_contexts = restart_contexts
        self.restart_seconds = restart_seconds
        self.contexts_closed = 0
        self.launched_at = None
        self.launch_generation = None
        self.restart_closures = 0
        self.condition = asyncio.Condition()
        self.instance = None
        self.checker = None
        self.active = 0
        self.recycling = False
        self.closing = False
        self.last_idle = 0.0
        self.launches = 0
        self.idle_closures = 0
        self.rss_closures = 0
        self.last_rss = None
        self.peak_rss = 0

    async def __aenter__(self):
        self.checker = asyncio.create_task(self.monitor())
        return self

    async def __aexit__(self, *_):
        async with self.condition:
            self.closing = True
            self.checker.cancel()
            self.condition.notify_all()
            await self.condition.wait_for(lambda: self.active == 0)
            await self.stop()
        with suppress(asyncio.CancelledError):
            await self.checker

    @property
    def session(self):
        return self.sessions.session if self.sessions is not None else None

    def observe(self, status=None, headers=None, body=b""):
        """Report a response to the session; a burn rebuilds on the next render."""
        if self.sessions is None:
            return None
        return self.sessions.observe(status, headers, body)

    def burn_session(self, reason):
        if self.sessions is None:
            return False
        return self.sessions.burn(reason)

    async def _launch(self):
        self.instance = await self.opener()
        self.launches += 1
        self.contexts_closed = 0
        self.launched_at = asyncio.get_running_loop().time()
        self.launch_generation = self.sessions.generation if self.sessions is not None else None
        self.sample()

    async def _drop_stale_session(self):
        if self.sessions is None or self.instance is None or self.active:
            return
        if self.launch_generation != self.sessions.generation:
            await self.stop()

    async def warm(self):
        async with self.condition:
            await self.condition.wait_for(self.can_open_context)
            if self.closing:
                raise RuntimeError("Browser runtime is closing")
            await self._drop_stale_session()
            if self.instance is None:
                now = asyncio.get_running_loop().time()
                await self._launch()
                self.last_idle = now

    async def stop(self):
        # Callers hold the condition and have drained the active contexts.
        instance = self.instance
        self.instance = None
        self.recycling = False
        self.last_rss = None
        self.launched_at = None
        self.launch_generation = None
        self.contexts_closed = 0
        try:
            if instance is not None:
                await instance.close()
        finally:
            self.condition.notify_all()

    def sample(self):
        try:
            self.last_rss = self.instance.rss()
        except psutil.Error:
            self.last_rss = None
        if self.last_rss is not None:
            self.peak_rss = max(self.peak_rss, self.last_rss)
            self.recycling |= self.last_rss >= self.limit

    def should_restart(self, now):
        if self.instance is None:
            return False
        if self.restart_contexts and self.contexts_closed >= self.restart_contexts:
            return True
        return (
            bool(self.restart_seconds)
            and self.launched_at is not None
            and now - self.launched_at >= self.restart_seconds
        )

    async def monitor(self):
        while True:
            await asyncio.sleep(self.poll)
            async with self.condition:
                if self.instance is None:
                    continue
                self.sample()
                if self.active:
                    continue
                now = asyncio.get_running_loop().time()
                if self.recycling:
                    self.rss_closures += 1
                    await self.stop()
                elif self.should_restart(now):
                    self.restart_closures += 1
                    await self.stop()
                elif now - self.last_idle >= self.idle:
                    self.idle_closures += 1
                    await self.stop()

    def can_open_context(self):
        limit = self.contexts
        # The legacy Gecko worker can stall when opening a page in a second context.
        if self.instance is not None and self.instance.context_limit is not None:
            limit = min(limit, self.instance.context_limit)
        return self.closing or (not self.recycling and self.active < limit)

    @asynccontextmanager
    async def slot(self):
        """Reserve a concurrency slot and make sure a browser instance exists."""
        async with self.condition:
            await self.condition.wait_for(self.can_open_context)
            if self.closing:
                raise RuntimeError("Browser runtime is closing")
            await self._drop_stale_session()
            if self.instance is not None and not instance_connected(self.instance):
                if self.active:
                    raise RuntimeError("The browser closed with active contexts")
                await self.stop()
            if self.instance is None:
                await self._launch()
            self.active += 1
        try:
            yield self.instance
        finally:
            async with self.condition:
                self.active -= 1
                self.sample()
                if self.active == 0:
                    now = asyncio.get_running_loop().time()
                    self.last_idle = now
                    if self.recycling:
                        self.rss_closures += 1
                        await self.stop()
                    elif self.should_restart(now):
                        self.restart_closures += 1
                        await self.stop()
                self.condition.notify_all()

    async def warmup(self, url):
        """Visit the target site's homepage/about before the session's first call."""
        if self.sessions is None or not self.sessions.needs_warmup():
            return []
        targets = warmup_urls(url)
        if not targets:
            return []
        parts = urlsplit(url)
        origin = (parts.scheme, parts.netloc)
        visited = []
        async with self.context(origin) as context:
            for target in targets:
                page = await context.new_page()
                try:
                    await page.goto(target, timeout=15_000)
                    visited.append(target)
                finally:
                    with suppress(PlaywrightError):
                        await page.close()
        if self.sessions.session is not None and self.sessions.session.burned is None:
            self.sessions.mark_warmed()
        return visited

    @asynccontextmanager
    async def context(self, origin, *, inspect_document=None):
        session = self.sessions.current() if self.sessions is not None else None
        async with self.slot() as instance:
            # Older Gecko protocols reject newer Playwright viewport fields.
            context = await instance.new_context(
                session=session, service_workers="block", no_viewport=instance.no_viewport
            )
            if session is not None and session.cookies:
                with suppress(PlaywrightError):
                    await context.add_cookies(session.cookies)
            request_context = None
            try:
                if instance.policy == "economy":
                    # Using the browser context's HTTP client waits on CDP during
                    # a paused Obscura navigation. An independent client can
                    # fetch and inspect the response before the browser sees it.
                    request_context = await instance.driver.request.new_context()

                async def filter_request(route):
                    url = urlsplit(route.request.url)
                    if (url.scheme, url.netloc) != origin or route.request.resource_type in {
                        "image", "media", "font",
                    }:
                        await route.abort()
                        return
                    if inspect_document is None and request_context is None:
                        await route.continue_()
                        return
                    # Playwright only invokes the route for the first URL in
                    # a redirect chain. Stop redirects before a second request.
                    try:
                        if request_context is None:
                            response = await route.fetch(
                                max_redirects=0,
                                headers={**route.request.headers, "accept-encoding": "identity"},
                            )
                        else:
                            response = await request_context.fetch(
                                route.request, max_redirects=0, timeout=12_000
                            )
                        try:
                            if session is not None:
                                session.observe(status=response.status, headers=response.headers)
                            if 300 <= response.status < 400 and response.status != 304:
                                await route.abort()
                            elif (
                                inspect_document is not None
                                and route.request.resource_type == "document"
                                and await inspect_document(response)
                            ):
                                if session is not None:
                                    session.burn("challenge")
                                await route.fulfill(
                                    status=response.status,
                                    headers={"cf-mitigated": "challenge"},
                                    body="",
                                )
                            else:
                                headers = {
                                    key: value
                                    for key, value in response.headers.items()
                                    if key.lower() not in ("content-encoding", "content-length")
                                }
                                await route.fulfill(
                                    status=response.status,
                                    headers=headers,
                                    body=await response.body(),
                                )
                        finally:
                            await response.dispose()
                    except (PlaywrightError, ValueError):
                        with suppress(PlaywrightError):
                            await route.abort()

                if inspect_document is not None or request_context is not None:
                    async def close_websocket(socket):
                        await socket.close()

                    await context.route_web_socket("**/*", close_websocket)
                await context.route("**/*", filter_request)
                yield context
            finally:
                self.sample()
                try:
                    if session is not None:
                        with suppress(PlaywrightError):
                            session.cookies = await context.cookies()
                    await context.close()
                finally:
                    if request_context is not None:
                        await request_context.dispose()
                    self.contexts_closed += 1

    def stats(self):
        return {
            "launches": self.launches,
            "running": self.instance is not None,
            "active_contexts": self.active,
            "process_tree_rss_bytes": self.last_rss,
            "peak_rss_bytes": self.peak_rss,
            "idle_closures": self.idle_closures,
            "rss_closures": self.rss_closures,
            "restart_closures": self.restart_closures,
            "session": self.sessions.stats() if self.sessions is not None else None,
        }


async def serve(port: int):
    browser = await launch("chromium", cdp_port=port)
    print(json.dumps({"cdp": f"http://127.0.0.1:{port}", "pid": os.getpid()}), flush=True)
    try:
        await asyncio.Event().wait()
    finally:
        await browser.close()


def main():
    import argparse

    parser = argparse.ArgumentParser(description="Expose a script-drivable Chromium over CDP.")
    parser.add_argument("--cdp-port", type=int, default=9334)
    args = parser.parse_args()
    try:
        asyncio.run(serve(args.cdp_port))
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
