"""Lifecycle for an isolated browser used by the local replay service."""

import asyncio
from contextlib import asynccontextmanager, suppress
import glob
import os
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit

import psutil
from playwright.async_api import Error as PlaywrightError, async_playwright


# Old-space cap is configurable so low-memory deployments can tighten it without
# a rebuild; 256 MiB keeps every fingerprint-baseline page healthy while saving
# ~12 MiB peak / ~10 MiB steady over 1024 MiB (rust/docs/memory-gate.md).
OBSCURA_V8_FLAGS = os.environ.get(
    "FASTINK_OBSCURA_V8_FLAGS",
    "--max-old-space-size=256 --max-semi-space-size=1 --min-semi-space-size=1 --optimize-for-size",
)


def obscura_font_dirs():
    """Host Linux font directories the lazy Obscura font catalog should read.

    Prefer the Camoufox Linux font pack when it is installed so glyph advances
    and line boxes match the reference browser; fall back to the system font
    directories otherwise. Override with OBSCURA_FONT_DIRS (os.pathsep list).
    """
    env = os.environ.get("OBSCURA_FONT_DIRS")
    if env:
        return [p for p in env.split(os.pathsep) if p and os.path.isdir(p)]
    dirs = []
    for root in sorted(glob.glob("/root/.cache/camoucat/browsers/official/*/fonts")):
        for sub in ("L", "LM", "LW", "LMW"):
            path = os.path.join(root, sub)
            if os.path.isdir(path):
                dirs.append(path)
    if not dirs:
        for path in ("/usr/share/fonts", "/usr/local/share/fonts",
                     os.path.expanduser("~/.fonts"),
                     os.path.expanduser("~/.local/share/fonts")):
            if os.path.isdir(path):
                dirs.append(path)
    return dirs


class ObscuraServer:
    def __init__(self, process, directory):
        self.process = process
        self.directory = directory

    @classmethod
<<<<<<< HEAD
    async def launch(cls, executable, *, stealth=False):
        directory = TemporaryDirectory(prefix="fastink-obscura-")
        ready = Path(directory.name, "ready.json")
        arguments = [
            executable, "serve", "--host", "127.0.0.1", "--port", "0",
            "--max-connections", "1", "--ready-file", str(ready),
            "--storage-dir", str(ready.with_name("storage")), "--quiet",
            "--allow-private-network",
        ]
        if stealth:
            arguments.insert(2, "--stealth")
=======
    async def launch(cls, executable, *, stealth=False, connections=1):
        directory = TemporaryDirectory(prefix="fastink-obscura-")
        ready = Path(directory.name, "ready.json")
        arguments = [
            executable, "--v8-flags", OBSCURA_V8_FLAGS, "serve",
            "--host", "127.0.0.1", "--port", "0",
            "--max-connections", str(max(1, connections)), "--ready-file", str(ready),
            "--storage-dir", str(ready.with_name("storage")), "--quiet",
            "--allow-private-network",
        ]
        for font_dir in obscura_font_dirs():
            arguments.extend(["--font-dir", font_dir])
        if stealth:
            arguments.insert(1, "--stealth")
>>>>>>> origin/main
        try:
            process = await asyncio.create_subprocess_exec(
                *arguments,
                stdout=asyncio.subprocess.DEVNULL,
                stderr=asyncio.subprocess.DEVNULL,
            )
        except BaseException:
            directory.cleanup()
            raise
        server = cls(process, directory)
        try:
            async with asyncio.timeout(5):
                while not ready.is_file():
                    if process.returncode is not None:
                        raise RuntimeError("Obscura exited before opening its CDP listener")
                    await asyncio.sleep(0.025)
            port = json.loads(ready.read_text())["port"]
            if not isinstance(port, int) or not 0 < port < 65_536:
                raise ValueError("Invalid Obscura listener port")
            return server, f"http://127.0.0.1:{port}"
        except BaseException:
            await server.close()
            raise

    async def close(self):
        try:
            if self.process.returncode is None:
                with suppress(ProcessLookupError):
                    self.process.terminate()
                try:
                    await asyncio.wait_for(self.process.wait(), 2)
                except TimeoutError:
                    with suppress(ProcessLookupError):
                        self.process.kill()
                    await self.process.wait()
        finally:
            with suppress(Exception):
                self.directory.cleanup()


class LaunchedBrowser:
<<<<<<< HEAD
    def __init__(self, driver, browser, process, *, no_viewport=False, context_limit=None, obscura=None, camoucat=False, spoof=None):
=======
    def __init__(self, driver, browsers, process, *, no_viewport=False, context_limit=None, obscura=None, camoucat=False, spoof=None):
>>>>>>> origin/main
        self.driver = driver
        self.browsers = list(browsers)
        self.browser = self.browsers[0]
        self.next_browser = 0
        self.process = process
        self.no_viewport = no_viewport
        self.context_limit = context_limit
        self.obscura = obscura
        self.camoucat = camoucat
        self.spoof = spoof
<<<<<<< HEAD
=======

    def is_connected(self):
        return all(browser.is_connected() for browser in self.browsers)
>>>>>>> origin/main

    async def new_context(self, **kwargs):
        browser = self.browsers[self.next_browser % len(self.browsers)]
        self.next_browser += 1
        if self.camoucat:
            from camoufox.async_api import AsyncNewContext
<<<<<<< HEAD
            return await AsyncNewContext(self.browser, os="linux", **kwargs)
=======
            return await AsyncNewContext(browser, os="linux", **kwargs)
>>>>>>> origin/main
        if self.spoof == "camoufox":
            import camoufox_spoof
            identity = camoufox_spoof.generate_identity()
            options = camoufox_spoof.context_options(identity)
            options.update(kwargs)
<<<<<<< HEAD
            context = await self.browser.new_context(**options)
            await context.add_init_script(camoufox_spoof.init_script(identity))
            return context
        return await self.browser.new_context(**kwargs)
=======
            context = await browser.new_context(**options)
            await context.add_init_script(camoufox_spoof.init_script(identity))
            return context
        return await browser.new_context(**kwargs)
>>>>>>> origin/main

    async def close(self):
        try:
            for browser in self.browsers:
                with suppress(PlaywrightError, TimeoutError):
                    await asyncio.wait_for(browser.close(), 8)
        finally:
            try:
                await self.driver.stop()
            finally:
                if self.obscura is not None:
                    await self.obscura.close()

    def rss(self):
        if self.process is None and self.obscura is None:
            return None
        children = set()
        if self.process is not None:
            with self.process.oneshot():
                children.update(self.process.children(recursive=True))
            if self.obscura is not None:
                children.add(self.process)
        if self.obscura is not None:
            with suppress(psutil.NoSuchProcess):
                engine = psutil.Process(self.obscura.process.pid)
                children.add(engine)
                children.update(engine.children(recursive=True))
        total = 0
        for process in children:
            with suppress(psutil.NoSuchProcess, psutil.AccessDenied):
                total += process.memory_info().rss
        return total


<<<<<<< HEAD
async def launch(camoufox_executable=None, *, obscura_executable=None, cdp_port=None, obscura_stealth=False, spoof=None):
=======
async def launch(camoufox_executable=None, *, obscura_executable=None, cdp_port=None, obscura_stealth=False, spoof=None, connections=1):
>>>>>>> origin/main
    # The demo owns its Python process. Identify the driver without using
    # Playwright internals or counting browser processes outside this driver.
    process = psutil.Process()
    existing = set(process.children())
    driver = await async_playwright().start()
    obscura = None
    try:
        children = set(process.children()) - existing
        driver_process = children.pop() if len(children) == 1 else None
        browsers = []
        if obscura_executable is not None:
<<<<<<< HEAD
            obscura, endpoint = await ObscuraServer.launch(obscura_executable, stealth=obscura_stealth)
            browser = await driver.chromium.connect_over_cdp(endpoint, timeout=5_000)
=======
            obscura, endpoint = await ObscuraServer.launch(
                obscura_executable, stealth=obscura_stealth, connections=connections
            )
            for _ in range(max(1, connections)):
                browsers.append(await driver.chromium.connect_over_cdp(endpoint, timeout=5_000))
            browser = browsers[0]
>>>>>>> origin/main
        elif camoufox_executable is not None:
            camoucat = None
            try:
                from camoufox.async_api import AsyncNewBrowser
            except ImportError:
                AsyncNewBrowser = None
            if AsyncNewBrowser is not None:
                options = {"geoip": False}
                try:
                    from camoufox.addons import DefaultAddons
                    options["exclude_addons"] = [DefaultAddons.UBO]
                except ImportError:
                    pass
                browser = await AsyncNewBrowser(
                    driver,
                    executable_path=camoufox_executable,
                    headless=True,
                    os="linux",
                    i_know_what_im_doing=True,
                    **options,
                )
                camoucat = True
            else:
                browser = await driver.firefox.launch(
                    executable_path=camoufox_executable,
                    headless=True,
                    firefox_user_prefs=CAMOUFOX_PREFS,
                )
            browsers.append(browser)
        else:
            options = {"headless": True}
            if cdp_port is not None:
                if not 0 < cdp_port < 65_536:
                    raise ValueError("Invalid CDP port")
                options["args"] = [f"--remote-debugging-port={cdp_port}"]
            browser = await driver.chromium.launch(**options)
<<<<<<< HEAD
=======
            browsers.append(browser)
>>>>>>> origin/main
        return LaunchedBrowser(
            driver,
            browsers,
            driver_process,
            no_viewport=camoufox_executable is not None,
            context_limit=1 if camoufox_executable is not None else None,
            obscura=obscura,
            camoucat=bool(camoufox_executable) and camoucat,
            spoof=spoof if obscura_executable is not None else None,
        )
    except BaseException:
        try:
            await driver.stop()
        finally:
            if obscura is not None:
                await obscura.close()
        raise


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
        camoufox=False,
    ):
        self.opener = opener
        self.camoufox = camoufox
        self.idle = idle
        self.limit = limit
        self.poll = poll
        self.contexts = contexts
        self.restart_contexts = restart_contexts
        self.restart_seconds = restart_seconds
        self.contexts_closed = 0
        self.launched_at = None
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

    async def warm(self):
        async with self.condition:
            await self.condition.wait_for(self.can_open_context)
            if self.closing:
                raise RuntimeError("Browser runtime is closing")
            if self.instance is None:
                now = asyncio.get_running_loop().time()
                self.instance = await self.opener()
                self.launches += 1
                self.contexts_closed = 0
                self.launched_at = now
                self.last_idle = now
                self.sample()

    async def stop(self):
        # Callers hold the condition and have drained the active contexts.
        instance = self.instance
        self.instance = None
        self.recycling = False
        self.last_rss = None
        self.launched_at = None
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
            if self.instance is not None and not instance_connected(self.instance):
                if self.active:
                    raise RuntimeError("The browser closed with active contexts")
                await self.stop()
            if self.instance is None:
                self.instance = await self.opener()
                self.launches += 1
                self.contexts_closed = 0
                self.launched_at = asyncio.get_running_loop().time()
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

    @asynccontextmanager
    async def context(self, origin, *, inspect_document=None):
        async with self.slot() as instance:
            # Older Gecko protocols reject newer Playwright viewport fields.
            context = await instance.new_context(
                service_workers="block", no_viewport=instance.no_viewport
            )
            request_context = None
            try:
                if instance.obscura is not None:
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
                            if 300 <= response.status < 400 and response.status != 304:
                                await route.abort()
                            elif (
                                inspect_document is not None
                                and route.request.resource_type == "document"
                                and await inspect_document(response)
                            ):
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
        }
