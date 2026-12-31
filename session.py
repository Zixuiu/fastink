"""Script-drivable FastInk browser session over Chromium CDP."""

import argparse
import asyncio
import json
import os

from browser_runtime import launch


async def serve(port: int):
    browser = await launch(cdp_port=port)
    print(json.dumps({"cdp": f"http://127.0.0.1:{port}", "pid": os.getpid()}), flush=True)
    try:
        await asyncio.Event().wait()
    finally:
        await browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cdp-port", type=int, default=9334)
    args = parser.parse_args()
    try:
        asyncio.run(serve(args.cdp_port))
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
