"""Unit tests for the profile generator's two policy tiers."""

import contextlib
import copy
import io
import json
import unittest

import profile_gen


class PolicyTierTests(unittest.TestCase):
    def test_economy_profiles_are_coherent_consumer_devices(self):
        for seed in range(60):
            profile = profile_gen.generate_profile(seed=seed, policy="economy")
            profile_gen.validate_profile(profile)
            self.assertEqual(profile["policy"], "economy")
            self.assertEqual(profile["proxy_tier"], "standard")

    def test_stealth_profiles_are_enterprise_software_renderers(self):
        for seed in range(60):
            profile = profile_gen.generate_profile(seed=seed, policy="stealth")
            profile_gen.validate_profile(profile)
            self.assertEqual(profile["policy"], "stealth")
            self.assertEqual(profile["proxy_tier"], "strong")
            renderer = profile["webgl_renderer"]
            self.assertTrue("SwiftShader" in renderer or "llvmpipe" in renderer)
            self.assertEqual(profile["hardware_concurrency"], 4)
            self.assertEqual(profile["device_memory"], 8)
            self.assertIn(profile["os"], ("windows", "linux"))

    def test_same_seed_same_profile(self):
        self.assertEqual(
            profile_gen.generate_profile(seed=42, policy="economy"),
            profile_gen.generate_profile(seed=42, policy="economy"),
        )
        self.assertEqual(
            profile_gen.generate_profile(seed=42, policy="stealth"),
            profile_gen.generate_profile(seed=42, policy="stealth"),
        )

    def test_stealth_rejects_consumer_only_os(self):
        with self.assertRaises(ValueError):
            profile_gen.generate_profile(seed=1, os_name="macos", policy="stealth")

    def test_unknown_policy_is_rejected(self):
        with self.assertRaises(ValueError):
            profile_gen.generate_profile(seed=1, policy="l4")

    def test_identity_round_trip(self):
        for policy in profile_gen.POLICIES:
            profile = profile_gen.generate_profile(seed=7, policy=policy)
            identity = profile_gen.profile_to_identity(profile)
            profile_gen.validate_identity(identity, profile=profile)

    def test_wire_identity_comes_from_one_generation(self):
        import re

        for policy in profile_gen.POLICIES:
            for seed in range(1, 11):
                base = profile_gen.generate_profile(seed=seed, policy=policy)
                for major in (145, 146, 147):
                    profile = profile_gen.reclaim_chrome_major(base, major)
                    profile_gen.validate_profile(profile)
                    identity = profile_gen.chrome_wire_identity(profile)
                    self.assertEqual(identity["chrome_major"], major)
                    self.assertEqual(identity["user_agent"], profile["ua"])
                    self.assertIn(f"Chrome/{major}.0.0.0 Safari/537.36", identity["user_agent"])
                    brands = re.findall(r'"([^"]+)";v="([^"]+)"', identity["sec_ch_ua"])
                    self.assertEqual(
                        brands,
                        [(entry["brand"], entry["version"]) for entry in profile_gen._brand_entries(major)],
                    )
                    for brand, version in brands:
                        if brand in ("Chromium", "Google Chrome"):
                            self.assertEqual(version, str(major))
                    self.assertEqual(identity["tls"]["emulation_profile"], f"Chrome{major}")
                    self.assertEqual(identity["tls"]["ja4"], profile_gen.CHROME_WIRE_JA4)
                    self.assertEqual(
                        identity["sec_ch_ua_full_version_list"],
                        profile["ua_client_hints"]["Sec-CH-UA-Full-Version-List"],
                    )
                    self.assertEqual(identity["http2"]["pseudo_order"], ("method", "authority", "scheme", "path"))


class WebGLIdentityTests(unittest.TestCase):
    def test_default_profiles_claim_software_rendering(self):
        for policy in profile_gen.POLICIES:
            for seed in range(20):
                profile = profile_gen.generate_profile(seed=seed, policy=policy)
                webgl = profile["webgl"]
                self.assertEqual(webgl["mode"], "software")
                self.assertTrue("SwiftShader" in webgl["renderer"] or "llvmpipe" in webgl["renderer"])
                self.assertIn(webgl["vendor"], ("Google Inc. (Google)", "Mesa"))
                self.assertEqual(webgl["version"], "WebGL 1.0 (OpenGL ES 2.0 Chromium)")
                self.assertEqual(webgl["version2"], "WebGL 2.0 (OpenGL ES 3.0 Chromium)")
                self.assertEqual(webgl["extensions"], profile_gen.WEBGL_EXTENSIONS)
                self.assertEqual(webgl["extensions2"], profile_gen.WEBGL2_EXTENSIONS)
                self.assertEqual(webgl["params"]["MAX_TEXTURE_SIZE"], 8192)
                self.assertEqual(webgl["params"]["MAX_VIEWPORT_DIMS"], [8192, 8192])
                identity = profile_gen.profile_to_identity(profile)
                self.assertEqual(identity["webgl"], webgl)
                profile_gen.validate_identity(identity, profile=profile)

    def test_consumer_profile_falls_back_to_swiftshader_not_its_gpu(self):
        profile = profile_gen.generate_profile(seed=3, policy="economy")
        self.assertTrue(profile["webgl_renderer"].startswith("ANGLE (NVIDIA") or
                        profile["webgl_renderer"].startswith("ANGLE (Intel") or
                        profile["webgl_renderer"].startswith("ANGLE (AMD") or
                        profile["webgl_renderer"].startswith("ANGLE (Apple"))
        self.assertIn("SwiftShader", profile["webgl"]["renderer"])

    def test_swiftshader_mode_masks_software_as_low_power_igpu(self):
        for os_name in ("windows", "macos", "linux"):
            for seed in range(10):
                profile = profile_gen.generate_profile(seed=seed, os_name=os_name, webgl="swiftshader")
                webgl = profile["webgl"]
                self.assertEqual(webgl["mode"], "swiftshader")
                self.assertEqual(webgl["vendor"], profile["webgl_vendor"])
                self.assertEqual(webgl["renderer"], profile["webgl_renderer"])
                low_power = [(row[0], row[1]) for row in profile_gen.LOW_POWER_GPUS[os_name]]
                self.assertIn((webgl["vendor"], webgl["renderer"]), low_power)
                self.assertNotIn("RTX", webgl["renderer"])
                profile_gen.validate_profile(profile)

    def test_incoherent_webgl_identity_is_rejected(self):
        profile = profile_gen.generate_profile(seed=5, policy="economy")
        tampered = copy.deepcopy(profile)
        tampered["webgl"]["renderer"] = (
            "ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Direct3D11 vs_5_0 ps_5_0, D3D11)"
        )
        with self.assertRaises(ValueError):
            profile_gen.validate_profile(tampered)

        tampered = copy.deepcopy(profile)
        tampered["webgl"]["mode"] = "swiftshader"
        with self.assertRaises(ValueError):
            profile_gen.validate_profile(tampered)

        tampered = copy.deepcopy(profile)
        tampered["webgl"]["params"]["MAX_TEXTURE_SIZE"] = 16384
        with self.assertRaises(ValueError):
            profile_gen.validate_profile(tampered)

        profile = profile_gen.generate_profile(seed=5, os_name="windows", webgl="swiftshader")
        tampered = copy.deepcopy(profile)
        tampered["webgl_vendor"] = "Google Inc. (NVIDIA)"
        tampered["webgl_renderer"] = "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)"
        tampered["webgl"]["vendor"] = tampered["webgl_vendor"]
        tampered["webgl"]["renderer"] = tampered["webgl_renderer"]
        with self.assertRaises(ValueError) as caught:
            profile_gen.validate_profile(tampered)
        self.assertIn("low-power integrated GPU", str(caught.exception))

    def test_cli_webgl_option(self):
        buffer = io.StringIO()
        with contextlib.redirect_stdout(buffer):
            profile_gen.main(["--profile", "random", "--seed", "4", "--webgl", "swiftshader"])
        profile = json.loads(buffer.getvalue())
        self.assertEqual(profile["webgl"]["mode"], "swiftshader")
        self.assertIn("Intel", profile["webgl"]["renderer"])


if __name__ == "__main__":
    unittest.main()
