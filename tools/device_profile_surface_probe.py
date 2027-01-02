#!/usr/bin/env python3
"""Probe the page-level APIs that consume FASTINK_DEVICE_PROFILE and compare
each measured value with the profile.

Usage:
    python3 tools/device_profile_surface_probe.py --binary /root/obscura/target/release-dist/obscura \
        --profile <profile.json> [--stealth]
"""
import argparse
import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

PROBE_JS = r"""
(async function () {
  const out = {};
  const c = navigator.connection;
  out.connection = {
    effectiveType: c.effectiveType,
    downlink: c.downlink,
    rtt: c.rtt,
    saveData: c.saveData,
    type: c.type,
  };
  out.permissions = {};
  for (const name of ['geolocation', 'notifications', 'camera', 'microphone', 'clipboard-read']) {
    try {
      out.permissions[name] = (await navigator.permissions.query({ name })).state;
    } catch (e) {
      out.permissions[name] = 'ERR:' + e;
    }
  }
  out.mediaDevices = (await navigator.mediaDevices.enumerateDevices()).map(function (d) {
    return { kind: d.kind, deviceId: d.deviceId, groupId: d.groupId, label: d.label, ctor: d.constructor.name };
  });
  const st = await navigator.storage.estimate();
  out.storage = { quota: st.quota, usage: st.usage, persisted: await navigator.storage.persisted() };
  const dtf = Intl.DateTimeFormat().resolvedOptions();
  const dtfHour = new Intl.DateTimeFormat(undefined, { hour: 'numeric' }).resolvedOptions();
  const nf = Intl.NumberFormat().resolvedOptions();
  out.intl = {
    dateTimeLocale: dtf.locale,
    timeZone: dtf.timeZone,
    calendar: dtf.calendar,
    numberingSystem: dtf.numberingSystem,
    hourCycle: dtfHour.hourCycle,
    numberLocale: nf.locale,
    numberNumberingSystem: nf.numberingSystem,
    sampleNumber: (1234567.89).toLocaleString(),
  };
  const plugins = navigator.plugins;
  const plugin0 = plugins[0];
  out.plugins = {
    length: plugins.length,
    names: Array.prototype.map.call(plugins, function (p) { return p.name; }),
    firstToStringTag: Object.prototype.toString.call(plugin0),
    freshIndex: plugin0 !== plugins[0],
    protoHasName: (function () {
      const d = Object.getOwnPropertyDescriptor(Plugin.prototype, 'name');
      return !!(d && d.get);
    })(),
    namedEnumerable: (function () {
      const d = Object.getOwnPropertyDescriptor(plugins, 'PDF Viewer');
      return d ? d.enumerable : null;
    })(),
    namedWorks: plugins['PDF Viewer'] ? plugins['PDF Viewer'].name : null,
    ownKeysOnPlugin: Object.keys(plugin0),
    mimeLength: navigator.mimeTypes.length,
    mimeNames: Array.prototype.map.call(navigator.mimeTypes, function (m) { return m.type; }),
    mimeProtoHasType: (function () {
      const d = Object.getOwnPropertyDescriptor(MimeType.prototype, 'type');
      return !!(d && d.get);
    })(),
  };
  const b = await navigator.getBattery();
  out.battery = {
    charging: b.charging,
    chargingTime: b.chargingTime,
    dischargingTime: b.dischargingTime === Infinity ? 'Infinity' : b.dischargingTime,
    level: b.level,
  };
  out.speechVoices = speechSynthesis.getVoices().map(function (v) {
    return { name: v.name, lang: v.lang, localService: v.localService, default: v.default, voiceURI: v.voiceURI };
  });
  out.screen = { availLeft: screen.availLeft, availTop: screen.availTop };
  out.deviceMemory = navigator.deviceMemory;
  out.hardwareConcurrency = navigator.hardwareConcurrency;
  out.native = {
    connectionDownlink: String(Object.getOwnPropertyDescriptor(NetworkInformation.prototype, 'downlink').get),
    screenAvailLeft: String(Object.getOwnPropertyDescriptor(Screen.prototype, 'availLeft').get),
    deviceMemory: String(Object.getOwnPropertyDescriptor(Navigator.prototype, 'deviceMemory').get),
    navigatorPlugins: String(Object.getOwnPropertyDescriptor(Navigator.prototype, 'plugins').get),
    pluginArrayOwnKeys: Object.keys(plugins),
  };
  return JSON.stringify(out);
})()
"""


def validate_profile(profile):
    problems = []
    screen = profile.get("screen") or {}
    height = screen.get("height")
    avail_height = screen.get("availHeight")
    if isinstance(height, (int, float)) and isinstance(avail_height, (int, float)):
        if avail_height >= height:
            problems.append(
                f"screen.availHeight ({avail_height}) must be < screen.height ({height}); "
                "equal values make CreepJS flag noTaskbar"
            )
    renderer = str(profile.get("webglRenderer") or "")
    if "SwiftShader" in renderer:
        problems.append(
            "webglRenderer contains SwiftShader, which makes CreepJS flag hasSwiftShader; "
            "use a real GPU string such as llvmpipe"
        )
    if problems:
        raise SystemExit("invalid device profile:\n  - " + "\n  - ".join(problems))


def run_probe(binary, profile, stealth):
    js = PROBE_JS.strip().rstrip(";")
    html = (
        "<!doctype html><html><body><script>window.__r='';"
        "try{(" + js + ").then(function(r){window.__r=r;},"
        "function(e){window.__r=JSON.stringify({promiseErr:String(e)});});}"
        "catch(e){window.__r=JSON.stringify({syncErr:String(e)});}</script></body></html>"
    )
    directory = tempfile.mkdtemp(prefix="device-profile-probe-")
    Path(directory, "probe.html").write_text(html)

    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **kw):
            super().__init__(*a, directory=directory, **kw)

        def log_message(self, *a):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    port = server.server_address[1]
    threading.Thread(target=server.serve_forever, daemon=True).start()
    env = os.environ.copy()
    env["FASTINK_DEVICE_PROFILE"] = json.dumps(profile)
    tz = profile.get("timezone") or (profile.get("intl") or {}).get("time_zone")
    if tz:
        env["TZ"] = tz
    cmd = [binary]
    if stealth:
        cmd.append("--stealth")
    cmd += [
        "--allow-private-network",
        "fetch",
        "--quiet",
        "--wait",
        "2",
        "--eval",
        "window.__r",
        f"http://127.0.0.1:{port}/probe.html",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=120, env=env)
    server.shutdown()
    raw = proc.stdout.strip()
    try:
        return json.loads(raw)
    except Exception:
        print("RAW_OUT:", raw[:4000])
        print("STDERR:", proc.stderr[-2000:])
        raise SystemExit(2)


CHECKS = []


def check(name, measured, expected):
    ok = measured == expected
    CHECKS.append((name, measured, expected, ok))
    return ok


def compare(profile, measured):
    connection = profile.get("connection", {})
    m = measured.get("connection", {})
    check("connection.effectiveType", m.get("effectiveType"), connection.get("effective_type"))
    check("connection.downlink", m.get("downlink"), connection.get("downlink"))
    check("connection.rtt", m.get("rtt"), connection.get("rtt"))
    check("connection.saveData", m.get("saveData"), connection.get("save_data"))

    permissions = profile.get("permissions", {})
    mp = measured.get("permissions", {})
    for perm in ("geolocation", "notifications", "camera", "microphone"):
        check(f"permissions.{perm}", mp.get(perm), permissions.get(perm))
    check("permissions.clipboard-read", mp.get("clipboard-read"), permissions.get("clipboard_read"))

    md = profile.get("mediaDevices", {})
    devices = measured.get("mediaDevices", [])
    by_kind = {}
    for device in devices:
        by_kind[device["kind"]] = by_kind.get(device["kind"], 0) + 1
    check("mediaDevices.audioinput", by_kind.get("audioinput", 0), md.get("audioinput"))
    check("mediaDevices.audiooutput", by_kind.get("audiooutput", 0), md.get("audiooutput"))
    check("mediaDevices.videoinput", by_kind.get("videoinput", 0), md.get("videoinput"))
    if md.get("labels_hidden"):
        check("mediaDevices.labels_hidden", all(d["label"] == "" for d in devices), True)

    storage = profile.get("storage", {})
    ms = measured.get("storage", {})
    check("storage.quota", ms.get("quota"), int(storage.get("quota_mb", 0)) * 1024 * 1024)
    check("storage.usage", ms.get("usage"), storage.get("usage"))
    check("storage.persisted", ms.get("persisted"), storage.get("persisted"))

    intl_profile = profile.get("intl", {})
    mi = measured.get("intl", {})
    check("intl.locale", mi.get("dateTimeLocale"), intl_profile.get("locale"))
    check("intl.timeZone", mi.get("timeZone"), intl_profile.get("time_zone"))
    check("intl.calendar", mi.get("calendar"), intl_profile.get("calendar"))
    check("intl.numberingSystem", mi.get("numberingSystem"), intl_profile.get("numbering_system"))
    check("intl.numberLocale", mi.get("numberLocale"), intl_profile.get("locale"))
    check("intl.hourCycle", mi.get("hourCycle"), intl_profile.get("hour_cycle"))

    plugin_profile = profile.get("plugins") or []
    mp_plugins = measured.get("plugins", {})
    check("plugins.length", mp_plugins.get("length"), len(plugin_profile))
    check("plugins.names", mp_plugins.get("names"), [p.get("name") for p in plugin_profile])
    check("plugins.firstToStringTag", mp_plugins.get("firstToStringTag"), "[object Plugin]")
    check("plugins.freshIndex", mp_plugins.get("freshIndex"), True)
    check("plugins.protoHasName", mp_plugins.get("protoHasName"), True)
    check("plugins.namedEnumerable", mp_plugins.get("namedEnumerable"), False)
    check("plugins.namedWorks", mp_plugins.get("namedWorks"), "PDF Viewer")
    check("plugins.ownKeysOnPlugin", mp_plugins.get("ownKeysOnPlugin"), ["0", "1"])
    mime_profile = profile.get("mimeTypes") or []
    check("mimeTypes.length", mp_plugins.get("mimeLength"), len(mime_profile))
    check("mimeTypes.types", mp_plugins.get("mimeNames"), [m.get("type") for m in mime_profile])
    check("mimeTypes.protoHasType", mp_plugins.get("mimeProtoHasType"), True)

    battery = profile.get("battery", {})
    mb = measured.get("battery", {})
    check("battery.charging", mb.get("charging"), battery.get("charging"))
    check("battery.chargingTime", mb.get("chargingTime"), battery.get("charging_time"))
    expected_discharging = battery.get("discharging_time")
    if expected_discharging is None:
        expected_discharging = "Infinity"
    check("battery.dischargingTime", mb.get("dischargingTime"), expected_discharging)
    check("battery.level", mb.get("level"), battery.get("level"))

    voices_profile = profile.get("speechVoices") or []
    check(
        "speechVoices.names",
        [v.get("name") for v in measured.get("speechVoices", [])],
        [v.get("name") for v in voices_profile],
    )
    check(
        "speechVoices.langs",
        [v.get("lang") for v in measured.get("speechVoices", [])],
        [v.get("lang") for v in voices_profile],
    )

    screen = profile.get("screen", {})
    mscreen = measured.get("screen", {})
    check("screen.availLeft", mscreen.get("availLeft"), screen.get("availLeft"))
    check("screen.availTop", mscreen.get("availTop"), screen.get("availTop"))
    check("navigator.deviceMemory", measured.get("deviceMemory"), profile.get("deviceMemory"))
    check("navigator.hardwareConcurrency", measured.get("hardwareConcurrency"), profile.get("hardwareConcurrency"))

    native = measured.get("native", {})
    for key in ("connectionDownlink", "screenAvailLeft", "deviceMemory", "navigatorPlugins"):
        text = native.get(key, "")
        check(f"native.{key}", "[native code]" in text, True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="/root/obscura/target/release-dist/obscura")
    ap.add_argument("--profile", required=True, help="path to FASTINK_DEVICE_PROFILE JSON")
    ap.add_argument("--stealth", action="store_true")
    ap.add_argument("--json-out")
    args = ap.parse_args()
    profile = json.loads(Path(args.profile).read_text())
    validate_profile(profile)
    measured = run_probe(args.binary, profile, args.stealth)
    if os.environ.get("PROBE_DEBUG"): print("MEASURED", json.dumps(measured)[:2000])
    compare(profile, measured)
    if args.json_out:
        Path(args.json_out).write_text(json.dumps({"measured": measured}, indent=2, ensure_ascii=False))
    width = max(len(name) for name, _, _, _ in CHECKS)
    for name, got, expected, ok in CHECKS:
        print(f"{'PASS' if ok else 'FAIL'}  {name.ljust(width)}  measured={got!r}  profile={expected!r}")
    failed = sum(1 for *_, ok in CHECKS if not ok)
    print(f"\n{len(CHECKS) - failed}/{len(CHECKS)} checks match the profile")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
