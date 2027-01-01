#!/usr/bin/env python3
"""Detection benchmark entry point: forwards to tools/anti-detect-validation/bench.py.

Runs CreepJS / BrowserScan / bot.sannysoft / FingerprintJS and the Cloudflare
demo pages through the single fastink-engine `/render` API and writes a JSON
report. All the logic lives in the tools script; this file only forwards.

  python3 bench.py --arm economy --out results/economy-1.json
"""

import importlib.util
import sys
from pathlib import Path

TARGET = Path(__file__).resolve().parent / "tools" / "anti-detect-validation" / "bench.py"


def load_target():
    spec = importlib.util.spec_from_file_location("fastink_bench", TARGET)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    load_target().main()
    sys.exit(0)
