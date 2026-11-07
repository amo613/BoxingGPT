"""Write a dataset list `data/datasets/<name>.json` from label sets.

Every round of a test video is test (split by video, so no fighter or venue of
the test leaks into training); the test videos must include amateur and TV.

    uv run python scripts/make_dataset.py --name strike_v2 --sets seed_v1 v2 --test <id> ...
"""

from __future__ import annotations

import argparse
import json

from boxinggpt_ml.env import ROOT


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", required=True)
    ap.add_argument("--sets", nargs="+", required=True, help="folders under data/labels/strikes")
    ap.add_argument("--test", nargs="+", required=True, help="video ids whose rounds are test")
    ap.add_argument("--exclude", nargs="*", default=[], help="video ids left out completely")
    args = ap.parse_args()
    kinds = {
        v["bout_video_id"]: v["kind"]
        for f in sorted((ROOT / "data/videos").glob("*.json"))
        for v in json.loads(f.read_text())
    }
    rounds = []
    seen: set[tuple[str, int]] = set()  # the first set listed wins (clean before v2)
    for s in args.sets:
        for f in sorted((ROOT / "data/labels/strikes" / s).glob("*/*.json")):
            lab = json.loads(f.read_text())
            vid = lab["bout_video_id"]
            key = (vid, lab["round"])
            if vid in args.exclude or key in seen:
                continue
            seen.add(key)
            rounds.append(
                {
                    "labels": str(f.relative_to(ROOT)),
                    "video_id": vid,
                    "kind": kinds[vid],
                    "round": lab["round"],
                    "method": lab["method"],
                    "strikes": len(lab["strikes"]),
                    "feints": len(lab["feints"]) if "feints" in lab else None,
                    "split": "test" if vid in args.test else "train",
                }
            )
    test_kinds = {r["kind"] for r in rounds if r["split"] == "test"}
    if not args.exclude and test_kinds != {"amateur_fixed", "tv"}:
        raise SystemExit(f"the test videos must hold amateur and TV rounds, got {sorted(test_kinds)}")
    out = ROOT / "data/datasets" / f"{args.name}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"name": args.name, "rounds": rounds}, indent=1) + "\n")
    for split in ("train", "test"):
        part = [r for r in rounds if r["split"] == split]
        print(f"{split}: {len(part)} rounds, {sum(r['strikes'] for r in part)} strikes")
    print(out)


if __name__ == "__main__":
    main()
