"""Unit tests for device profiles, the policy session contract and warmup."""

import unittest

import device_profile
import session
from browser_runtime import BrowserRuntime, launch


class DeviceProfileTests(unittest.TestCase):
    def test_identities_are_coherent_across_os_profiles(self):
        for seed in range(300):
            identity = device_profile.generate_identity(seed=seed)
            device_profile.validate_identity(identity)

    def test_identity_is_reproducible_from_seed(self):
        self.assertEqual(
            device_profile.generate_identity(seed=42), device_profile.generate_identity(seed=42)
        )

    def test_cross_profile_mixing_is_rejected(self):
        identity = device_profile.generate_identity(seed=1, os_name="windows")
        identity["platform"] = "MacIntel"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(identity)

        identity = device_profile.generate_identity(seed=2, os_name="windows")
        identity["webgl"]["renderer"] = "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(identity)

        identity = device_profile.generate_identity(seed=3, os_name="macos")
        identity["timezone"] = "Asia/Shanghai"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(identity)

        identity = device_profile.generate_identity(seed=4, os_name="linux")
        identity["fonts"] = ["Segoe UI", "Calibri"]
        with self.assertRaises(ValueError):
            device_profile.validate_identity(identity)

    def test_init_script_carries_the_whole_identity(self):
        identity = device_profile.generate_identity(seed=9)
        script = device_profile.init_script(identity)
        for field in ("user_agent", "timezone", "locale", "hardware_concurrency", "audio_seed"):
            self.assertIn(str(identity[field]), script)


class SessionTests(unittest.TestCase):
    def test_policy_maps_to_backend(self):
        self.assertEqual(session.POLICY_BACKENDS, {"economy": "obscura_forged", "stealth": "camoufox"})
        self.assertEqual(session.SessionManager("economy").backend, "obscura_forged")
        self.assertEqual(session.SessionManager("stealth").backend, "camoufox")

    def test_default_ttl_is_forty_minutes(self):
        self.assertEqual(session.SESSION_TTL_SECONDS, 40 * 60)
        manager = session.SessionManager("economy")
        self.assertEqual(manager.current().ttl, 2400)

    def test_result_fields_carry_the_required_contract(self):
        manager = session.SessionManager("economy")
        current = manager.current()
        fields = current.result_fields(challenge_detected=True)
        self.assertEqual(fields["backend_used"], "obscura_forged")
        self.assertEqual(fields["session_id"], current.session_id)
        self.assertEqual(fields["identity_hash"], current.identity_hash)
        self.assertTrue(fields["challenge_detected"])
        self.assertEqual(len(current.identity_hash), 64)

    def test_expiry_rebuilds_identity_proxy_and_cookies(self):
        now = [1000.0]
        manager = session.SessionManager(
            "economy",
            proxies=["http://a:b@1.1.1.1:8080", "http://2.2.2.2:3128"],
            clock=lambda: now[0],
        )
        first = manager.current()
        first.cookies = [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]
        self.assertIs(manager.current(), first)
        now[0] += first.ttl + 1
        second = manager.current()
        self.assertEqual(second.rebuild_reason, "expired")
        self.assertNotEqual(first.identity, second.identity)
        self.assertNotEqual(first.identity_hash, second.identity_hash)
        self.assertNotEqual(first.session_id, second.session_id)
        self.assertNotEqual(first.proxy, second.proxy)
        self.assertEqual(second.cookies, [])
        self.assertFalse(second.warmed)
        self.assertEqual(second.backend, "obscura_forged")
        self.assertEqual(second.policy, "economy")
        self.assertEqual(manager.rebuilds, 1)

    def test_challenge_403_and_captcha_burn_and_rebuild_same_backend(self):
        for status, headers, body in (
            (403, None, b"<html>nope</html>"),
            (200, {"cf-mitigated": "challenge"}, b""),
            (200, None, b"<title>Just a moment...</title>"),
            (200, None, b'<div class="cf-turnstile"></div>'),
        ):
            with self.subTest(status=status, headers=headers, body=body):
                manager = session.SessionManager("stealth", proxies=["http://1.1.1.1:8080"])
                before = manager.current()
                before.cookies = [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]
                self.assertIsNotNone(manager.observe(status=status, headers=headers, body=body))
                after = manager.current()
                self.assertIsNot(after, before)
                self.assertEqual(after.rebuild_reason, f"burned:{before.burned}")
                self.assertEqual(after.backend, "camoufox")
                self.assertEqual(after.policy, "stealth")
                self.assertEqual(after.cookies, [])

    def test_three_consecutive_burns_raise_blocked_challenge(self):
        manager = session.SessionManager("economy", proxies=["http://1.1.1.1:8080"])
        backends = set()
        for attempt in range(3):
            current = manager.current()
            backends.add(current.backend)
            self.assertIsNotNone(manager.observe(status=403))
        backends.add(manager.backend)
        self.assertEqual(backends, {"obscura_forged"})
        self.assertTrue(manager.blocked)
        with self.assertRaises(session.BlockedChallenge) as caught:
            manager.current()
        self.assertEqual(caught.exception.code, "BLOCKED_CHALLENGE")
        self.assertEqual(manager.consecutive_burns, 3)
        self.assertEqual(manager.backend, "obscura_forged")

    def test_backend_never_switches_across_rebuilds(self):
        for policy, backend in (("economy", "obscura_forged"), ("stealth", "camoufox")):
            with self.subTest(policy=policy):
                manager = session.SessionManager(policy)
                observed = [manager.current().backend]
                for _ in range(2):
                    manager.observe(status=403)
                    observed.append(manager.current().backend)
                self.assertEqual(set(observed), {backend})
                manager.observe(status=403)
                with self.assertRaises(session.BlockedChallenge):
                    manager.current()
                self.assertEqual(manager.backend, backend)

    def test_clean_response_resets_consecutive_burns(self):
        manager = session.SessionManager("economy")
        manager.current()
        manager.observe(status=403)
        manager.current()
        manager.observe(status=403)
        self.assertEqual(manager.consecutive_burns, 2)
        self.assertIsNone(manager.observe(status=200, body=b"<h1>ok</h1>"))
        self.assertEqual(manager.consecutive_burns, 0)
        manager.current()
        manager.observe(status=403)
        self.assertFalse(manager.blocked)
        self.assertEqual(manager.current().backend, "obscura_forged")

    def test_clean_response_does_not_burn(self):
        manager = session.SessionManager("economy")
        current = manager.current()
        self.assertIsNone(manager.observe(status=200, headers={"content-type": "text/html"}, body=b"<h1>ok</h1>"))
        self.assertIs(manager.current(), current)

    def test_proxy_entries_parse_credentials_and_rotate(self):
        self.assertEqual(
            session.parse_proxy("http://user:p%40ss@10.0.0.1:8080"),
            {"server": "http://10.0.0.1:8080", "username": "user", "password": "p@ss"},
        )
        rotator = session.ProxyRotator(["http://1.1.1.1:80", "http://2.2.2.2:80"])
        self.assertEqual(rotator.next()["server"], "http://1.1.1.1:80")
        self.assertEqual(rotator.next()["server"], "http://2.2.2.2:80")
        self.assertEqual(rotator.next()["server"], "http://1.1.1.1:80")

    def test_unknown_policy_is_rejected(self):
        for policy in ("fast", "l4", "obscura"):
            with self.subTest(policy=policy):
                with self.assertRaises(ValueError):
                    session.SessionManager(policy)

    def test_warmup_urls_cover_home_and_about(self):
        self.assertEqual(
            session.warmup_urls("https://shop.example.com/api/items?page=2"),
            ["https://shop.example.com/", "https://shop.example.com/about"],
        )
        self.assertEqual(session.warmup_urls("not a url"), [])


class FakePage:
    def __init__(self, context):
        self.context = context
        self.closed = False

    async def goto(self, url, **kwargs):
        self.context.visited.append(url)
        return None

    async def close(self):
        self.closed = True


class FakeContext:
    def __init__(self):
        self.injected = []
        self.visited = []

    async def add_cookies(self, cookies):
        self.injected = list(cookies)

    async def cookies(self):
        return [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]

    async def new_page(self):
        return FakePage(self)

    async def route(self, *args, **kwargs):
        pass

    async def route_web_socket(self, *args, **kwargs):
        pass

    async def close(self):
        pass


class FakeInstance:
    policy = "stealth"
    backend = "camoufox"
    no_viewport = False
    context_limit = None

    def __init__(self):
        self.contexts = []

    async def new_context(self, **kwargs):
        context = FakeContext()
        self.contexts.append((kwargs, context))
        return context

    async def close(self):
        pass

    def rss(self):
        return 1024

    def is_connected(self):
        return True


class RuntimeSessionTests(unittest.IsolatedAsyncioTestCase):
    async def test_runtime_rebuilds_browser_on_burn_and_expiry(self):
        now = [500.0]
        sessions = session.SessionManager(
            "stealth",
            proxies=["http://1.1.1.1:80", "http://2.2.2.2:80"],
            clock=lambda: now[0],
        )
        instances = []

        async def opener():
            instance = FakeInstance()
            instances.append(instance)
            return instance

        runtime = BrowserRuntime(opener, sessions=sessions, poll=10)
        async with runtime:
            async with runtime.context(("http", "example.com")) as _:
                pass
            first_session = sessions.session
            self.assertEqual(runtime.launches, 1)
            self.assertEqual(len(first_session.cookies), 1)

            async with runtime.context(("http", "example.com")) as _:
                pass
            # Same session: the stored cookie is injected into the new context.
            injected = instances[0].contexts[1][1].injected
            self.assertEqual(injected, first_session.cookies)

            runtime.burn_session("challenge")
            rebuilt = sessions.current()
            self.assertNotEqual(rebuilt.identity, first_session.identity)
            self.assertNotEqual(rebuilt.proxy, first_session.proxy)
            self.assertEqual(rebuilt.cookies, [])
            self.assertEqual(rebuilt.backend, "camoufox")
            async with runtime.context(("http", "example.com")) as _:
                pass
            self.assertEqual(runtime.launches, 2)

            now[0] += 41 * 60
            expired = sessions.current()
            self.assertEqual(expired.rebuild_reason, "expired")
            self.assertEqual(expired.cookies, [])
            async with runtime.context(("http", "example.com")) as _:
                pass
            self.assertEqual(runtime.launches, 3)
            stats = runtime.stats()["session"]
            self.assertEqual(stats["backend"], "camoufox")
            self.assertEqual(stats["rebuilds"], 2)

    async def test_warmup_visits_home_and_about_once_per_session(self):
        sessions = session.SessionManager("stealth", proxies=["http://1.1.1.1:80"])
        instances = []

        async def opener():
            instance = FakeInstance()
            instances.append(instance)
            return instance

        runtime = BrowserRuntime(opener, sessions=sessions, poll=10)
        async with runtime:
            sessions.current()
            self.assertTrue(sessions.needs_warmup())
            visited = await runtime.warmup("https://shop.example.com/api/items")
            self.assertEqual(visited, ["https://shop.example.com/", "https://shop.example.com/about"])
            self.assertEqual(instances[0].contexts[0][1].visited, visited)
            self.assertFalse(sessions.needs_warmup())

            self.assertEqual(await runtime.warmup("https://shop.example.com/api/items"), [])
            self.assertEqual(len(instances[0].contexts), 1)

            runtime.burn_session("challenge")
            sessions.current()
            self.assertTrue(sessions.needs_warmup())
            await runtime.warmup("https://shop.example.com/api/items")
            self.assertEqual(len(instances[1].contexts), 1)


class LaunchTests(unittest.IsolatedAsyncioTestCase):
    async def test_backends_do_not_fall_back_to_each_other(self):
        with self.assertRaises(ValueError):
            await launch("economy", executable=None)
        with self.assertRaises(ValueError):
            await launch("stealth", executable=None)
        for policy in ("fast", "auto"):
            with self.assertRaises(ValueError):
                await launch(policy, executable="/bin/true")


if __name__ == "__main__":
    unittest.main()
