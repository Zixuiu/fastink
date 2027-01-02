#!/usr/bin/env python3
"""Derive the device-profile sampling tables from data already in the repo.

Nothing here is invented: every table is derived from data checked into the
repository.

* ``data/webgl_samples.json.gz`` -- the WebGL parameter sampling table of every
  GPU in the BrowserForge 2.0.1 network plus the GPU marginal weights measured
  by sampling that network (100k top-down draws with the desktop Chrome root).
* ``data/font_frequencies.json.gz`` -- per-OS font frequency table measured by
  the same draws over the BrowserForge ``fonts`` node.
* ``data/audio_context.json.gz`` -- AudioContext fingerprint values and
  speechSynthesis voice lists measured by ``tools/fingerprint-baseline``
  (``tools/fingerprint-baseline/results/**/*.json``), grouped by OS.

Usage::

    python3 tools/generate_tables.py \
        --browserforge data/browserforge.json.gz \
        --baseline-root ../../../tools/fingerprint-baseline/results \
        --out-dir data
"""

import argparse
import glob
import gzip
import json
import os
import random
import re
import sys
from collections import Counter, defaultdict

DRAWS = 100_000


def strip_stringified(value):
    if isinstance(value, str) and value.startswith("*STRINGIFIED*"):
        return json.loads(value[len("*STRINGIFIED*"):])
    return value


class Network:
    def __init__(self, payload):
        self.nodes = payload["nodes"]
        self.allowed = payload.get("chrome_desktop_user_agents") or []
        self.order = self._topological_order()

    def _topological_order(self):
        order = []
        remaining = list(self.nodes)
        while remaining:
            progressed = False
            for name in list(remaining):
                parents = self.nodes[name].get("parents", [])
                if all(p in order for p in parents):
                    order.append(name)
                    remaining.remove(name)
                    progressed = True
            if not progressed:
                raise SystemExit(f"dependency cycle: {remaining}")
        return order

    def text(self, name, index):
        value = self.nodes[name]["values"][index]
        if isinstance(value, str):
            return value
        return json.dumps(value)

    def pick_ua(self, rng):
        node = self.nodes["userAgent"]
        cpt = node["cpt"]
        values = cpt["v"]
        probs = cpt["p"]
        candidates = [
            (v, p) for v, p in zip(values, probs)
            if v in self.allowed and p > 0
        ]
        total = sum(p for _, p in candidates)
        roll = rng.random() * total
        for value, prob in candidates:
            roll -= prob
            if roll <= 0:
                return value
        return candidates[-1][0]

    @staticmethod
    def lookup(cpt, parent_indices):
        node = cpt
        for index in parent_indices:
            if not isinstance(node, dict):
                return None
            table = node.get("d")
            if isinstance(table, dict):
                key = str(index)
                if key in table:
                    node = table[key]
                    continue
            fallback = node.get("s")
            if isinstance(fallback, dict):
                node = fallback
                continue
            return None
        seen = 0
        while isinstance(node, dict) and "v" not in node and "s" in node and seen < 64:
            node = node["s"]
            seen += 1
        if isinstance(node, dict) and "v" in node:
            return node
        return None

    def sample(self, rng):
        sampled = {}
        for name in self.order:
            if name == "userAgent":
                sampled[name] = self.pick_ua(rng)
                continue
            node = self.nodes[name]
            parents = node.get("parents", [])
            if not all(p in sampled for p in parents):
                continue
            parent_indices = [sampled[p] for p in parents]
            leaf = self.lookup(node["cpt"], parent_indices)
            if leaf is None:
                sampled[name] = 0
                continue
            values = leaf["v"]
            probs = leaf["p"]
            total = sum(p for p in probs if p > 0)
            if total <= 0:
                sampled[name] = values[0]
                continue
            roll = rng.random() * total
            chosen = values[0]
            for value, prob in zip(values, probs):
                if prob <= 0:
                    continue
                chosen = value
                roll -= prob
                if roll <= 0:
                    break
            sampled[name] = chosen
        return sampled


def os_of_user_agent(ua):
    if "Windows NT" in ua:
        return "windows"
    if "Macintosh" in ua or "Mac OS X" in ua:
        return "macos"
    return "linux"


def build_browserforge_tables(payload, draws=DRAWS, seed=20270102):
    net = Network(payload)
    rng = random.Random(seed)
    gpu_counts = Counter()
    font_counts = defaultdict(Counter)
    os_counts = Counter()
    memory_counts = Counter()
    hw_counts = Counter()
    for _ in range(draws):
        sampled = net.sample(rng)
        os_name = os_of_user_agent(net.text("userAgent", sampled["userAgent"]))
        os_counts[os_name] += 1
        gpu_counts[sampled.get("webgl", 0)] += 1
        raw_fonts = strip_stringified(net.nodes["fonts"]["values"][sampled.get("fonts", 0)])
        if isinstance(raw_fonts, list):
            for font in set(raw_fonts):
                if isinstance(font, str) and font:
                    font_counts[os_name][font] += 1
        raw_mem = strip_stringified(net.nodes["deviceMemory"]["values"][sampled.get("deviceMemory", 0)])
        if raw_mem not in (None, "*MISSING_VALUE*"):
            memory_counts[str(raw_mem)] += 1
        raw_hw = strip_stringified(net.nodes["hardwareConcurrency"]["values"][sampled.get("hardwareConcurrency", 0)])
        if raw_hw:
            hw_counts[str(raw_hw)] += 1

    # WebGL sampling table: one entry per GPU value of the BrowserForge node.
    webgl_values = net.nodes["webgl"]["values"]
    entries = []
    for index, value in enumerate(webgl_values):
        if value is None:
            continue
        entries.append(
            {
                "index": index,
                "vendor": value.get("vendor", ""),
                "renderer": value.get("renderer", ""),
                "version": value.get("version", "WebGL 1.0"),
                "extensions": value.get("extensions") or [],
                "params": value.get("params") or {},
                "weight": gpu_counts.get(index, 0),
            }
        )
    webgl_table = {
        "source": "browserforge 2.0.1 webgl node (Camoufox sampling table) sampled top-down",
        "draws": draws,
        "seed": seed,
        "entries": entries,
    }

    font_table = {"source": "browserforge 2.0.1 fonts node sampled top-down", "draws": draws, "seed": seed, "os": {}}
    for os_name, counter in font_counts.items():
        total = os_counts[os_name]
        frequencies = {
            font: round(count / total, 6)
            for font, count in counter.most_common()
        }
        font_table["os"][os_name] = {
            "draws": total,
            "fonts": len(frequencies),
            "frequency": frequencies,
        }
    font_table["os_draws"] = dict(os_counts)
    font_table["device_memory"] = dict(memory_counts.most_common())
    font_table["hardware_concurrency"] = dict(hw_counts.most_common())
    return webgl_table, font_table


def collect_audio_samples(baseline_root):
    audio_samples = defaultdict(Counter)
    voices = defaultdict(Counter)
    sources = []
    pattern = os.path.join(baseline_root, "**", "*.json")
    for path in sorted(glob.glob(pattern, recursive=True)):
        try:
            with open(path, "r", encoding="utf-8") as fh:
                data = json.load(fh)
        except (OSError, ValueError):
            continue
        if not isinstance(data, dict) or "runs" not in data:
            continue
        engine = data.get("engine", "unknown")
        used = 0
        for run in data.get("runs", []):
            probe = (run.get("probe") or {}).get("raw") or {}
            ua = (run.get("probe") or {}).get("ua") or probe.get("navigator", {}).get("userAgent") or ""
            os_name = os_of_user_agent(ua)
            audio = probe.get("audio")
            if isinstance(audio, str):
                try:
                    audio = float(audio)
                except ValueError:
                    audio = None
            if isinstance(audio, (int, float)):
                audio_samples[os_name][round(float(audio), 6)] += 1
                used += 1
            speech = probe.get("speechVoices")
            if isinstance(speech, str) and speech:
                voices[os_name][speech] += 1
                used += 1
        if used:
            sources.append(os.path.relpath(path, os.path.dirname(os.path.dirname(os.path.dirname(baseline_root)))))
    table = {
        "source": "tools/fingerprint-baseline measured probe results (AudioContext + speechSynthesis.getVoices)",
        "files": sources,
        "os": {},
    }
    for os_name in sorted(set(audio_samples) | set(voices)):
        samples = audio_samples.get(os_name, Counter())
        total = sum(samples.values())
        voice_rows = []
        for joined, count in voices.get(os_name, Counter()).most_common():
            entries = []
            for item in joined.split("|"):
                items = item.split(":")
                if len(items) >= 2 and items[0]:
                    entries.append(
                        {
                            "name": ":".join(items[:-1]),
                            "lang": items[-1] or "en-US",
                            "voice_uri": "Google US English" in items[0] and "Google" or "",
                        }
                    )
            voice_rows.append({"voices": entries, "weight": count})
        table["os"][os_name] = {
            "audio": {
                "total_measurements": total,
                "samples": [{"value": value, "weight": count} for value, count in samples.most_common()],
            },
            "speech_voices": voice_rows,
        }
    return table


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browserforge", default="data/browserforge.json.gz")
    parser.add_argument("--baseline-root", default="../../../tools/fingerprint-baseline/results")
    parser.add_argument("--out-dir", default="data")
    parser.add_argument("--draws", type=int, default=DRAWS)
    args = parser.parse_args()

    with gzip.open(args.browserforge, "rt", encoding="utf-8") as fh:
        payload = json.load(fh)

    os.makedirs(args.out_dir, exist_ok=True)
    webgl_table, font_table = build_browserforge_tables(payload, draws=args.draws)
    audio_table = collect_audio_samples(args.baseline_root)

    outputs = {
        "webgl_samples.json.gz": webgl_table,
        "font_frequencies.json.gz": font_table,
        "audio_context.json.gz": audio_table,
    }
    for name, table in outputs.items():
        path = os.path.join(args.out_dir, name)
        raw = json.dumps(table, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
        with gzip.GzipFile(path, "wb", compresslevel=9, mtime=0) as fh:
            fh.write(raw)
        print(f"wrote {path}: {os.path.getsize(path)} bytes ({len(raw)} raw)")


if __name__ == "__main__":
    main()
