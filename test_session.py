"""Unit tests for identity coherence and the single-session renderer contract."""

import asyncio
import unittest

import fingerprint
import session
from browser_runtime import BrowserRuntime, launch


class FingerprintTests(unittest.TestCase):
    def test_identities_are_coherent_across_os_profiles(self):
        for seed in range(300):
            identity = fingerprint.generate_identity(seed=seed)
            fingerprint.validate_identity(identity)

    def test_identity_is_reproducible_from_seed(self):
        self.assertEqual(fingerprint.generate_identity(seed=42), fingerprint.generate_identity(seed=42))

    def test_cross_profile_mixing_is_rejected(self):
        identity = fingerprint.generate_identity(seed=1, os_name="windows")
        identity["platform"] = "MacIntel"
        with self.assertRaises(ValueError):
            fingerprint.validate_identity(identity)

        identity = fingerprint.generate_identity(seed=2, os_name="windows")
        identity["webgl"]["renderer"] = "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)"
        with self.assertRaises(ValueError):
            fingerprint.validate_identity(identity)

        identity = fingerprint.generate_identity(seed=3, os_name="macos")
        identity["timezone"] = "Asia/Shanghai"
        with self.assertRaises(ValueError):
            fingerprint.validate_identity(identity)

        identity = fingerprint.generate_identity(seed=4, os_name="linux")
        identity["fonts"] = ["Segoe UI", "Calibri"]
        with self.assertRaises(ValueError):
            fingerprint.validate_identity(identity)

    def test_init_script_carries_the_whole_identity(self):
        identity = fingerprint.generate_identity(seed=9)
        script = fingerprint.init_script(identity)
        for field in ("user_agent", "timezone", "locale", "hardware_concurrency", "audio_noise_seed"):
            self.assertIn(str(identity[field]), script)


class SessionTests(unittest.TestCase):
    def test_ttl_sits_between_30_and_45_minutes(self):
        manager = session.SessionManager("fast")
        for _ in range(100):
            current = manager.build()
            self.assertTrue(1800 <= current.ttl <= 2700, current.ttl)

    def test_expiry_rebuilds_identity_proxy_and_cookies(self):
        now = [1000.0]
        manager = session.SessionManager(
            "fast", proxies=["http://a:b@1.1.1.1:8080", "http://2.2.2.2:3128"], clock=lambda: now[0]
        )
        first = manager.current()
        first.cookies = [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]
        self.assertIs(manager.current(), first)
        now[0] += first.ttl + 1
        second = manager.current()
        self.assertEqual(second.rebuild_reason, "expired")
        self.assertNotEqual(first.identity, second.identity)
        self.assertNotEqual(first.proxy, second.proxy)
        self.assertEqual(second.cookies, [])
        self.assertEqual(second.backend, "obscura")
        self.assertEqual(second.mode, "fast")
        self.assertEqual(manager.rebuilds, 1)

    def test_challenge_403_and_captcha_burn_and_rebuild_same_backend(self):
        manager = session.SessionManager("stealth", proxies=["http://1.1.1.1:8080"])
        for status, headers, body in (
            (403, None, b"<html>nope</html>"),
            (200, {"cf-mitigated": "challenge"}, b""),
            (200, None, b"<title>Just a moment...</title>"),
            (200, None, b'<div class="cf-turnstile"></div>'),
        ):
            with self.subTest(status=status, headers=headers, body=body):
                before = manager.current()
                before.cookies = [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]
                self.assertIsNotNone(manager.observe(status=status, headers=headers, body=body))
                after = manager.current()
                self.assertIsNot(after, before)
                self.assertEqual(after.rebuild_reason, f"burned:{before.burned}")
                self.assertEqual(after.backend, "camoufox")
                self.assertEqual(after.mode, "stealth")
                self.assertEqual(after.cookies, [])

    def test_clean_response_does_not_burn(self):
        manager = session.SessionManager("fast")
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

    def test_unknown_mode_is_rejected(self):
        with self.assertRaises(ValueError):
            session.SessionManager("l4")


class FakeContext:
    def __init__(self):
        self.injected = []

    async def add_cookies(self, cookies):
        self.injected = list(cookies)

    async def cookies(self):
        return [{"name": "sid", "value": "1", "domain": "example.com", "path": "/"}]

    async def route(self, *args, **kwargs):
        pass

    async def route_web_socket(self, *args, **kwargs):
        pass

    async def close(self):
        pass


class FakeInstance:
    mode = "stealth"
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

        runtime = BrowserRuntime(opener, sessions=sessions, mode="stealth", poll=10)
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

            now[0] += 46 * 60
            expired = sessions.current()
            self.assertEqual(expired.rebuild_reason, "expired")
            self.assertEqual(expired.cookies, [])
            async with runtime.context(("http", "example.com")) as _:
                pass
            self.assertEqual(runtime.launches, 3)
            stats = runtime.stats()["session"]
            self.assertEqual(stats["backend"], "camoufox")
            self.assertEqual(stats["rebuilds"], 2)


class LaunchTests(unittest.IsolatedAsyncioTestCase):
    async def test_backends_do_not_fall_back_to_each_other(self):
        with self.assertRaises(ValueError):
            await launch("fast", executable=None)
        with self.assertRaises(ValueError):
            await launch("stealth", executable=None)
        with self.assertRaises(ValueError):
            await launch("auto", executable="/bin/true")


if __name__ == "__main__":
    unittest.main()
