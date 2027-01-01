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


class WebGLIdentityTests(unittest.TestCase):
    def test_default_profile_claims_software_rendering(self):
        for seed in range(30):
            profile = device_profile.generate_profile(seed=seed)
            webgl = profile["webgl"]
            self.assertEqual(webgl["mode"], "software")
            self.assertEqual(webgl["vendor"], "Google Inc. (Google)")
            self.assertIn("SwiftShader", webgl["renderer"])
            self.assertEqual(webgl["version"], "WebGL 1.0 (OpenGL ES 2.0 Chromium)")
            self.assertEqual(webgl["version2"], "WebGL 2.0 (OpenGL ES 3.0 Chromium)")
            self.assertEqual(webgl["extensions"], device_profile.WEBGL_EXTENSIONS)
            self.assertEqual(webgl["extensions2"], device_profile.WEBGL2_EXTENSIONS)
            self.assertEqual(webgl["params"]["MAX_TEXTURE_SIZE"], 8192)
            self.assertEqual(webgl["params"]["MAX_VIEWPORT_DIMS"], [8192, 8192])
            identity = device_profile.profile_to_identity(profile)
            self.assertEqual(identity["webgl"]["renderer"], webgl["renderer"])
            device_profile.validate_identity(identity, profile=profile)

    def test_swiftshader_mode_masks_software_as_low_power_igpu(self):
        for os_name in ("windows", "macos", "linux"):
            for seed in range(10):
                profile = device_profile.generate_profile(seed=seed, os_name=os_name, webgl="swiftshader")
                webgl = profile["webgl"]
                self.assertEqual(webgl["mode"], "swiftshader")
                self.assertEqual(webgl["vendor"], profile["webgl_vendor"])
                self.assertEqual(webgl["renderer"], profile["webgl_renderer"])
                gpu = (profile["webgl_vendor"], profile["webgl_renderer"])
                low_power = [row[:2] for row in device_profile.SWIFTSHADER_GPUS[os_name]]
                self.assertIn(gpu, low_power)
                self.assertNotIn("RTX", webgl["renderer"])

    def test_wrong_gpu_or_mode_is_rejected(self):
        profile = device_profile.generate_profile(seed=5, os_name="windows")
        tampered = copy.deepcopy(profile)
        tampered["webgl"]["renderer"] = "ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Direct3D11 vs_5_0 ps_5_0, D3D11)"
        with self.assertRaises(ValueError):
            device_profile.validate_profile(tampered)

        tampered = copy.deepcopy(profile)
        tampered["webgl"]["mode"] = "swiftshader"
        with self.assertRaises(ValueError):
            device_profile.validate_profile(tampered)

        tampered = copy.deepcopy(profile)
        tampered["webgl"]["params"]["MAX_TEXTURE_SIZE"] = 16384
        with self.assertRaises(ValueError):
            device_profile.validate_profile(tampered)

        profile = device_profile.generate_profile(seed=5, os_name="windows", webgl="swiftshader")
        tampered = copy.deepcopy(profile)
        tampered["webgl_vendor"] = "Google Inc. (NVIDIA)"
        tampered["webgl_renderer"] = "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)"
        tampered["webgl"]["vendor"] = tampered["webgl_vendor"]
        tampered["webgl"]["renderer"] = tampered["webgl_renderer"]
        with self.assertRaises(ValueError) as caught:
            device_profile.validate_profile(tampered)
        self.assertIn("low-power integrated GPU", str(caught.exception))


class ProfileIdentityTests(unittest.TestCase):
    def test_identity_derived_from_profile_validates(self):
        for seed in range(50):
            profile = device_profile.generate_profile(seed=seed)
            identity = device_profile.profile_to_identity(profile)
            device_profile.validate_identity(identity, profile=profile)
            self.assertEqual(identity["user_agent"], profile["ua"])
            self.assertEqual(identity["webgl"], profile["webgl"])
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
