"""Unit tests for the profile generator's two policy tiers."""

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


if __name__ == "__main__":
    unittest.main()
