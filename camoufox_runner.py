"""Launch Camoufox with one session identity for the stealth backend.

The runner applies the identity through Camoufox's own OS profile and the
shared Playwright context options plus init script. It never falls back to
another engine: a missing camoufox package or a failed launch raises.
"""

import asyncio
from contextlib import suppress

import fingerprint


CAMOUFOX_PREFS = {
    # Juggler in Camoufox predates the upstream cycle-collector fix, so the
    # parent process RSS grows with every page. Restarting it periodically is
    # the real fix; these prefs only slow the growth and cap renderer memory.
    "dom.ipc.processCount": 1,
    "dom.ipc.processPrelaunch.fission.number": 0,
    "browser.cache.memory.capacity": 0,
    "browser.cache.disk.enable": False,
    "layers.acceleration.disabled": True,
    "toolkit.cosmeticAnimations.enabled": False,
    "media.memory_cache_max_size": 8192,
    "javascript.options.mem.gc_incremental_slice_ms": 1,
    "javascript.options.mem.gc_free_decay_ms": 100,
}


class CamoufoxRunner:
    """One Camoufox browser opened with a fixed session identity."""

    backend = "camoufox"

    def __init__(self, driver, browser, new_context, *, identity, proxy=None):
        self.driver = driver
        self.browser = browser
        self._new_context = new_context
        self.identity = identity
        self.proxy = proxy

    @classmethod
    async def launch(cls, driver, executable, *, identity=None, proxy=None):
        try:
            from camoufox.async_api import AsyncNewBrowser, AsyncNewContext
        except ImportError as error:
            raise RuntimeError(
                "Stealth policy requires the camoufox package (pip install camoufox)"
            ) from error
        identity = identity if identity is not None else fingerprint.generate_identity()
        options = {"geoip": False, "canvas_noise": True, "firefox_user_prefs": CAMOUFOX_PREFS}
        try:
            from camoufox.addons import DefaultAddons
            options["exclude_addons"] = [DefaultAddons.UBO]
        except ImportError:
            pass
        browser = await AsyncNewBrowser(
            driver,
            executable_path=str(executable),
            headless=True,
            os=identity["os"],
            i_know_what_im_doing=True,
            **options,
        )
        return cls(driver, browser, AsyncNewContext, identity=identity, proxy=proxy)

    async def new_context(self, *, identity=None, proxy=None, **kwargs):
        identity = identity if identity is not None else self.identity
        proxy = proxy if proxy is not None else self.proxy
        options = fingerprint.context_options(identity)
        if kwargs.get("no_viewport"):
            for key in ("viewport", "screen", "device_scale_factor"):
                options.pop(key, None)
        if proxy is not None:
            options["proxy"] = proxy
        options.update(kwargs)
        context = await self._new_context(self.browser, os=identity["os"], **options)
        await context.add_init_script(fingerprint.init_script(identity))
        return context

    def is_connected(self):
        return self.browser.is_connected()

    async def close(self):
        with suppress(Exception):
            await asyncio.wait_for(self.browser.close(), 8)

    def rss(self):
        return None
