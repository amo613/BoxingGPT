"""Recall of the candidate search on fully labelled rounds (AC-6): which share of
the labelled strikes has a candidate of the same fighter within the strip
(0.4 s before to 0.3 s after the strike start), per threshold.

    uv run python scripts/candidate_recall.py data/labels/strikes/seed_v1/<id>/<round>.json [...]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from boxinggpt_ml.data.fighters import load_fighters, resample_30hz
from boxinggpt_ml.data.review import make_items
from boxinggpt_ml.env import load_env


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("labels", type=Path, nargs="+")
    ap.add_argument("--thresholds", type=float, nargs="*", default=[0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5])
    args = ap.parse_args()
    env = load_env()
    for path in args.labels:
        lab = json.loads(path.read_text())
        f = load_fighters(env.ml_data_root / "runs" / lab["bout_video_id"], lab.get("analysis_groups_key"))
        seq = resample_30hz(f, lab["t_start_s"], lab["t_end_s"])
        minutes = (lab["t_end_s"] - lab["t_start_s"]) / 60
        print(f"{path}: {len(lab['strikes'])} strikes, {minutes:.1f} min")
        for th in args.thresholds:
            items, _ = make_items(seq, th, 0.0, "candidates")
            cand = [(it.t_center, it.fighter) for it in items if it.kind == "candidate"]
            hit = 0
            for s in lab["strikes"]:
                g = 0 if s["group"] == "A" else 1
                if any(fg == g and -0.3 <= tc - s["t_s"] <= 0.4 for tc, fg in cand):
                    hit += 1
            recall = hit / max(len(lab["strikes"]), 1)
            rate = len(cand) / minutes
            print(f"  threshold {th:4.2f}: recall {recall:6.1%}, candidates {len(cand):4d} ({rate:5.1f}/min)")


if __name__ == "__main__":
    main()
