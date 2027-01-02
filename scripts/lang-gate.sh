#!/usr/bin/env bash
# Language gate: Rust must be >= 90% of the repo's GitHub language bar.
#
#   scripts/lang-gate.sh local    # compute the language shares from this checkout,
#                                 # honouring the linguist-* attributes in .gitattributes
#   scripts/lang-gate.sh api      # read https://api.github.com/repos/<repo>/languages
#                                 # (default branch; strictly fails when below 90%)
#   scripts/lang-gate.sh all      # local, then api (local only unless LANG_GATE_API=1)
#
# Environment:
#   LANG_GATE_MIN   minimum Rust share in percent (default 90)
#   LANG_GATE_STRICT  "0" -> the api check prints numbers but never fails
#                     (used on pull_request, where /languages still reflects main)
#   LANG_GATE_API_ATTEMPTS / LANG_GATE_API_INTERVAL
#                     on a strict api check, GitHub needs a moment after a push
#                     to recompute the language bar: retry (default 20 x 15 s)
#   GITHUB_TOKEN    optional; used for the api call when set
#   GITHUB_REPOSITORY  owner/repo for the api call (set by GitHub Actions)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

MIN="${LANG_GATE_MIN:-90}"
MODE="${1:-local}"

fail() {
  echo "FAIL  $*" >&2
  exit 1
}

guard_local() {
  command -v python3 >/dev/null || fail "lang-gate needs python3"
  LANG_GATE_MIN="$MIN" python3 - <<'PY'
import os, subprocess, sys
from collections import defaultdict

min_pct = float(os.environ["LANG_GATE_MIN"])

def git(*args, stdin=None):
    return subprocess.run(
        ["git", *args], input=stdin, stdout=subprocess.PIPE, check=True
    ).stdout

files = [p.decode() for p in git("ls-files", "-z").split(b"\0") if p]
attrs_out = git(
    "check-attr", "-z", "--stdin",
    "linguist-vendored", "linguist-generated", "linguist-documentation",
    "linguist-language", "linguist-detectable",
    stdin=b"\0".join(p.encode() for p in files) + b"\0",
).split(b"\0")
attrs = defaultdict(dict)
for i in range(0, len(attrs_out) - 2, 3):
    path, attr, value = (attrs_out[i].decode(), attrs_out[i + 1].decode(), attrs_out[i + 2].decode())
    if value != "unspecified":
        attrs[path][attr] = value

BY_EXT = {
    ".rs": "Rust", ".py": "Python", ".js": "JavaScript", ".mjs": "JavaScript",
    ".ts": "TypeScript", ".sh": "Shell", ".bash": "Shell", ".html": "HTML",
    ".css": "CSS", ".sql": "SQL", ".cmd": "Batchfile", ".bat": "Batchfile",
    ".c": "C", ".h": "C", ".cpp": "C++", ".go": "Go",
}
IGNORED_NAMES = {
    "Dockerfile": "Dockerfile", "Makefile": "Makefile",
}

def language(path):
    a = attrs.get(path, {})
    if a.get("linguist-language"):
        return a["linguist-language"]
    name = os.path.basename(path)
    if name in IGNORED_NAMES:
        return IGNORED_NAMES[name]
    return BY_EXT.get(os.path.splitext(name)[1].lower())

totals = defaultdict(int)
for path in files:
    a = attrs.get(path, {})
    # git check-attr reports a bare attribute as "set"; "unset" means false.
    if any(a.get(k) in ("set", "true") for k in
           ("linguist-vendored", "linguist-generated", "linguist-documentation")) \
            or a.get("linguist-detectable") in ("unset", "false"):
        continue
    # Linguist drops prose and data languages (Markdown / JSON / YAML / TOML /
    # txt) from the language bar; mirror that here.
    lang = language(path)
    if not lang or not os.path.isfile(path):
        continue
    totals[lang] += os.path.getsize(path)

total = sum(totals.values()) or 1
shares = sorted(((n, b, 100.0 * b / total) for n, b in totals.items()), key=lambda x: -x[1])
print(f"lang-gate (local): tracked bytes after .gitattributes, {len(files)} files, total {total} bytes")
for name, size, pct in shares:
    print(f"  {name:<12} {size:>9} bytes  {pct:6.2f}%")
rust = next((pct for name, size, pct in shares if name == "Rust"), 0.0)
if rust < min_pct:
    print(f"FAIL  lang-gate: Rust is {rust:.2f}% (< {min_pct:.0f}%)", file=sys.stderr)
    sys.exit(1)
print(f"OK    lang-gate: Rust is {rust:.2f}% (>= {min_pct:.0f}%)")
PY
}

api_share() {
  local repo="$1" body="$2"
  LANG_GATE_MIN="$MIN" LANG_GATE_STRICT="${LANG_GATE_STRICT:-1}" python3 - "$repo" "$body" <<'PY'
import json, os, sys
repo = sys.argv[1]
data = json.loads(sys.argv[2])
min_pct = float(os.environ["LANG_GATE_MIN"])
strict = os.environ.get("LANG_GATE_STRICT", "1") != "0"
total = sum(data.values()) or 1
shares = sorted(((k, v, 100.0 * v / total) for k, v in data.items()), key=lambda x: -x[1])
print(f"lang-gate (api /languages {repo}, default branch): total {total} bytes")
for name, size, pct in shares:
    print(f"  {name:<12} {size:>9} bytes  {pct:6.2f}%")
rust = next((pct for name, size, pct in shares if name == "Rust"), 0.0)
if rust >= min_pct:
    print(f"OK    lang-gate: GitHub reports Rust {rust:.2f}% (>= {min_pct:.0f}%)")
    sys.exit(0)
if strict:
    sys.exit(1)
print(f"NOTE  lang-gate: GitHub reports Rust {rust:.2f}% on main "
      f"(< {min_pct:.0f}%) -- informational on pull_request; strictly checked on push to main")
PY
}

guard_api() {
  local repo="${GITHUB_REPOSITORY:-}"
  if [ -z "$repo" ]; then
    repo="$(git config --get remote.origin.url | sed -E 's#.*github\.com[:/]##; s#\.git$##')"
  fi
  [ -n "$repo" ] || fail "lang-gate: cannot determine the GitHub repository"
  local strict="${LANG_GATE_STRICT:-1}"
  local attempts=1
  if [ "$strict" != "0" ]; then
    attempts="${LANG_GATE_API_ATTEMPTS:-20}"
  fi
  local i body
  for i in $(seq 1 "$attempts"); do
    if [ -n "${GITHUB_TOKEN:-}" ]; then
      body="$(curl -fsSL -H "Authorization: Bearer ${GITHUB_TOKEN}" https://api.github.com/repos/"$repo"/languages)"
    else
      body="$(curl -fsSL https://api.github.com/repos/"$repo"/languages)"
    fi
    if api_share "$repo" "$body"; then
      return 0
    fi
    if [ "$i" -lt "$attempts" ]; then
      echo "lang-gate: GitHub has not finished recomputing the language bar yet (attempt $i/$attempts); retrying in ${LANG_GATE_API_INTERVAL:-15}s"
      sleep "${LANG_GATE_API_INTERVAL:-15}"
    fi
  done
  fail "lang-gate: GitHub /languages reports Rust below ${MIN}% for $repo"
}

case "$MODE" in
  local) guard_local ;;
  api) guard_api ;;
  all)
    guard_local
    [ "${LANG_GATE_API:-0}" = "1" ] && guard_api
    ;;
  *) fail "usage: scripts/lang-gate.sh local|api|all" ;;
esac
