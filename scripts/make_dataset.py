"""Write the dataset list `data/datasets/strike_seed_v1.json` from the label files.

The test split holds 2 amateur and 2 TV rounds (AC-7); pass their video ids.

    uv run python scripts/make_dataset.py --test <id> <id> <id> <id>
"""

from __future__ import annotations

import argparse
import json

from boxinggpt_ml.env import ROOT


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--test", nargs=4, required=True, help="video ids of the held out rounds")
    args = ap.parse_args()
    kinds = {v["bout_video_id"]: v["kind"] for v in json.loads((ROOT / "data/videos/start_v1.json").read_text())}
    rounds = []
    for f in sorted((ROOT / "data/labels/strikes/seed_v1").glob("*/*.json")):
        lab = json.loads(f.read_text())
        vid = lab["bout_video_id"]
        rounds.append(
            {
                "labels": str(f.relative_to(ROOT)),
                "video_id": vid,
                "kind": kinds[vid],
                "round": lab["round"],
                "method": lab["method"],
                "strikes": len(lab["strikes"]),
                "split": "test" if vid in args.test else "train",
            }
        )
    test = [r for r in rounds if r["split"] == "test"]
    by_kind = {k: sum(1 for r in test if r["kind"] == k) for k in ("amateur_fixed", "tv")}
    if by_kind != {"amateur_fixed": 2, "tv": 2}:
        raise SystemExit(f"test split must hold 2 amateur and 2 TV rounds, got {by_kind}")
    out = ROOT / "data/datasets/strike_seed_v1.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"name": "strike_seed_v1", "rounds": rounds}, indent=1) + "\n")
    print(f"{out}: {len(rounds)} rounds, {sum(r['strikes'] for r in rounds)} strikes")


if __name__ == "__main__":
    main()
