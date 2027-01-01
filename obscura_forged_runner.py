"""Run the Obscura CDP engine for the economy policy (backend obscura_forged).

This module only starts the Obscura binary, connects Playwright to its CDP
endpoint and opens contexts. It never selects another engine: if Obscura
cannot start, the failure propagates to the caller.
"""

import asyncio
from contextlib import suppress
import glob
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory

import psutil

import fingerprint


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
    def _webgl_env(cls, webgl, identity):
        """Environment that selects the engine WebGL identity for this launch."""
        env = dict(os.environ)
        mode = webgl or "disabled"
        if identity is not None:
            mode = identity.get("webgl", {}).get("mode", mode)
        if mode == "swiftshader":
            env.pop("OBSCURA_WEBGL_DISABLED", None)
            env["OBSCURA_WEBGL_ENABLE"] = "1"
            helper = env.get("OBSCURA_WEBGL_HELPER", "/opt/obscura-webgl/obscura-webgl-helper")
            runtime = env.get("OBSCURA_WEBGL_RUNTIME_DIR", "/opt/obscura-webgl/runtime")
            if os.path.exists(helper):
                env.setdefault("OBSCURA_WEBGL_HELPER", helper)
            if os.path.isdir(runtime):
                env.setdefault("OBSCURA_WEBGL_RUNTIME_DIR", runtime)
            env.setdefault("OBSCURA_WEBGL_UNSANDBOXED", "1")
            if identity is not None:
                env["OBSCURA_WEBGL_VENDOR"] = identity["webgl"]["vendor"]
                env["OBSCURA_WEBGL_RENDERER"] = identity["webgl"]["renderer"]
        else:
            env["OBSCURA_WEBGL_DISABLED"] = "1"
            env.pop("OBSCURA_WEBGL_ENABLE", None)
            env.pop("OBSCURA_WEBGL_VENDOR", None)
            env.pop("OBSCURA_WEBGL_RENDERER", None)
        return env

    @classmethod
    async def launch(cls, executable, *, stealth=True, connections=1, webgl=None, identity=None):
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
        try:
            process = await asyncio.create_subprocess_exec(
                *arguments,
                stdout=asyncio.subprocess.DEVNULL,
                stderr=asyncio.subprocess.DEVNULL,
                env=cls._webgl_env(webgl, identity),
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


class ObscuraForgedRunner:
    """One Obscura process plus the Playwright connections attached to it."""

    backend = "obscura_forged"

    def __init__(self, driver, server, browsers, *, identity=None, proxy=None):
        self.driver = driver
        self.server = server
        self.browsers = list(browsers)
        self.identity = identity
        self.proxy = proxy
        self.next_browser = 0

    @classmethod
    async def launch(cls, driver, executable, *, stealth=True, connections=1, identity=None, proxy=None, webgl=None):
        server, endpoint = await ObscuraServer.launch(
            executable, stealth=stealth, connections=connections,
            webgl=webgl, identity=identity,
        )
        browsers = []
        try:
            for _ in range(max(1, connections)):
                browsers.append(await driver.chromium.connect_over_cdp(endpoint, timeout=5_000))
        except BaseException:
            await server.close()
            raise
        return cls(driver, server, browsers, identity=identity, proxy=proxy)

    @property
    def process(self):
        return self.server.process

    async def new_context(self, *, identity=None, proxy=None, **kwargs):
        identity = identity if identity is not None else self.identity
        if identity is None:
            identity = fingerprint.generate_identity()
        proxy = proxy if proxy is not None else self.proxy
        browser = self.browsers[self.next_browser % len(self.browsers)]
        self.next_browser += 1
        options = fingerprint.context_options(identity)
        if proxy is not None:
            options["proxy"] = proxy
        options.update(kwargs)
        context = await browser.new_context(**options)
        await context.add_init_script(fingerprint.init_script(identity))
        return context

    def is_connected(self):
        return all(browser.is_connected() for browser in self.browsers)

    async def close(self):
        try:
            for browser in self.browsers:
                with suppress(Exception):
                    await asyncio.wait_for(browser.close(), 8)
        finally:
            await self.server.close()

    def rss(self):
        with suppress(psutil.NoSuchProcess):
            engine = psutil.Process(self.server.process.pid)
            total = engine.memory_info().rss
            for child in engine.children(recursive=True):
                with suppress(psutil.NoSuchProcess, psutil.AccessDenied):
                    total += child.memory_info().rss
            return total
        return None
