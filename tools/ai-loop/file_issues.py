#!/usr/bin/env python3
"""File GitHub issues for the red items the detect loop aggregated.

One issue per red-item fingerprint. The title always starts with
`[ai-detect] <fingerprint>` so the next run can find it with a plain title
search: an open issue with the same fingerprint is left alone, a closed one is
referenced in the new body (a red item that came back after being closed is a
regression and deserves a fresh issue).

Needs `gh` authenticated through GH_TOKEN (the workflow's GITHUB_TOKEN works).

Usage:
    python3 tools/ai-loop/file_issues.py \
        --red bench/detection/results/2027-01-02/red-items.json \
        --label auto-detect-regression [--repo owner/name] [--dry-run]
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

BODY_TEMPLATE = """自动检测发现红项（阶段 8 AI 闭环，`.github/workflows/ai-detect-loop.yml`）。

- 指纹：`{fingerprint}`
- 工具：`{tool}`
- 严重度：{severity}
- 影响策略：{policies}
- 首次发现：{date}（commit `{commit}`）
- 现象：{what}

## 复跑

{repro}

## 验收

- 红项对应的检测跑绿（`tools/ai-loop/aggregate.py` 的 `red-items.json` 里不再出现该指纹）。
- 关掉本 issue 后如果下一轮又红，会自动新开一条并引用本条。

由 ai-detect-loop 自动创建；同一指纹只保留一个 open issue。
{previous}
"""


def run(cmd: list[str], check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, capture_output=True, text=True, check=check, env=os.environ.copy())


def gh_json(args: list[str]) -> list[dict]:
    result = run(["gh", *args])
    try:
        return json.loads(result.stdout or "[]")
    except ValueError:
        return []


def ensure_label(repo_args: list[str], label: str) -> None:
    listing = run(["gh", "label", "list", *repo_args, "--search", label, "--json", "name"], check=False)
    try:
        names = {item["name"] for item in json.loads(listing.stdout or "[]")}
    except ValueError:
        names = set()
    if label in names:
        return
    run(
        ["gh", "label", "create", label, *repo_args, "--color", "d93f0b",
         "--description", "ai-detect-loop 自动检测到的回归红项"],
        check=False,
    )


def repro_block(item: dict) -> str:
    lines = []
    seen = set()
    for detail in item.get("details", []):
        repro = detail.get("repro")
        if repro and repro not in seen:
            seen.add(repro)
            lines.append(repro)
    if not lines:
        tool = item.get("tool", "")
        if "v8" in tool:
            lines.append("python3 tools/v8_behavior_probe.py --base-url <FASTINK_BASE_URL> --policy economy")
        elif "layout_diff" in tool:
            lines.append("python3 tools/layout_diff.py --obscura-bin <fastink-engine> --out /tmp/layout")
        elif "chrome_fixture" in tool:
            lines.append(
                "python3 tools/ai-loop/chrome_fixture.py --out /tmp/chrome.json "
                "--compare bench/detection/fixtures/chrome-stable.json"
            )
        else:
            lines.append(
                "python3 rust/benchmark.py --base-url <FASTINK_BASE_URL> --policy economy "
                "--group detection,antibot --out /tmp/benchmark.json"
            )
    return "```sh\n" + "\n".join(f"# {item['fingerprint']}\n" + line for line in lines) + "\n```"


def build_body(item: dict, date: str, commit: str, previous: list[dict]) -> str:
    previous_lines = ""
    if previous:
        refs = ", ".join(f"#{issue['number']}" for issue in previous)
        previous_lines = f"\n这条红项以前关过（{refs}），说明是回归。\n"
    return BODY_TEMPLATE.format(
        fingerprint=item["fingerprint"],
        tool=item.get("tool", ""),
        severity=item.get("severity", "fail"),
        policies=", ".join(item.get("policies") or []) or "—",
        date=date,
        commit=(commit or "unknown")[:12],
        what=item.get("what", ""),
        repro=repro_block(item),
        previous=previous_lines,
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--red", required=True, help="red-items.json from aggregate.py")
    parser.add_argument("--label", default="auto-detect-regression")
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""))
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)

    red_path = Path(args.red)
    doc = json.loads(red_path.read_text(encoding="utf-8"))
    items = doc.get("items", [])
    date = doc.get("date", "")
    commit = doc.get("commit") or ""
    repo_args = ["--repo", args.repo] if args.repo else []

    result = {"date": date, "created": [], "skipped": [], "previous": []}
    if not items:
        print("no red items; nothing to file")
        (red_path.parent / "issues-created.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        return 0

    open_issues = gh_json(["issue", "list", *repo_args, "--label", args.label, "--state", "open",
                           "--limit", "500", "--json", "number,title"])
    closed_issues = gh_json(["issue", "list", *repo_args, "--label", args.label, "--state", "closed",
                             "--limit", "500", "--json", "number,title"])
    if not args.dry_run:
        ensure_label(repo_args, args.label)

    for item in items:
        prefix = f"[ai-detect] {item['fingerprint']}"
        existing = next((issue for issue in open_issues if issue["title"].startswith(prefix)), None)
        if existing is not None:
            result["skipped"].append({"fingerprint": item["fingerprint"], "number": existing["number"]})
            print(f"skip {item['fingerprint']}: open #{existing['number']}")
            continue
        previous = [issue for issue in closed_issues if issue["title"].startswith(prefix)]
        body = build_body(item, date, commit, previous)
        if args.dry_run:
            print(f"would create {item['issue_title']}")
            result["created"].append({"fingerprint": item["fingerprint"], "title": item["issue_title"]})
            continue
        created = run(["gh", "issue", "create", *repo_args, "--title", item["issue_title"],
                       "--body", body, "--label", args.label])
        url = created.stdout.strip().splitlines()[-1] if created.stdout.strip() else ""
        number = int(url.rstrip("/").split("/")[-1]) if url.rstrip("/").split("/")[-1].isdigit() else None
        result["created"].append({"fingerprint": item["fingerprint"], "title": item["issue_title"],
                                  "number": number, "url": url})
        print(f"created #{number} {item['issue_title']} {url}")

    (red_path.parent / "issues-created.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n",
                                                         encoding="utf-8")
    print(f"issues: created {len(result['created'])}, skipped {len(result['skipped'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
