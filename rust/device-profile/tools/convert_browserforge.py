#!/usr/bin/env python3
"""Convert BrowserForge's Bayesian fingerprint network into device-profile static data.

BrowserForge (and Camoufox, which embeds the same fingerprint network) ships
``fingerprint.json.gz``: a Bayesian network whose CPTs encode real-world
correlations between user agent, OS, GPU, screen, locale, fonts and WebGL
parameters. This script trims that network to the nodes FastInk's
``DeviceProfile`` consumes and writes ``data/browserforge.json`` which the
Rust crate embeds with ``include_str!``.

Usage::

    python3 tools/convert_browserforge.py \
        /usr/local/lib/python3.13/dist-packages/browserforge/data/fingerprint.json.gz \
        data/browserforge.json
"""

import gzip
import json
import sys

# Nodes the DeviceProfile consumes. Parent closure is added automatically.
WANTED = [
    "userAgent",
    "platform",
    "vendor",
    "cpu.arch",
    "videoCard",
    "screen",
    "hardwareConcurrency",
    "deviceMemory",
    "intl.locale",
    "location.country",
    "navigator.languages",
    "navigator.language",
    "fonts",
    "webgl",
    "doNotTrack",
]

# Desktop Chrome user agents are the only ones the single-engine browser
# claims; the Rust sampler restricts the root node to these indices.
CHROME_DESKTOP_OS = ("Windows NT", "Macintosh", "X11; Linux")


def is_desktop_chrome(ua):
    if "Chrome/" not in ua:
        return False
    if "Mobile" in ua or "Edg/" in ua or "OPR/" in ua or "SamsungBrowser" in ua:
        return False
    return any(marker in ua for marker in CHROME_DESKTOP_OS)


def strip_prefix(value):
    if isinstance(value, str) and value.startswith("*STRINGIFIED*"):
        return json.loads(value[len("*STRINGIFIED*"):])
    return value


def compact_webgl(value):
    """Keep only the fields DeviceProfile.webgl needs: vendor, renderer, version,
    extensions and the WebGL parameter sampling table."""
    if value == "*MISSING_VALUE*":
        return None
    data = strip_prefix(value)
    params = {}
    for entry in data.get("params", {}).values():
        params[entry["name"]] = entry.get("value")
    return {
        "vendor": data.get("vendor", ""),
        "renderer": data.get("renderer", ""),
        "version": data.get("version", "WebGL 1.0"),
        "extensions": data.get("supportedExtensions") or [],
        "params": params,
    }


def main(src, dst):
    with gzip.open(src, "rt", encoding="utf-8") as fh:
        net = json.load(fh)
    nodes = {node["name"]: node for node in net["nodes"]}

    keep = set(WANTED)
    changed = True
    while changed:
        changed = False
        for name in list(keep):
            for parent in nodes[name].get("parents", []):
                if parent not in keep:
                    keep.add(parent)
                    changed = True

    out_nodes = {}
    for raw in net["nodes"]:
        n = raw["name"]
        if n not in keep:
            continue
        node = {"parents": list(raw.get("parents", [])), "values": list(raw["values"])}
        if "cpt" in raw:
            node["cpt"] = raw["cpt"]
        if n == "webgl":
            node["values"] = [compact_webgl(v) for v in raw["values"]]
        out_nodes[n] = node

    ua_values = nodes["userAgent"]["values"]
    allowed = [i for i, ua in enumerate(ua_values) if is_desktop_chrome(ua)]

    payload = {
        "source": "browserforge 2.0.1 fingerprint.json.gz (browserforge-network/1)",
        "nodes": out_nodes,
        "chrome_desktop_user_agents": allowed,
    }
    text = json.dumps(payload, separators=(",", ":"), ensure_ascii=False)
    with open(dst, "w", encoding="utf-8") as fh:
        fh.write(text)
    print(f"wrote {dst}: {len(text)} bytes, {len(out_nodes)} nodes, {len(allowed)} chrome desktop uas")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        raise SystemExit(2)
    main(sys.argv[1], sys.argv[2])
