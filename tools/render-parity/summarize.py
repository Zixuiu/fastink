#!/usr/bin/env python3
"""Aggregate one or more run_parity results.json files into a markdown summary.

Two levels of verdict are reported per page:

* pixel match - at most 1% of pixels differ by more than 16/255 per channel.
* layout match - DOM text similarity >= 0.98, content bounding box within 2 px
  and bidirectional structural-edge distance <= 1.5 px, which tolerates glyph
  antialiasing while still catching moved or missing boxes.
"""

import argparse
import json
from pathlib import Path

LAYOUT_EDGE_PX = 1.5
LAYOUT_BBOX_PX = 2
PIXEL_THRESHOLD = 0.01


def layout_match(entry):
    if not entry.get("captured") or entry.get("size_mismatch"):
        return False
    metrics = entry.get("metrics", {})
    if entry.get("text_similarity") is None or entry["text_similarity"] < 0.98:
        return False
    bbox = metrics.get("content_bbox_max_delta")
    edge = metrics.get("edge_bidirectional_mean_distance_px")
    edge_bbox = metrics.get("edge_bbox_max_delta")
    if bbox is None or edge is None:
        return False
    return (
        bbox <= LAYOUT_BBOX_PX
        and edge <= LAYOUT_EDGE_PX
        and (edge_bbox is None or edge_bbox <= LAYOUT_BBOX_PX)
    )


def pixel_match(entry):
    return bool(entry.get("captured")) and not entry.get("size_mismatch") and (
        entry.get("visible_diff_ratio", 1.0) <= PIXEL_THRESHOLD
    )


def text_match(entry):
    return bool(entry.get("captured")) and (entry.get("text_similarity") or 0) >= 0.98


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("results", type=Path, nargs="+")
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()

    rows = []
    versions = set()
    for path in args.results:
        payload = json.loads(path.read_text())
        versions.add((payload.get("obscura_version"), payload.get("chromium_version")))
        for slug, entry in payload["results"].items():
            metrics = entry.get("metrics", {})
            rows.append(
                {
                    "slug": slug,
                    "kind": entry["kind"],
                    "url": entry["url"],
                    "captured": entry.get("captured", False),
                    "diff": entry.get("visible_diff_ratio"),
                    "blur": entry.get("blurred_diff_ratio"),
                    "mae": metrics.get("rgb_mae"),
                    "text": entry.get("text_similarity"),
                    "bbox": metrics.get("content_bbox_max_delta"),
                    "edge": metrics.get("edge_bidirectional_mean_distance_px"),
                    "pixel": pixel_match(entry),
                    "text_ok": text_match(entry),
                    "layout": layout_match(entry),
                }
            )

    lines = [
        "| 站点 | 类型 | 像素差>16 | 虚化后差>16 | RGB MAE | 文本相似度 | 内容框差 | 边缘距离 | 像素一致 | 结构一致 |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for row in rows:
        if row["captured"]:
            lines.append(
                f"| {row['slug']} | {row['kind']} | {row['diff']:.4f} | "
                f"{(row['blur'] if row['blur'] is not None else float('nan')):.4f} | {row['mae']:.4f} | "
                f"{row['text']} | {row['bbox']} | {row['edge']} | "
                f"{'✓' if row['pixel'] else '✗'} | {'✓' if row['layout'] else '✗'} |"
            )
        else:
            lines.append(f"| {row['slug']} | {row['kind']} | - | - | - | - | - | - | ✗ | ✗ |")

    totals = {}
    for kind in ("local", "public"):
        subset = [r for r in rows if r["kind"] == kind]
        totals[kind] = {
            "pages": len(subset),
            "captured": sum(r["captured"] for r in subset),
            "pixel_match": sum(r["pixel"] for r in subset),
            "text_match": sum(r["text_ok"] for r in subset),
            "layout_match": sum(r["layout"] for r in subset),
        }
    report = {"totals": totals, "versions": sorted(map(str, versions)), "rows": rows}
    text = json.dumps(report, ensure_ascii=False, indent=2) + "\n"
    if args.out:
        args.out.write_text(text)
    print("\n".join(lines))
    print()
    print(json.dumps(totals, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
