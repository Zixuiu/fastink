"""Lifecycle for an isolated browser used by the local replay service."""

import asyncio
from contextlib import asynccontextmanager, suppress
from urllib.parse import urlsplit

import psutil
from playwright.async_api import Error as PlaywrightError, async_playwright


class LaunchedBrowser:
    def __init__(self, driver, browser, process, *, no_viewport=False, context_limit=None):
        self.driver = driver
        self.browser = browser
        self.process = process
        self.no_viewport = no_viewport
        self.context_limit = context_limit

    async def close(self):
        try:
            with suppress(PlaywrightError, TimeoutError):
                await asyncio.wait_for(self.browser.close(), 8)
        finally:
            await self.driver.stop()

    def rss(self):
        if self.process is None:
            return None
        with self.process.oneshot():
            children = self.process.children(recursive=True)
        total = 0
        for process in children:
            with suppress(psutil.NoSuchProcess, psutil.AccessDenied):
                total += process.memory_info().rss
        return total


async def launch(camoufox_executable=None):
    # The demo owns its Python process. Identify the driver without using
    # Playwright internals or counting browser processes outside this driver.
    process = psutil.Process()
    existing = set(process.children())
    driver = await async_playwright().start()
    try:
        children = set(process.children()) - existing
        driver_process = children.pop() if len(children) == 1 else None
        if camoufox_executable is not None:
            browser = await driver.firefox.launch(executable_path=camoufox_executable, headless=True)
        else:
            browser = await driver.chromium.launch(headless=True)
        return LaunchedBrowser(
            driver,
            browser,
            driver_process,
            no_viewport=camoufox_executable is not None,
            context_limit=1 if camoufox_executable is not None else None,
        )
    except BaseException:
        await driver.stop()
        raise


class BrowserRuntime:
    def __init__(self, opener, *, idle=120, limit=256 * 1024**2, poll=1, contexts=4):
        self.opener = opener
        self.idle = idle
        self.limit = limit
        self.poll = poll
        self.contexts = contexts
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

    async def stop(self):
        # Callers hold the condition and have drained the active contexts.
        instance = self.instance
        self.instance = None
        self.recycling = False
        self.last_rss = None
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

    async def monitor(self):
        while True:
            await asyncio.sleep(self.poll)
            async with self.condition:
                if self.instance is None:
                    continue
                self.sample()
                if self.active:
                    continue
                if self.recycling:
                    self.rss_closures += 1
                    await self.stop()
                elif asyncio.get_running_loop().time() - self.last_idle >= self.idle:
                    self.idle_closures += 1
                    await self.stop()

    def can_open_context(self):
        limit = self.contexts
        # The legacy Gecko worker can stall when opening a page in a second context.
        if self.instance is not None and self.instance.context_limit is not None:
            limit = min(limit, self.instance.context_limit)
        return self.closing or (not self.recycling and self.active < limit)

    @asynccontextmanager
    async def context(self, origin, *, inspect_document=None):
        async with self.condition:
            await self.condition.wait_for(self.can_open_context)
            if self.closing:
                raise RuntimeError("Browser runtime is closing")
            if self.instance is not None and not self.instance.browser.is_connected():
                if self.active:
                    raise RuntimeError("The browser closed with active contexts")
                await self.stop()
            if self.instance is None:
                self.instance = await self.opener()
                self.launches += 1
            self.active += 1
        try:
            # Older Gecko protocols reject newer Playwright viewport fields.
            context = await self.instance.browser.new_context(
                service_workers="block", no_viewport=self.instance.no_viewport
            )
            try:
                async def filter_request(route):
                    url = urlsplit(route.request.url)
                    if (url.scheme, url.netloc) != origin or route.request.resource_type in {
                        "image", "media", "font",
                    }:
                        await route.abort()
                        return
                    if inspect_document is None:
                        await route.continue_()
                        return
                    # Playwright only invokes the route for the first URL in
                    # a redirect chain. Stop redirects before a second request.
                    try:
                        response = await route.fetch(max_redirects=0)
                        try:
                            if 300 <= response.status < 400 and response.status != 304:
                                await route.abort()
                            elif route.request.resource_type == "document" and await inspect_document(response):
                                await route.fulfill(
                                    status=response.status,
                                    headers={"cf-mitigated": "challenge"},
                                    body="",
                                )
                            else:
                                await route.fulfill(response=response)
                        finally:
                            await response.dispose()
                    except (PlaywrightError, ValueError):
                        with suppress(PlaywrightError):
                            await route.abort()

                if inspect_document is not None:
                    async def close_websocket(socket):
                        await socket.close()

                    await context.route_web_socket("**/*", close_websocket)
                await context.route("**/*", filter_request)
                yield context
            finally:
                self.sample()
                await context.close()
        finally:
            async with self.condition:
                self.active -= 1
                self.sample()
                if self.active == 0:
                    self.last_idle = asyncio.get_running_loop().time()
                    if self.recycling:
                        self.rss_closures += 1
                        await self.stop()
                self.condition.notify_all()

    def stats(self):
        return {
            "launches": self.launches,
            "running": self.instance is not None,
            "active_contexts": self.active,
            "process_tree_rss_bytes": self.last_rss,
            "peak_rss_bytes": self.peak_rss,
            "idle_closures": self.idle_closures,
            "rss_closures": self.rss_closures,
        }
