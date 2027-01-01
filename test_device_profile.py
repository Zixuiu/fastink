"""Unit tests for the device profile system and the identity derived from it."""

import contextlib
import copy
import io
import json
import os
import tempfile
import unittest

import device_profile
import fingerprint


class ProfileGenerationTests(unittest.TestCase):
    def test_300_generated_profiles_are_self_consistent(self):
        seen_os = set()
        for seed in range(300):
            profile = device_profile.generate_profile(seed=seed)
            device_profile.validate_profile(profile)
            seen_os.add(profile["os"])
            spec = device_profile.OS_SPECS[profile["os"]]
            allowed_gpus = [(gpu[0], gpu[1]) for gpu in spec["gpus"]]
            self.assertIn((profile["webgl_vendor"], profile["webgl_renderer"]), allowed_gpus)
            allowed_screens = [screen[:4] for screen in spec["screens"]]
            screen = profile["screen"]
            self.assertIn((screen["width"], screen["height"], screen["availHeight"], screen["dpr"]), allowed_screens)
            self.assertIn(profile["timezone"], device_profile.LOCALES[profile["locale"]][1])
            self.assertEqual(profile["fonts"], device_profile._fonts_for(profile["os"], profile["locale"]))
            self.assertTrue(set(device_profile.REQUIRED_KEYS) <= set(profile))
            self.assertEqual(len(profile["fonts"]), len(set(profile["fonts"])))
        self.assertEqual(seen_os, {"windows", "macos", "linux"})

    def test_profile_is_reproducible_from_seed(self):
        self.assertEqual(
            device_profile.generate_profile(seed=42),
            device_profile.generate_profile(seed=42),
        )

    def test_os_pinning_stays_in_os_tables(self):
        for os_name in ("windows", "macos", "linux"):
            for seed in range(20):
                profile = device_profile.generate_profile(seed=seed, os_name=os_name)
                self.assertEqual(profile["os"], os_name)
                device_profile.validate_profile(profile)

    def test_bad_os_is_rejected(self):
        with self.assertRaises(ValueError):
            device_profile.generate_profile(seed=1, os_name="beos")


class ProfileValidationTests(unittest.TestCase):
    def setUp(self):
        self.profiles = {
            name: device_profile.generate_profile(seed=seed, os_name=name)
            for name, seed in (("windows", 11), ("macos", 12), ("linux", 13))
        }

    def assert_rejected(self, profile, message=None):
        with self.assertRaises(ValueError) as caught:
            device_profile.validate_profile(profile)
        if message:
            self.assertIn(message, str(caught.exception))

    def test_cross_os_mixing_is_rejected(self):
        windows = copy.deepcopy(self.profiles["windows"])
        windows["ua"] = self.profiles["macos"]["ua"]
        self.assert_rejected(windows, "ua")

        windows = copy.deepcopy(self.profiles["windows"])
        windows["platform"] = "MacIntel"
        self.assert_rejected(windows, "platform")

        windows = copy.deepcopy(self.profiles["windows"])
        macos = self.profiles["macos"]
        windows["webgl_vendor"] = macos["webgl_vendor"]
        windows["webgl_renderer"] = macos["webgl_renderer"]
        self.assert_rejected(windows, "WebGL")

        windows = copy.deepcopy(self.profiles["windows"])
        windows["webgl_renderer"] = "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)"
        self.assert_rejected(windows)

        windows = copy.deepcopy(self.profiles["windows"])
        macos = self.profiles["macos"]
        windows["webgl_vendor"] = macos["webgl_vendor"]
        windows["webgl_renderer"] = macos["webgl_renderer"]
        windows["hardware_concurrency"] = macos["hardware_concurrency"]
        windows["ua_client_hints"]["Sec-CH-UA-Arch"] = macos["ua_client_hints"]["Sec-CH-UA-Arch"]
        windows["ua_client_hints"]["Sec-CH-UA-Bitness"] = macos["ua_client_hints"]["Sec-CH-UA-Bitness"]
        self.assert_rejected(windows)

        windows = copy.deepcopy(self.profiles["windows"])
        windows["fonts"] = self.profiles["linux"]["fonts"]
        self.assert_rejected(windows, "font")

        linux = copy.deepcopy(self.profiles["linux"])
        linux["webgl_vendor"] = self.profiles["macos"]["webgl_vendor"]
        linux["webgl_renderer"] = self.profiles["macos"]["webgl_renderer"]
        self.assert_rejected(linux, "WebGL")

    def test_locale_timezone_font_mixing_is_rejected(self):
        profile = copy.deepcopy(self.profiles["windows"])
        profile["timezone"] = "Asia/Shanghai"
        self.assert_rejected(profile, "timezone")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["locale"] = "zh-CN"
        profile["timezone"] = "Asia/Shanghai"
        profile["languages"] = ["zh-CN", "zh"]
        self.assert_rejected(profile, "font")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["languages"] = ["en-US", "fr"]
        self.assert_rejected(profile, "languages")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["locale"] = "zh-CN"
        profile["timezone"] = "Asia/Shanghai"
        profile["languages"] = ["zh-CN", "zh"]
        profile["fonts"] = device_profile._fonts_for("windows", "zh-CN")
        device_profile.validate_profile(profile)

    def test_screen_mixing_is_rejected(self):
        profile = copy.deepcopy(self.profiles["windows"])
        macos_screen = self.profiles["macos"]["screen"]
        profile["screen"] = copy.deepcopy(macos_screen)
        self.assert_rejected(profile, "screen")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["screen"]["availWidth"] = profile["screen"]["width"] - 100
        self.assert_rejected(profile, "availWidth")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["screen"]["availHeight"] = profile["screen"]["height"] + 100
        self.assert_rejected(profile, "availHeight")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["screen"]["dpr"] = 3.0
        self.assert_rejected(profile, "screen")

    def test_client_hint_mixing_is_rejected(self):
        profile = copy.deepcopy(self.profiles["windows"])
        profile["ua_client_hints"]["Sec-CH-UA"] = profile["ua_client_hints"]["Sec-CH-UA"].replace(
            "Google Chrome", "Chromium"
        )
        self.assert_rejected(profile, "Sec-CH-UA")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["ua_client_hints"]["Sec-CH-UA-Platform"] = '"macOS"'
        self.assert_rejected(profile, "Sec-CH-UA-Platform")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["ua_client_hints"]["Sec-CH-UA-Mobile"] = "?1"
        self.assert_rejected(profile, "Sec-CH-UA-Mobile")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["ua_client_hints"]["Sec-CH-UA-Platform-Version"] = '"3.2.0"'
        self.assert_rejected(profile, "Platform-Version")

        profile = copy.deepcopy(self.profiles["macos"])
        profile["ua_client_hints"]["Sec-CH-UA-WoW64"] = "?0"
        self.assert_rejected(profile, "ua_client_hints")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["ua"] = profile["ua"].replace("Chrome/", "Chrome/1")
        self.assert_rejected(profile)

    def test_misc_field_mixing_is_rejected(self):
        profile = copy.deepcopy(self.profiles["windows"])
        profile["device_memory"] = 32
        self.assert_rejected(profile, "device_memory")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["canvas_noise_seed"] = 0
        self.assert_rejected(profile, "canvas_noise_seed")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["do_not_track"] = "maybe"
        self.assert_rejected(profile, "do_not_track")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["webgl_extensions"] = profile["webgl_extensions"][:5]
        self.assert_rejected(profile, "webgl_extensions")

        profile = copy.deepcopy(self.profiles["windows"])
        profile["unexpected"] = 1
        self.assert_rejected(profile, "unknown keys")

        profile = copy.deepcopy(self.profiles["windows"])
        del profile["audio_noise_seed"]
        self.assert_rejected(profile, "missing keys")


class ProfileSurfaceTests(unittest.TestCase):
    def assert_rejected(self, profile, message=None):
        with self.assertRaises(ValueError) as caught:
            device_profile.validate_profile(profile)
        if message:
            self.assertIn(message, str(caught.exception))

    def test_plugins_and_mime_types_are_platform_specific(self):
        plugin_lists = {}
        for os_name in ("windows", "macos", "linux"):
            profile = device_profile.generate_profile(seed=21, os_name=os_name)
            device_profile.validate_profile(profile)
            plugins = profile["plugins"]
            self.assertEqual(len(plugins), 5)
            names = [plugin["name"] for plugin in plugins]
            self.assertEqual(len(set(names)), 5)
            self.assertTrue(all(plugin["filename"] and plugin["description"] for plugin in plugins))
            mime_types = profile["mime_types"]
            self.assertIn("application/pdf", [entry["type"] for entry in mime_types])
            self.assertIn("text/pdf", [entry["type"] for entry in mime_types])
            plugin_lists[os_name] = names
        self.assertIn("Microsoft Edge PDF Viewer", plugin_lists["windows"])
        self.assertNotIn("Microsoft Edge PDF Viewer", plugin_lists["linux"])
        self.assertNotEqual(plugin_lists["windows"], plugin_lists["macos"])
        self.assertNotEqual(plugin_lists["windows"], plugin_lists["linux"])
        self.assertNotEqual(plugin_lists["macos"], plugin_lists["linux"])

    def test_battery_matches_device_tier(self):
        tiers = set()
        for seed in range(200):
            profile = device_profile.generate_profile(seed=seed, os_name="linux")
            tier = profile["device_type"]
            tiers.add(tier)
            battery = profile["battery"]
            if tier == "laptop":
                if battery["charging"]:
                    self.assertIsNone(battery["dischargingTime"])
                    self.assertIsInstance(battery["chargingTime"], int)
                    self.assertGreaterEqual(battery["chargingTime"], 0)
                else:
                    self.assertIsNone(battery["chargingTime"])
                    self.assertGreater(battery["dischargingTime"], 0)
                self.assertGreater(battery["level"], 0)
                self.assertLessEqual(battery["level"], 1)
            else:
                self.assertEqual(
                    battery,
                    {"charging": True, "level": 1.0, "chargingTime": 0, "dischargingTime": None},
                )
        self.assertEqual(tiers, {"laptop", "desktop", "server"})

    def test_media_devices_have_real_labels(self):
        for os_name, marker in (("windows", "Realtek"), ("macos", "Mac"), ("linux", "Built-in Audio")):
            profile = device_profile.generate_profile(seed=31, os_name=os_name)
            devices = profile["media_devices"]
            self.assertTrue(devices)
            self.assertEqual({device["kind"] for device in devices}, {"audioinput", "audiooutput", "videoinput"})
            audio_inputs = [device for device in devices if device["kind"] == "audioinput"]
            audio_outputs = [device for device in devices if device["kind"] == "audiooutput"]
            cameras = [device for device in devices if device["kind"] == "videoinput"]
            self.assertTrue(1 <= len(audio_inputs) <= 2)
            self.assertTrue(1 <= len(audio_outputs) <= 2)
            self.assertEqual(len(cameras), 1)
            self.assertIn(marker, " ".join(device["label"] for device in devices))
            self.assertTrue(all(device["label"] and device["groupId"] for device in devices))

    def test_profile_rejects_invalid_new_fields(self):
        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["plugins"] = []
        self.assert_rejected(profile, "plugins")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["plugins"] = device_profile._plugins_for("linux")
        self.assert_rejected(profile, "plugins")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["battery"] = {"charging": True, "level": 1.5, "chargingTime": 0, "dischargingTime": None}
        self.assert_rejected(profile, "battery.level")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["battery"] = {"charging": False, "level": 0.5, "chargingTime": 100, "dischargingTime": 600}
        self.assert_rejected(profile, "battery.chargingTime")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["device_type"] = "server"
        self.assert_rejected(profile, "device_type")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["media_devices"] = []
        self.assert_rejected(profile, "media_devices")

        profile = copy.deepcopy(device_profile.generate_profile(seed=41, os_name="windows"))
        profile["media_devices"][0]["label"] = ""
        self.assert_rejected(profile, "media_devices labels")

    def test_do_not_track_and_hardware_fields_present(self):
        for seed in range(50):
            profile = device_profile.generate_profile(seed=seed)
            self.assertIn(profile["do_not_track"], (None, "1", "0"))
            self.assertIsInstance(profile["hardware_concurrency"], int)
            self.assertGreater(profile["hardware_concurrency"], 0)
            self.assertIn(profile["device_memory"], (4, 8))


class ProfileIdentityTests(unittest.TestCase):
    def test_identity_derived_from_profile_validates(self):
        for seed in range(50):
            profile = device_profile.generate_profile(seed=seed)
            identity = device_profile.profile_to_identity(profile)
            device_profile.validate_identity(identity, profile=profile)
            self.assertEqual(identity["user_agent"], profile["ua"])
            self.assertEqual(identity["webgl"]["renderer"], profile["webgl_renderer"])
            self.assertEqual(identity["fonts"], profile["fonts"])
            self.assertEqual(identity["canvas_noise_seed"], profile["canvas_noise_seed"])
            self.assertEqual(identity["audio_noise_seed"], profile["audio_noise_seed"])
            self.assertEqual(identity["screen"]["avail_width"], profile["screen"]["availWidth"])
            self.assertEqual(identity["timezone"], profile["timezone"])

    def test_identity_rejects_tampering(self):
        identity = device_profile.profile_to_identity(device_profile.generate_profile(seed=5, os_name="windows"))
        tampered = copy.deepcopy(identity)
        tampered["platform"] = "MacIntel"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(tampered)

        tampered = copy.deepcopy(identity)
        tampered["webgl"]["renderer"] = "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(tampered)

        tampered = copy.deepcopy(identity)
        tampered["timezone"] = "America/New_York" if identity["timezone"] != "America/New_York" else "Asia/Shanghai"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(tampered)

        tampered = copy.deepcopy(identity)
        tampered["fonts"] = ["Segoe UI", "Calibri"]
        with self.assertRaises(ValueError):
            device_profile.validate_identity(tampered)

        tampered = copy.deepcopy(identity)
        tampered["device_profile"]["locale"] = "ja-JP" if identity["locale"] != "ja-JP" else "de-DE"
        with self.assertRaises(ValueError):
            device_profile.validate_identity(tampered)

    def test_identity_from_another_profile_is_rejected(self):
        profile = device_profile.generate_profile(seed=7, os_name="windows")
        other = device_profile.generate_profile(seed=8, os_name="macos")
        identity = device_profile.profile_to_identity(profile)
        with self.assertRaises(ValueError) as caught:
            device_profile.validate_identity(identity, profile=other)
        self.assertIn("different device profile", str(caught.exception))

        identity = copy.deepcopy(identity)
        identity.pop("device_profile")
        with self.assertRaises(ValueError):
            device_profile.validate_identity(identity)

    def test_fingerprint_module_uses_the_same_profile(self):
        identity = fingerprint.generate_identity(seed=42)
        saved = copy.deepcopy(identity)
        fingerprint.validate_identity(identity, profile=identity["device_profile"])
        self.assertEqual(fingerprint.generate_identity(seed=42), saved)
        pinned = device_profile.generate_profile(seed=99, os_name="linux")
        built = fingerprint.generate_identity(profile=pinned)
        fingerprint.validate_identity(built, profile=pinned)
        with self.assertRaises(ValueError):
            fingerprint.generate_identity(profile=pinned, os_name="windows")
        options = fingerprint.context_options(identity)
        self.assertEqual(options["user_agent"], identity["user_agent"])
        self.assertIn("Sec-CH-UA", options["extra_http_headers"])
        self.assertIn("Sec-CH-UA-Platform", options["extra_http_headers"])
        script = fingerprint.init_script(identity)
        self.assertIn(identity["user_agent"], script)


class ProfileCliTests(unittest.TestCase):
    def test_random_profile_cli_outputs_valid_json(self):
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            device_profile.main(["--profile", "random", "--seed", "3"])
        profile = json.loads(buffer.getvalue())
        device_profile.validate_profile(profile)

    def test_fixed_profile_file_is_validated_and_reused(self):
        original = device_profile.generate_profile(seed=17, os_name="macos")
        with tempfile.TemporaryDirectory() as directory:
            path = os.path.join(directory, "fixed.json")
            with open(path, "w", encoding="utf-8") as handle:
                json.dump(original, handle)
            buffer = io.StringIO()
            with contextlib.redirect_stdout(buffer):
                device_profile.main(["--profile", f"fixed={path}"])
            self.assertEqual(json.loads(buffer.getvalue()), original)

            broken = dict(original)
            broken["timezone"] = "Asia/Shanghai"
            with open(path, "w", encoding="utf-8") as handle:
                json.dump(broken, handle)
            with self.assertRaises(ValueError):
                device_profile.load_profile(f"fixed={path}")

    def test_bad_profile_selector_is_rejected(self):
        with self.assertRaises(OSError):
            device_profile.load_profile("fixed=missing.json")
        with self.assertRaises(ValueError):
            device_profile.load_profile("something")


if __name__ == "__main__":
    unittest.main()
