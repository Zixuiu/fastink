"""Unit-test the L4 periodic restart circuit without launching a browser."""

import asyncio
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from browser_runtime import BrowserRuntime


class FakeContext:
    async def route(self, *args, **kwargs):
        pass

    async def route_web_socket(self, *args, **kwargs):
        pass

    async def close(self):
        pass


class FakeBrowser:
    def is_connected(self):
        return True

    async def new_context(self, **kwargs):
        return FakeContext()


class FakeInstance:
    no_viewport = False
    context_limit = None
    mode = "stealth"

    def __init__(self):
        self.browser = FakeBrowser()
        self.closed = False

    async def new_context(self, **kwargs):
        return await self.browser.new_context(**kwargs)

    async def close(self):
        self.closed = True

    def rss(self):
        return 1024


def check():
    launches = 0

    async def opener():
        nonlocal launches
        launches += 1
        return FakeInstance()

    async def run():
        runtime = BrowserRuntime(
            opener, idle=120, limit=1024**3, poll=0.01, contexts=2,
            restart_contexts=2, restart_seconds=0,
        )
        async with runtime:
            async with runtime.context(("http", "example")):
                pass
            async with runtime.context(("http", "example")):
                pass
            stats = runtime.stats()
            assert stats["launches"] == 1, stats
            assert stats["restart_closures"] == 1, stats
            assert stats["running"] is False, stats
            async with runtime.context(("http", "example")):
                pass
            stats = runtime.stats()
            assert stats["launches"] == 2, stats
            assert stats["restart_closures"] == 1, stats

    asyncio.run(run())
    print("L4 periodic restart passed.")


if __name__ == "__main__":
    check()
