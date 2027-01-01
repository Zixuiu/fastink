"""Compatibility shim: the device profile module moved to device_profile.py."""

from device_profile import (  # noqa: F401
    __all__,
    context_options,
    generate_identity,
    init_script,
    validate_identity,
)
