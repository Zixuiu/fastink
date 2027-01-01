#!/usr/bin/env python3
"""Byte-level regression check of Obscura's TLS ClientHello against real Chrome.

The fixtures under ``fixtures/tls/chrome-<major>.bin`` are raw TLS records
captured from a real Chrome for Testing build (see
``tools/tls_fixtures/capture_chrome_clienthello.py``). This tool captures the
ClientHello that ``obscura-net`` (the stealth transport behind the engine) puts
on the wire, and diffs it against the fixture **byte by byte**, not just as a
JA3/JA4 string.

Only the bytes Chrome itself re-randomises on every connection are masked
before the comparison, everything else has to match exactly:

* ``ClientHello.random`` (32 bytes) and the session id value;
* GREASE values (cipher, extension, supported group, supported version);
* the key_share public keys (ephemeral ECDHE/ML-KEM share);
* the payload of the ECH GREASE extension (0xfe0d), whose length and content
  are random per connection on real Chrome;
* the order of TLS extensions. Chrome shuffles them on every handshake (and so
  does Obscura); the extension *set* and each extension's payload are still
  compared byte-exactly, and the extension order is compared as a set (the
  fixture keeps the order it happened to be captured in, the report shows
  whether the client kept it, which is only informational).

Every other field is compared verbatim: cipher list order (minus GREASE),
compression methods, supported groups order, signature algorithms, ALPN,
supported versions, key_share group order, every extension payload
(accepted protocols ALPS 0x44cd, compress_certificate 0x001b, status_request
0x0005, ...), and the extension count.

Usage::

    # Capture obscura-net's own handshake by running the dump example against
    # a throwaway listener (builds nothing if --obscura-dump is a prebuilt bin):
    python3 tools/tls_fixture_diff.py \
        --fixture fixtures/tls/chrome-145.bin \
        --obscura-dump /path/to/clienthello_dump --major 145

    # Or diff an already captured ClientHello record:
    python3 tools/tls_fixture_diff.py \
        --fixture fixtures/tls/chrome-145.bin --obscura-hello /tmp/obscura.bin

    # Every fixture at once, with a table:
    python3 tools/tls_fixture_diff.py --all-fixtures --obscura-dump ... --matrix
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
FIXTURE_DIR = REPO / "fixtures" / "tls"
sys.path.insert(0, str(HERE / "fingerprint-baseline"))

GREASE_MASK_LOW = 0x0A0A
ECH_GREASE_EXT = 0xFE0D
GREASE_ECH_MARKER = b"ECH-GREASE"


def is_grease(value: int) -> bool:
    return (value & 0x0F0F) == GREASE_MASK_LOW


def mask_grease(value: int) -> int:
    return GREASE_MASK_LOW if is_grease(value) else value


class ClientHello:
    """A parsed TLS ClientHello record with the raw bytes kept around."""

    def __init__(self, record: bytes) -> None:
        self.record = record
        if len(record) < 9 or record[0] != 0x16:
            raise ValueError("not a TLS handshake record")
        (rec_len,) = struct.unpack(">H", record[3:5])
        hs = record[5:5 + rec_len]
        if len(hs) < 4 or hs[0] != 0x01:
            raise ValueError("not a ClientHello")
        (body_len,) = struct.unpack(">I", b"\x00" + hs[1:4])
        body = hs[4:4 + body_len]
        pos = 0
        self.legacy_version = struct.unpack(">H", body[pos:pos + 2])[0]
        pos += 2
        self.random = body[pos:pos + 32]
        pos += 32
        sid_len = body[pos]
        self.session_id = body[pos + 1:pos + 1 + sid_len]
        pos += 1 + sid_len
        (cs_len,) = struct.unpack(">H", body[pos:pos + 2])
        pos += 2
        self.ciphers = list(struct.unpack(">%dH" % (cs_len // 2), body[pos:pos + cs_len]))
        pos += cs_len
        comp_len = body[pos]
        self.compression = list(body[pos + 1:pos + 1 + comp_len])
        pos += 1 + comp_len
        self.extensions: list[tuple[int, bytes]] = []
        if pos + 2 <= len(body):
            (ext_len,) = struct.unpack(">H", body[pos:pos + 2])
            pos += 2
            end = pos + ext_len
            while pos + 4 <= end:
                etype, elen = struct.unpack(">HH", body[pos:pos + 4])
                self.extensions.append((etype, body[pos + 4:pos + 4 + elen]))
                pos += 4 + elen

    # --- derived views -------------------------------------------------
    @property
    def ext_map(self) -> dict[int, bytes]:
        return {t: b for t, b in self.extensions}

    def _ext(self, etype: int) -> bytes | None:
        for t, body in self.extensions:
            if t == etype:
                return body
        return None

    def _u16_vec(self, etype: int) -> list[int]:
        body = self._ext(etype)
        if body is None or len(body) < 2:
            return []
        n = struct.unpack(">H", body[:2])[0]
        return list(struct.unpack(">%dH" % (n // 2), body[2:2 + n]))

    @property
    def groups(self) -> list[int]:
        return self._u16_vec(0x000A)

    @property
    def sigalgs(self) -> list[int]:
        return self._u16_vec(0x000D)

    @property
    def supported_versions(self) -> list[int]:
        body = self._ext(0x002B)
        if body is None or len(body) < 1:
            return []
        n = body[0]
        return list(struct.unpack(">%dH" % (n // 2), body[1:1 + n]))

    @property
    def key_share_groups(self) -> list[int]:
        body = self._ext(0x0033)
        groups = []
        if body is None or len(body) < 2:
            return groups
        (total,) = struct.unpack(">H", body[:2])
        pos = 2
        end = 2 + total
        while pos + 4 <= end:
            group, klen = struct.unpack(">HH", body[pos:pos + 4])
            groups.append(group)
            pos += 4 + klen
        return groups

    @property
    def alpn(self) -> list[str]:
        body = self._ext(0x0010)
        out = []
        if body is None:
            return out
        i = 2
        while i < len(body):
            n = body[i]
            out.append(body[i + 1:i + 1 + n].decode("ascii", "replace"))
            i += 1 + n
        return out

    @property
    def sni(self) -> str | None:
        body = self._ext(0x0000)
        if body is None or len(body) < 5:
            return None
        n = struct.unpack(">H", body[3:5])[0]
        return body[5:5 + n].decode("ascii", "replace")

    def extension_order(self) -> list[int]:
        return [mask_grease(t) for t, _ in self.extensions]

    def ja4(self) -> str:
        import probe_tls_local as P

        return P.ja4({
            "ciphers": self.ciphers,
            "extensions": [t for t, _ in self.extensions],
            "groups": self.groups,
            "sigalgs": self.sigalgs,
            "point_formats": list(self._ext(0x000B)[1:]) if self._ext(0x000B) else [],
            "supported_versions": self.supported_versions,
            "alpn": self.alpn,
            "sni": self.sni,
            "legacy_version": self.legacy_version,
        })

    def ja3_hash(self) -> str:
        ciphers = [c for c in self.ciphers if not is_grease(c)]
        exts = [e for e in self.extension_order()]
        groups = [g for g in self.groups if not is_grease(g)]
        pf = list(self._ext(0x000B)[1:]) if self._ext(0x000B) else []
        text = ",".join([
            str(self.legacy_version),
            "-".join(str(c) for c in ciphers),
            "-".join(str(e) for e in exts),
            "-".join(str(g) for g in groups),
            "-".join(str(p) for p in pf),
        ])
        return hashlib.md5(text.encode()).hexdigest()

    # --- canonical wire image -----------------------------------------
    def canonical_extension_body(self, etype: int, body: bytes) -> bytes:
        if etype == 0xFE0D:
            return GREASE_ECH_MARKER
        if etype in (0x000A, 0x000D):
            if len(body) < 2:
                return body
            n = struct.unpack(">H", body[:2])[0]
            vals = [mask_grease(v) for v in struct.unpack(">%dH" % (n // 2), body[2:2 + n])]
            return struct.pack(">H", n) + b"".join(struct.pack(">H", v) for v in vals)
        if etype == 0x002B:
            if len(body) < 1:
                return body
            n = body[0]
            vals = [mask_grease(v) for v in struct.unpack(">%dH" % (n // 2), body[1:1 + n])]
            return bytes([n]) + b"".join(struct.pack(">H", v) for v in vals)
        if etype == 0x0033:
            out = bytearray(body[:2])
            total = struct.unpack(">H", body[:2])[0] if len(body) >= 2 else 0
            pos, end = 2, 2 + total
            while pos + 4 <= end:
                group, klen = struct.unpack(">HH", body[pos:pos + 4])
                out += struct.pack(">HH", mask_grease(group), klen)
                out += b"\x00" * klen
                pos += 4 + klen
            return bytes(out)
        return body

    def canonical_bytes(self) -> bytes:
        out = bytearray(b"CHv1")
        out += struct.pack(">H", self.legacy_version)
        out += b"\x00" * 32
        out += bytes([len(self.session_id)]) + b"\x00" * len(self.session_id)
        out += struct.pack(">H", len(self.ciphers))
        for c in self.ciphers:
            out += struct.pack(">H", mask_grease(c))
        out += bytes([len(self.compression)]) + bytes(self.compression)
        exts = sorted(self.extensions, key=lambda e: mask_grease(e[0]))
        out += struct.pack(">H", len(exts))
        for etype, body in exts:
            ct = mask_grease(etype)
            cb = self.canonical_extension_body(ct, body)
            out += struct.pack(">HH", ct, len(cb)) + cb
        return bytes(out)


def _alpn_capture_server():
    """A TCP listener that records every ClientHello record it receives."""
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind(("127.0.0.1", 0))
    sock.listen(16)
    sock.settimeout(0.2)
    return sock


class CaptureListener:
    def __init__(self) -> None:
        self.sock = _alpn_capture_server()
        self.port = self.sock.getsockname()[1]
        self.record: bytes | None = None
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._serve, daemon=True)
        self._thread.start()

    def _read_record(self, conn: socket.socket) -> bytes:
        head = conn.recv(5)
        if len(head) < 5:
            return b""
        (length,) = struct.unpack(">H", head[3:5])
        body = b""
        while len(body) < length:
            chunk = conn.recv(length - len(body))
            if not chunk:
                break
            body += chunk
        return head + body

    def _serve(self) -> None:
        while not self._stop.is_set():
            try:
                conn, _ = self.sock.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            try:
                conn.settimeout(2)
                rec = self._read_record(conn)
                if rec and self.record is None:
                    self.record = rec
            except OSError:
                pass
            finally:
                conn.close()

    def close(self) -> None:
        self._stop.set()
        try:
            self.sock.close()
        except OSError:
            pass


def capture_from_dump_binary(binary: str, ua: str | None, timeout: float = 25.0) -> bytes:
    """Run obscura-net's ClientHello dump example against a local listener."""
    listener = CaptureListener()
    cmd = [binary, "--url", f"https://localhost:{listener.port}/"]
    if ua:
        cmd += ["--ua", ua]
    env = dict(os.environ)
    env.setdefault("OBSCURA_ALLOW_PRIVATE_NETWORK", "1")
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
    try:
        deadline = time.time() + timeout
        while time.time() < deadline and listener.record is None and proc.poll() is None:
            time.sleep(0.05)
        if listener.record is None:
            time.sleep(0.3)
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(3)
            except subprocess.TimeoutExpired:
                proc.kill()
        listener.close()
    if listener.record is None:
        raise RuntimeError("obscura-net dump did not emit a ClientHello")
    return listener.record


def canonical_diff(a: bytes, b: bytes) -> dict:
    """First differing offset plus a short window for the canonical images."""
    n = min(len(a), len(b))
    first = None
    for i in range(n):
        if a[i] != b[i]:
            first = i
            break
    if first is None and len(a) != len(b):
        first = n
    return {
        "equal": first is None,
        "first_diff_offset": first,
        "fixture_len": len(a),
        "candidate_len": len(b),
        "fixture_window": a[max(0, (first or 0) - 8):(first or 0) + 24].hex() if first is not None else "",
        "candidate_window": b[max(0, (first or 0) - 8):(first or 0) + 24].hex() if first is not None else "",
    }


def _field_diffs(fix: ClientHello, cand: ClientHello) -> list[str]:
    diffs: list[str] = []

    def note(name: str, fv, cv) -> None:
        if fv != cv:
            diffs.append(f"{name}: fixture={fv} candidate={cv}")

    note("legacy_version", fix.legacy_version, cand.legacy_version)
    note("ciphers", [c for c in fix.ciphers if not is_grease(c)],
         [c for c in cand.ciphers if not is_grease(c)])
    note("compression", fix.compression, cand.compression)
    note("supported_groups", [mask_grease(g) for g in fix.groups],
         [mask_grease(g) for g in cand.groups])
    note("sigalgs", [mask_grease(s) for s in fix.sigalgs],
         [mask_grease(s) for s in cand.sigalgs])
    note("supported_versions", [mask_grease(v) for v in fix.supported_versions],
         [mask_grease(v) for v in cand.supported_versions])
    note("key_share_groups", [mask_grease(g) for g in fix.key_share_groups],
         [mask_grease(g) for g in cand.key_share_groups])
    note("alpn", fix.alpn, cand.alpn)
    note("sni", fix.sni, cand.sni)
    fexts = {mask_grease(t): b for t, b in fix.extensions}
    cexts = {mask_grease(t): b for t, b in cand.extensions}
    if set(fexts) != set(cexts):
        diffs.append(f"extension_set: only_fixture={sorted(hex(t) for t in set(fexts) - set(cexts))} "
                     f"only_candidate={sorted(hex(t) for t in set(cexts) - set(fexts))}")
    for etype in sorted(set(fexts) & set(cexts)):
        fb = fix.canonical_extension_body(etype, fexts[etype])
        cb = cand.canonical_extension_body(etype, cexts[etype])
        if fb != cb:
            if etype == 0xFE0D:
                diffs.append("ech_grease: payload differs after masking")
            else:
                diffs.append(f"ext {etype:#06x}: fixture={fb.hex()} candidate={cb.hex()}")
    return diffs


def compare(fixture_record: bytes, candidate_record: bytes) -> dict:
    fix = ClientHello(fixture_record)
    cand = ClientHello(candidate_record)
    f_can, c_can = fix.canonical_bytes(), cand.canonical_bytes()
    byte_diff = canonical_diff(f_can, c_can)
    result = {
        "ja4_fixture": fix.ja4(),
        "ja4_candidate": cand.ja4(),
        "ja4_equal": fix.ja4() == cand.ja4(),
        "ja3_fixture": fix.ja3_hash(),
        "ja3_candidate": cand.ja3_hash(),
        "canonical_sha_fixture": hashlib.sha256(f_can).hexdigest(),
        "canonical_sha_candidate": hashlib.sha256(c_can).hexdigest(),
        "canonical_equal": byte_diff["equal"],
        "first_diff_offset": byte_diff["first_diff_offset"],
        "first_diff_window": {
            "fixture": byte_diff["fixture_window"],
            "candidate": byte_diff["candidate_window"],
        },
        "extension_order_equal": fix.extension_order() == cand.extension_order(),
        "extension_set_equal": set(fix.extension_order()) == set(cand.extension_order()),
        "extension_count": len(cand.extensions),
        "field_diffs": _field_diffs(fix, cand),
        "fixture_bytes": len(fixture_record),
        "candidate_bytes": len(candidate_record),
    }
    result["pass"] = bool(result["ja4_equal"] and result["canonical_equal"] and not result["field_diffs"])
    return result


def print_report(result: dict, fixture: str, candidate: str) -> None:
    status = "PASS" if result["pass"] else "FAIL"
    print(f"[{status}] {candidate} vs {fixture}")
    print(f"  JA4  fixture  {result['ja4_fixture']}")
    print(f"  JA4  candidate {result['ja4_candidate']}  ({'identical' if result['ja4_equal'] else 'DIFFERS'})")
    print(f"  canonical wire image: fixture {result['canonical_sha_fixture'][:16]} "
          f"candidate {result['canonical_sha_candidate'][:16]} "
          f"({result['fixture_bytes']}B raw / {result['candidate_bytes']}B raw)")
    if result["canonical_equal"]:
        print("  byte diff: no differences after masking random-per-connection bytes "
              "(random, session id, GREASE, key_share keys, ECH GREASE payload, extension order)")
    else:
        print(f"  byte diff: first difference at canonical offset {result['first_diff_offset']}")
        print(f"    fixture  {result['first_diff_window']['fixture']}")
        print(f"    candidate {result['first_diff_window']['candidate']}")
    if not result["field_diffs"]:
        print(f"  extensions: {result['extension_count']} entries, same set and payloads")
    for d in result["field_diffs"]:
        print(f"  diff: {d}")
    if not result["extension_order_equal"]:
        print("  note: extension order differs (Chrome shuffles extensions per handshake; "
              "the set/payloads above are the byte-level contract)")


def _load_record(path: str | Path) -> bytes:
    return Path(path).read_bytes()


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--fixture", help="fixture .bin captured from real Chrome")
    ap.add_argument("--all-fixtures", action="store_true", help="compare against every fixtures/tls/chrome-*.bin")
    ap.add_argument("--obscura-hello", help="already captured ClientHello record of obscura-net")
    ap.add_argument("--obscura-dump", help="obscura-net ClientHello dump binary (clienthello_dump)")
    ap.add_argument("--ua", help="User-Agent to hand the obscura-net dump binary")
    ap.add_argument("--dump-out", help="write the captured obscura-net ClientHello record here")
    ap.add_argument("--json", action="store_true", help="print the raw result as JSON")
    ap.add_argument("--out", help="write the result JSON here")
    args = ap.parse_args(argv)

    if not args.obscura_hello and not args.obscura_dump:
        ap.error("one of --obscura-hello / --obscura-dump is required")

    if args.obscura_hello:
        candidate = _load_record(args.obscura_hello)
    else:
        candidate = capture_from_dump_binary(args.obscura_dump, args.ua)
    if args.dump_out:
        Path(args.dump_out).write_bytes(candidate)

    fixtures = []
    if args.all_fixtures:
        fixtures = sorted(FIXTURE_DIR.glob("chrome-*.bin"))
        if not fixtures:
            ap.error(f"no fixtures under {FIXTURE_DIR}")
    elif args.fixture:
        fixtures = [Path(args.fixture)]
    else:
        ap.error("one of --fixture / --all-fixtures is required")

    results = []
    for fixture in fixtures:
        rec = _load_record(fixture)
        if args.all_fixtures:
            # Major-version pinned fixture and UA default to the fixture's version.
            local_candidate = candidate
            if args.obscura_dump and args.ua is None:
                major = fixture.stem.split("-")[1]
                local_candidate = capture_from_dump_binary(
                    args.obscura_dump, _default_ua_for(int(major)))
            res = compare(rec, local_candidate)
        else:
            res = compare(rec, candidate)
        res["fixture"] = str(fixture)
        results.append(res)
        if not args.json:
            print_report(res, str(fixture), "obscura-net ClientHello")

    if args.json:
        print(json.dumps(results if len(results) != 1 else results[0], indent=1))
    if args.out:
        Path(args.out).write_text(json.dumps(results, indent=1))
    return 0 if all(r["pass"] for r in results) else 1


def _default_ua_for(major: int) -> str:
    return (
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
        f"(KHTML, like Gecko) Chrome/{major}.0.0.0 Safari/537.36"
    )


if __name__ == "__main__":
    sys.path.insert(0, str(HERE / "fingerprint-baseline"))
    raise SystemExit(main())
