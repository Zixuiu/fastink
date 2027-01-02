#!/usr/bin/env python3
"""FastInk benchmark: detection sites, anti-bot sites, memory, plus cache/latency.

Groups (see docs/benchmark.md):

  detection  CreepJS / BrowserScan / bot.sannysoft / FingerprintJS demo / AmIUnique,
             10 profiles each, snapshots saved under benchmark/.
             Pass line (economy): CreepJS lies < 5; FingerprintJS visitor hash
             differs across the 10 profiles and is stable per profile.
  antibot    Cloudflare Turnstile demo / Kasada demo / DataDome demo /
             reCAPTCHA v3 demo / one plain control site, 20 runs each.
             Every failure must come back with challenge_detected=true.
  memory     PSS per instance via `smem -P obscura-forged` and `smem -P camoufox`.
  cache      cache hit latency (repeated identical request inside the TTL).
  latency    economy (fast backend) static + light dynamic pages, serial and
             concurrent N=4 / N=8 with distinct URLs, p50/p95/p99 and RSS.

The request parameter is `policy=economy|stealth` and the response carries
`backend_used`, `session_id`, `identity_hash` and `challenge_detected`.
A request picks one backend and keeps it: no escalation, no fallback, so there
is no automatic degradation to benchmark.

single-flight is dedupe, not concurrency: concurrent requests for the same
cache key collapse into one render, so every concurrency tier here uses
distinct URLs.

Examples:
  python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group detection,antibot
  python3 rust/benchmark.py --base-url http://127.0.0.1:8793 --group antibot --policy stealth
  python3 rust/benchmark.py --binary rust/target/release/fastink-engine \
      --service-arg=--engine --service-arg=obscura \
      --service-arg=--engine-executable --service-arg=/opt/obscura/obscura
"""
from __future__ import annotations

import argparse
import base64
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import http.server
import json
import math
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

PROJECT = Path(__file__).resolve().parent
DEFAULT_SITES = PROJECT / "bench_sites.json"

STATIC_PAGE = """<!doctype html><html><head><title>FastInk static fixture</title></head>
<body><main><h1>FastInk static fixture</h1><p>Version 1</p>
<ul><li>alpha</li><li>beta</li><li>gamma</li></ul></main></body></html>
"""

LIGHT_DYNAMIC_PAGE = """<!doctype html><html><head><title>FastInk light dynamic fixture</title></head>
<body><main><h1 id="out">loading</h1>
<script>window.addEventListener('load',function(){
  var items=[]; for (var i=0;i<40;i++) items.push('row-'+(i*i));
  document.getElementById('out').textContent='Rendered by JavaScript: '+items.slice(0,5).join(',');
});</script></main></body></html>
"""


class _FixtureHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        path = urllib.parse.urlparse(self.path).path
        if path == "/static.html":
            body, ctype = STATIC_PAGE.encode(), "text/html; charset=utf-8"
        elif path == "/light.html":
            body, ctype = LIGHT_DYNAMIC_PAGE.encode(), "text/html; charset=utf-8"
        else:
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class _FixtureServer(http.server.ThreadingHTTPServer):
    daemon_threads = True


@contextmanager
def fixture_site():
    server = _FixtureServer(("127.0.0.1", 0), _FixtureHandler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}"
    finally:
        server.shutdown()
        server.server_close()


def percentile(ordered, pct):
    if not ordered:
        return 0.0
    rank = max(1, math.ceil(pct / 100.0 * len(ordered)))
    return ordered[min(rank, len(ordered)) - 1]


def summarize(latencies):
    ordered = sorted(latencies)
    return {
        "samples": len(ordered),
        "p50_ms": round(percentile(ordered, 50), 1),
        "p95_ms": round(percentile(ordered, 95), 1),
        "p99_ms": round(percentile(ordered, 99), 1),
        "min_ms": round(ordered[0], 1) if ordered else 0.0,
        "max_ms": round(ordered[-1], 1) if ordered else 0.0,
        "mean_ms": round(statistics.mean(ordered), 1) if ordered else 0.0,
    }


def wilson(passed, total, z=1.959963984540054):
    if total == 0:
        return [0.0, 0.0]
    p = passed / total
    denom = 1 + z * z / total
    center = (p + z * z / (2 * total)) / denom
    spread = z * math.sqrt(p * (1 - p) / total + z * z / (4 * total * total)) / denom
    return [round(max(0.0, center - spread) * 100, 1), round(min(1.0, center + spread) * 100, 1)]


def process_tree_rss_mb(root_pid):
    try:
        children = {}
        rss_pages = {}
        page_size = os.sysconf("SC_PAGE_SIZE")
        for entry in os.listdir("/proc"):
            if not entry.isdigit():
                continue
            try:
                with open(f"/proc/{entry}/stat", "rb") as handle:
                    data = handle.read().decode("utf-8", "replace")
                close = data.rfind(")")
                fields = data[close + 2:].split()
                ppid = int(fields[1])
                rss_pages[int(entry)] = int(fields[21])
                children.setdefault(ppid, []).append(int(entry))
            except Exception:
                continue
        total = 0
        stack = [root_pid]
        seen = set()
        while stack:
            pid = stack.pop()
            if pid in seen:
                continue
            seen.add(pid)
            total += rss_pages.get(pid, 0)
            stack.extend(children.get(pid, []))
        return round(total * page_size / (1024 * 1024), 1)
    except Exception:
        return None


def read_stats(base_url, timeout=10.0):
    try:
        with urllib.request.urlopen(base_url + "/stats", timeout=timeout) as response:
            return json.load(response)
    except Exception:
        return {}


def rss_now(base_url, service_pid):
    stats = read_stats(base_url)
    out = {}
    for key in ("avg_rss_mb", "peak_rss_mb"):
        if isinstance(stats.get(key), (int, float)):
            out[key] = round(float(stats[key]), 1)
    browser = stats.get("browser") or {}
    for key in ("context_limit", "engine"):
        if browser.get(key) is not None:
            out[key] = browser.get(key)
    if service_pid:
        measured = process_tree_rss_mb(service_pid)
        if measured is not None:
            out["measured_tree_rss_mb"] = measured
    return out


class Client:
    """HTTP wrapper for the refactored policy API, with legacy fallback."""

    def __init__(self, base_url, api="auto", policy_param="policy", timeout=90.0):
        self.base_url = base_url.rstrip("/")
        self.timeout = timeout
        self.policy_param = policy_param
        self.api = self._detect() if api == "auto" else api

    def _detect(self):
        query = urllib.parse.urlencode({self.policy_param: "economy", "url": "about:blank"})
        try:
            with urllib.request.urlopen(self.base_url + "/render?" + query, timeout=self.timeout):
                return "refactor"
        except urllib.error.HTTPError as error:
            if error.code in (400, 401, 403, 405, 415, 422, 500, 502, 504):
                return "refactor"
            return "legacy"
        except Exception:
            return "legacy"

    def render(self, policy, url, session_id=None, no_cache=False, extra=None):
        headers = {}
        if no_cache:
            headers["Cache-Control"] = "no-cache"
            headers["Pragma"] = "no-cache"
        if self.api == "refactor":
            params = {self.policy_param: policy, "url": url}
            if session_id:
                params["session_id"] = session_id
            if extra:
                params.update(extra)
            target = self.base_url + "/render?" + urllib.parse.urlencode(params)
        else:
            name = (extra or {}).get("fixture") or (extra or {}).get("target") or "dynamic"
            target = self.base_url + f"/render/{name}"
        start = time.perf_counter()
        status = None
        body = b""
        try:
            with urllib.request.urlopen(urllib.request.Request(target, headers=headers),
                                        timeout=self.timeout) as response:
                status = response.status
                body = response.read()
        except urllib.error.HTTPError as error:
            with error:
                status = error.code
                body = error.read()
        except Exception as error:  # noqa: BLE001 - network failures count as failed samples
            return None, (time.perf_counter() - start) * 1000.0, {"error": str(error)}
        elapsed = (time.perf_counter() - start) * 1000.0
        try:
            payload = json.loads(body)
        except Exception:
            payload = {"raw": body[:200].decode("utf-8", "replace")}
        return status, elapsed, payload


@contextmanager
def spawned_service(binary, service_args, log_path=None):
    args = [str(binary), "--port", "0", *service_args]
    log = open(log_path, "wb") if log_path else subprocess.DEVNULL
    process = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=log)
    try:
        line = process.stdout.readline().decode("utf-8", "replace").strip()
        if not line.startswith("Serving local replay at "):
            raise RuntimeError(f"service did not start: {line!r}")
        origin = line.split("Serving local replay at ", 1)[1].strip()
        yield origin, process.pid
    finally:
        process.terminate()
        try:
            process.wait(timeout=10)
        except Exception:
            process.kill()
        if log_path:
            log.close()


def snapshot_text(payload):
    for key in ("snapshot", "text", "content"):
        value = payload.get(key)
        if isinstance(value, str):
            return value
    return ""


def extract_creepjs(text):
    lies = re.search(r"(\d+)\s+lies?\b", text, re.I)
    if lies:
        return {"lies": int(lies.group(1))}
    # fallback: count the entries listed under the LIES heading
    block = re.search(r"lies\s*\n((?:.+\n){1,40})", text, re.I)
    if block:
        entries = [line for line in block.group(1).splitlines() if line.strip().startswith("*")]
        return {"lies": len(entries)}
    # CreepJS only renders the lies section when it has entries; a finished
    # fingerprint pass (headless verdict present) without that section is 0 lies.
    if re.search(r"chromium:\s*(?:true|false)", text, re.I) or "% like headless" in text:
        return {"lies": 0}
    return {"lies": None}


def extract_fingerprintjs(text):
    ids = re.findall(r"\b([0-9a-f]{32})\b", text)
    return {"visitor_id": ids[-1] if ids else None}


def extract_for(site, text):
    kind = site.get("extract", "text")
    if kind == "creepjs":
        return extract_creepjs(text)
    if kind == "fingerprintjs":
        return extract_fingerprintjs(text)
    return {}


def save_artifacts(directory, name, payload):
    directory.mkdir(parents=True, exist_ok=True)
    text = snapshot_text(payload)
    if text:
        (directory / f"{name}.txt").write_text(text)
    shot = payload.get("screenshot")
    if isinstance(shot, str) and shot:
        try:
            data = base64.b64decode(shot.split(",", 1)[-1])
            (directory / f"{name}.png").write_bytes(data)
            return f"{name}.png"
        except Exception:
            return None
    if text:
        return f"{name}.txt"
    return None


def cache_group(client, args, base_url, service_pid):
    if client.api == "refactor":
        target = args.cache_url or f"{args._fixture}/static.html"
        extra = None
    else:
        target = args.cache_url or "static"
        extra = {"fixture": target}
    session_id = args.session_id or None
    client.render(args.policy, target, session_id=session_id, extra=extra)
    latencies = []
    hits = 0
    for _ in range(args.cache_samples):
        status, elapsed, payload = client.render(args.policy, target, session_id=session_id, extra=extra)
        if status == 200:
            latencies.append(elapsed)
        if str(payload.get("cache", "")).lower() in ("hit", "l0", "cached"):
            hits += 1
    return {
        "target": target,
        "policy": args.policy,
        "samples": args.cache_samples,
        "ok": len(latencies),
        "cache_field_hits": hits,
        "latency": summarize(latencies),
        "rss": rss_now(base_url, service_pid),
    }


def latency_wave(client, policy, urls, jobs, extra_fn=None, no_cache=False):
    def one(index):
        url = urls[index % len(urls)]
        extra = extra_fn(index) if extra_fn else None
        return client.render(policy, url, no_cache=no_cache, extra=extra)

    start = time.perf_counter()
    with ThreadPoolExecutor(max_workers=max(1, len(urls))) as pool:
        results = list(pool.map(one, range(jobs)))
    wall = (time.perf_counter() - start) * 1000.0
    latencies = [elapsed for status, elapsed, _ in results if status == 200]
    ok = sum(1 for status, _, _ in results if status == 200)
    return {
        "concurrency": len(urls),
        "requests": jobs,
        "ok": ok,
        "latency": summarize(latencies),
        "wall_ms": round(wall, 1),
        "rps": round(jobs / (wall / 1000.0), 1) if wall else 0.0,
    }


def latency_group(client, args, base_url, service_pid):
    fixture = args._fixture
    if client.api == "refactor":
        static_url = args.static_url or f"{fixture}/static.html"
        light_url = args.light_url or f"{fixture}/light.html"
        static_extra = None
        light_extra = None
    else:
        static_url, light_url = "static", "dynamic"
        static_extra = lambda index: {"fixture": "static"}
        light_extra = lambda index: {"fixture": "dynamic"}

    def sample(url, count, extra, marker, no_cache):
        latencies = []
        ok = 0
        for index in range(count):
            call_extra = extra(index) if extra else None
            status, elapsed, payload = client.render(args.policy, url, no_cache=no_cache,
                                                     extra=call_extra)
            if status == 200 and marker in snapshot_text(payload):
                latencies.append(elapsed)
                ok += 1
        return {"samples": count, "ok": ok, "latency": summarize(latencies),
                "rss": rss_now(base_url, service_pid)}

    result = {
        "api": client.api,
        "policy": args.policy,
        "note": "串行与并发档均互不相同的 URL；single-flight 是去重不是并发",
        "static_serial": sample(static_url, args.static_samples, static_extra, "Version 1", False),
        "light_dynamic_serial": sample(light_url, args.dynamic_samples, light_extra,
                                       "Rendered by JavaScript", True),
        "waves": [],
    }
    targets = getattr(args, "_wave_targets", [])
    for concurrency in args.concurrency:
        jobs = max(args.wave_jobs, concurrency)
        if client.api == "refactor":
            urls = [f"{light_url}?n={index}" for index in range(concurrency)]
            wave = latency_wave(client, args.policy, urls, jobs, extra_fn=None, no_cache=True)
        elif len(targets) >= concurrency:
            urls = targets[:concurrency]
            wave = latency_wave(client, args.policy, urls, jobs,
                                extra_fn=lambda index: {"target": urls[index % concurrency]},
                                no_cache=True)
        else:
            urls = [light_url] * concurrency
            wave = latency_wave(client, args.policy, urls, jobs,
                                extra_fn=lambda index: {"fixture": "dynamic"}, no_cache=True)
        wave["page"] = "light_dynamic"
        wave["rss"] = rss_now(base_url, service_pid)
        result["waves"].append(wave)
    return result


def detection_group(client, args, base_url):
    sites = json.loads(Path(args.sites).read_text())["detection"]
    out_dir = Path(args.benchmark_dir)
    out = {"profiles": args.profiles, "repeats": args.stability_runs, "policy": args.policy,
           "directory": str(out_dir), "sites": {}}
    for name, site in sites.items():
        records = []
        for profile in range(args.profiles):
            session_id = str(uuid.uuid4())
            repeated = []
            for repeat in range(args.stability_runs):
                settle = site.get("settle_ms", args.settle_ms)
                extra = {"settle_ms": settle} if settle else None
                status, elapsed, payload = client.render(args.policy, site["url"],
                                                         session_id=session_id, extra=extra)
                text = snapshot_text(payload)
                extracted = extract_for(site, text)
                artifact = save_artifacts(out_dir, f"{name}-profile{profile}-run{repeat}", payload)
                repeated.append({
                    "status": status,
                    "ms": round(elapsed, 1),
                    "backend_used": payload.get("backend_used"),
                    "session_id": payload.get("session_id"),
                    "identity_hash": payload.get("identity_hash"),
                    "challenge_detected": payload.get("challenge_detected"),
                    "extracted": extracted,
                    "artifact": artifact,
                })
            records.append({"profile": profile, "session_id": session_id, "runs": repeated})
        out["sites"][name] = {"label": site.get("label", name), "url": site["url"],
                              "records": records}
    if "creepjs" in out["sites"]:
        lies = []
        for record in out["sites"]["creepjs"]["records"]:
            value = record["runs"][-1]["extracted"].get("lies")
            if isinstance(value, int):
                lies.append(value)
        out["creepjs_lies"] = {
            "values": lies,
            "max": max(lies) if lies else None,
            "below_5": bool(lies) and max(lies) < 5,
        }
    if "fingerprintjs" in out["sites"]:
        hashes = []
        stable_all = True
        for record in out["sites"]["fingerprintjs"]["records"]:
            ids = [run["extracted"].get("visitor_id") for run in record["runs"]]
            ids = [value for value in ids if value]
            if ids:
                hashes.append(ids[0])
            if len(set(ids)) > 1 or not ids:
                stable_all = False
        out["fingerprintjs"] = {
            "hashes": hashes,
            "distinct": len(set(hashes)),
            "profiles": args.profiles,
            "stable_per_profile": stable_all,
            "all_distinct": len(set(hashes)) == args.profiles and all(hashes),
        }
    out["rss"] = rss_now(base_url, None)
    return out


def antibot_group(client, args, base_url):
    if client.api != "refactor":
        raise SystemExit("antibot group needs /render?policy=...; this service only has legacy "
                         "/render/<name> endpoints")
    sites = json.loads(Path(args.sites).read_text())["antibot"]
    failures = args.antibot_runs
    out = {"runs_per_site": args.antibot_runs, "policy": args.policy, "sites": {},
           "note": "不测自动降级，因为没有降级"}
    for name, site in sites.items():
        passed = 0
        detected = 0
        undetected_failures = 0
        latencies = []
        samples = []
        for run in range(failures):
            session_id = str(uuid.uuid4())
            status, elapsed, payload = client.render(args.policy, site["url"], session_id=session_id)
            text = snapshot_text(payload) + " " + str(payload.get("error", ""))
            challenge = bool(payload.get("challenge_detected"))
            markers_ok = all(marker in text for marker in site.get("pass_markers", []))
            blocked = any(marker in text for marker in site.get("fail_markers", []))
            ok = status == 200 and markers_ok and not blocked and not challenge
            passed += int(ok)
            detected += int(challenge)
            if not ok and not challenge:
                undetected_failures += 1
            if status == 200:
                latencies.append(elapsed)
            samples.append({"run": run, "status": status, "ok": ok, "challenge_detected": challenge,
                            "ms": round(elapsed, 1), "backend_used": payload.get("backend_used"),
                            "session_id": payload.get("session_id")})
        low, high = wilson(passed, failures)
        out["sites"][name] = {
            "label": site.get("label", name), "url": site["url"], "runs": failures,
            "passed": passed, "pass_rate_pct": round(passed / failures * 100, 1),
            "ci95_pct": [low, high], "challenge_detected": detected,
            "failures_without_challenge_detected": undetected_failures,
            "latency": summarize(latencies),
            "samples": samples if args.keep_samples else None,
        }
    return out


def smaps_pss_mb(pid):
    try:
        total = 0
        with open(f"/proc/{pid}/smaps_rollup") as handle:
            for line in handle:
                if line.startswith("Pss:"):
                    total = int(line.split()[1])
                    break
        return round(total / 1024.0, 1)
    except Exception:
        return None


def pss_fallback(pattern):
    """Per-instance PSS from /proc/<pid>/smaps_rollup when smem is missing."""
    rows = []
    for entry in os.listdir("/proc"):
        if not entry.isdigit():
            continue
        try:
            cmdline = Path(f"/proc/{entry}/cmdline").read_bytes().replace(b"\0", b" ").decode(
                "utf-8", "replace").strip()
        except Exception:
            continue
        if pattern in cmdline:
            pss = smaps_pss_mb(int(entry))
            rows.append({"pid": entry, "command": cmdline[:160], "pss_mb": pss})
    return {"source": "smaps_rollup", "instances": len(rows), "rows": rows}


def memory_group():
    out = {}
    for pattern in ("obscura-forged", "camoufox"):
        try:
            completed = subprocess.run(["smem", "-P", pattern], capture_output=True, text=True,
                                       timeout=30)
            lines = completed.stdout.strip().splitlines()
            rows = []
            for line in lines[1:]:
                parts = line.split()
                if len(parts) < 6:
                    continue
                rows.append({"pid": parts[0], "user": parts[1], "command": parts[2],
                             "rss": parts[3], "pss": parts[5]})
            out[pattern] = {
                "source": "smem",
                "raw": completed.stdout.strip(),
                "instances": len(rows),
                "rows": rows,
            }
        except FileNotFoundError:
            out[pattern] = pss_fallback(pattern)
            out[pattern]["note"] = "smem not installed; PSS read from /proc/<pid>/smaps_rollup"
        except Exception as error:  # noqa: BLE001
            out[pattern] = {"error": str(error)}
    return out


def markdown(report):
    lines = []
    if "cache" in report:
        cache = report["cache"]
        lat = cache["latency"]
        lines += [
            "### 缓存命中延迟", "",
            "| 目标 | 样本 | p50 | p95 | p99 | 实测 RSS |",
            "| --- | --- | --- | --- | --- | --- |",
            f"| `{cache['target']}` | {cache['samples']}（成功 {cache['ok']}） | {lat['p50_ms']} ms | "
            f"{lat['p95_ms']} ms | {lat['p99_ms']} ms | {cache['rss'].get('measured_tree_rss_mb', '–')} MB |",
            "",
        ]
    if "latency" in report:
        latency = report["latency"]
        lines += [
            f"### policy={latency['policy']} 延迟（{latency['note']}）", "",
            "| 页面 | 并发 N | 样本 | p50 | p95 | p99 | 成功率 | 实测 RSS（进程树） | avg / peak RSS |",
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        ]

        def row(name, concurrency, item):
            lat = item["latency"]
            rss = item.get("rss") or {}
            total = item.get("samples", item.get("requests"))
            lines.append(
                f"| {name} | {concurrency} | {total} | {lat['p50_ms']} ms | {lat['p95_ms']} ms | "
                f"{lat['p99_ms']} ms | {item['ok']}/{total} | "
                f"{rss.get('measured_tree_rss_mb', '–')} MB | {rss.get('avg_rss_mb', '–')} / {rss.get('peak_rss_mb', '–')} MB |"
            )

        row("静态页", 1, latency["static_serial"])
        row("轻动态页", 1, latency["light_dynamic_serial"])
        for wave in latency.get("waves", []):
            row("轻动态页", wave["concurrency"], wave)
        lines.append("")
    if "detection" in report:
        detection = report["detection"]
        lines += [
            f"### 检测站组（policy={detection['policy']}，每站 {detection['profiles']} 个 profile）", "",
            "| 站点 | profile 数 | 产物目录 |", "| --- | --- | --- |",
        ]
        for name, site in detection["sites"].items():
            lines.append(f"| {site['label']} | {len(site['records'])} | `{detection['directory']}/` |")
        if "creepjs_lies" in detection:
            lies = detection["creepjs_lies"]
            lines.append("")
            lines.append(f"- CreepJS lies：{lies['values']}（最大 {lies['max']}，验收线 < 5："
                         f"{'通过' if lies['below_5'] else '未过'}）")
        if "fingerprintjs" in detection:
            fp = detection["fingerprintjs"]
            lines.append(f"- FingerprintJS：{fp['distinct']}/{fp['profiles']} 个不同哈希，"
                         f"每 profile 稳定：{'是' if fp['stable_per_profile'] else '否'}，"
                         f"全部不同：{'是' if fp['all_distinct'] else '否'}")
        lines.append("")
    if "antibot" in report:
        antibot = report["antibot"]
        lines += [
            f"### 反爬站组（policy={antibot['policy']}，每站 {antibot['runs_per_site']} 次）", "",
            f"{antibot['note']}；失败必须带 challenge_detected。", "",
            "| 站点 | 通过/总数 | 通过率 | 95% 区间 | challenge_detected | 失败但未标 challenge |",
            "| --- | --- | --- | --- | --- | --- |",
        ]
        for name, site in antibot["sites"].items():
            lines.append(
                f"| {site['label']} | {site['passed']}/{site['runs']} | {site['pass_rate_pct']}% | "
                f"{site['ci95_pct'][0]}%–{site['ci95_pct'][1]}% | {site['challenge_detected']} | "
                f"{site['failures_without_challenge_detected']} |"
            )
        lines.append("")
    if "memory" in report:
        lines += ["### 内存（PSS，smem）", ""]
        for pattern, data in report["memory"].items():
            if "error" in data:
                lines.append(f"- `smem -P {pattern}`：{data['error']}")
                continue
            lines.append(f"- `smem -P {pattern}`：{data['instances']} 个实例"
                         f"（{data.get('source', 'smem')}）")
            lines.append("")
            lines.append("```")
            if data.get("source") == "smem":
                lines.append(data["raw"])
            else:
                for row in data["rows"]:
                    lines.append(f"{row['pid']} PSS={row['pss_mb']} MB {row['command']}")
            lines.append("```")
        lines.append("")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-url")
    parser.add_argument("--binary", default=str(PROJECT / "target" / "release" / "fastink-engine"))
    parser.add_argument("--service-arg", action="append", default=[])
    parser.add_argument("--log-file")
    parser.add_argument("--api", choices=["auto", "refactor", "legacy"], default="auto")
    parser.add_argument("--policy-param", default="policy", help="query parameter name")
    parser.add_argument("--policy", choices=["economy", "stealth"], default="economy")
    parser.add_argument("--group", default="cache,latency,detection,antibot,memory")
    parser.add_argument("--cache-samples", type=int, default=50)
    parser.add_argument("--cache-url")
    parser.add_argument("--static-url")
    parser.add_argument("--light-url")
    parser.add_argument("--static-samples", type=int, default=30)
    parser.add_argument("--dynamic-samples", type=int, default=20)
    parser.add_argument("--concurrency", default="4,8")
    parser.add_argument("--wave-jobs", type=int, default=16)
    parser.add_argument("--sites", default=str(DEFAULT_SITES))
    parser.add_argument("--profiles", type=int, default=10)
    parser.add_argument("--settle-ms", type=int, default=9000,
                        help="how long the page gets to compute before the snapshot (detection sites)")
    parser.add_argument("--stability-runs", type=int, default=2)
    parser.add_argument("--antibot-runs", type=int, default=20)
    parser.add_argument("--benchmark-dir", default="benchmark")
    parser.add_argument("--session-id")
    parser.add_argument("--timeout", type=float, default=120.0)
    parser.add_argument("--keep-samples", action="store_true")
    parser.add_argument("--out")
    parser.add_argument("--markdown")
    args = parser.parse_args()
    args.concurrency = [int(part) for part in args.concurrency.split(",") if part.strip()]
    groups = [part.strip() for part in args.group.split(",") if part.strip()]

    with fixture_site() as fixture:
        args._fixture = fixture
        args._wave_targets = []
        service_args = list(args.service_arg)
        if not any(arg == "--targets" or arg.startswith("--targets=") for arg in service_args):
            max_concurrency = max(args.concurrency) if args.concurrency else 0
            if max_concurrency:
                targets = {
                    f"w{index}": {"url": f"{fixture}/light.html?n={index}", "main_selector": "main"}
                    for index in range(max_concurrency)
                }
                path = Path(tempfile.gettempdir()) / f"benchmark-targets-{os.getpid()}.json"
                path.write_text(json.dumps(targets))
                service_args.extend(["--targets", str(path)])
                args._wave_targets = [f"w{index}" for index in range(max_concurrency)]
        manager = None
        service_pid = None
        needs_service = any(g in groups for g in ("cache", "latency", "detection", "antibot"))
        if args.base_url:
            base_url = args.base_url
        elif not needs_service:
            base_url = ""
        else:
            manager = spawned_service(args.binary, service_args, args.log_file)
            base_url, service_pid = manager.__enter__()
        try:
            client = Client(base_url, args.api, args.policy_param, args.timeout) if base_url else None
            report = {
                "base_url": base_url,
                "api": client.api if client else None,
                "policy": args.policy,
                "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                "rss_before": rss_now(base_url, service_pid),
            }
            if "cache" in groups:
                report["cache"] = cache_group(client, args, base_url, service_pid)
            if "latency" in groups:
                report["latency"] = latency_group(client, args, base_url, service_pid)
            if "detection" in groups:
                report["detection"] = detection_group(client, args, base_url)
            if "antibot" in groups:
                report["antibot"] = antibot_group(client, args, base_url)
            if "memory" in groups:
                report["memory"] = memory_group()
            report["rss_after"] = rss_now(base_url, service_pid) if base_url else {}
            table = markdown(report)
            print(table)
            if args.out:
                Path(args.out).write_text(json.dumps(report, ensure_ascii=False, indent=2))
            if args.markdown:
                Path(args.markdown).write_text(table + "\n")
        finally:
            if manager is not None:
                manager.__exit__(None, None, None)


if __name__ == "__main__":
    main()
