"""Rounds of the analysis against the marked rounds (data/labels/rounds), AC-5.

A found round matches a marked one when they overlap by at least half of the
longer one. Per video: marked, found, matched, and the median boundary error of
the matches; at the end the share of videos with the right round count.

uv run python scripts/rounds_eval.py --runs-dir ~/BoxingGPT-data/runs
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np

from boxinggpt_ml.env import ROOT


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs-dir", type=Path, required=True)
    args = ap.parse_args()
    errs: list[float] = []
    right_count = videos = 0
    for f in sorted((ROOT / "data/labels/rounds").glob("*.json")):
        lab = json.loads(f.read_text())
        vid = lab["bout_video_id"]
        rj = args.runs_dir / vid / "rounds.json"
        run_j = args.runs_dir / vid / "run.json"
        if not rj.exists() or not run_j.exists():
            continue
        found = json.loads(rj.read_text())["rounds"]
        gongs = json.loads(run_j.read_text())["stages"].get("gongs", {}).get("count")
        marked = lab["rounds"]
        used: set[int] = set()
        matched = 0
        e_v: list[float] = []
        for m in marked:
            best, best_ov = -1, 0.0
            for k, r in enumerate(found):
                ov = min(m["end_s"], r["end_s"]) - max(m["start_s"], r["start_s"])
                share = ov / max(m["end_s"] - m["start_s"], r["end_s"] - r["start_s"])
                if k not in used and share >= 0.5 and share > best_ov:
                    best, best_ov = k, share
            if best >= 0:
                used.add(best)
                matched += 1
                r = found[best]
                e_v += [abs(r["start_s"] - m["start_s"]), abs(r["end_s"] - m["end_s"])]
        errs += e_v
        videos += 1
        right_count += int(len(found) == len(marked))
        med = float(np.median(e_v)) if e_v else float("nan")
        print(
            f"{vid[:8]} marked {len(marked)} found {len(found)} matched {matched} median_err {med:.1f}s gongs {gongs}"
        )
    if videos:
        print(
            json.dumps(
                {
                    "videos": videos,
                    "right_round_count": right_count / videos,
                    "median_boundary_error_s": float(np.median(errs)) if errs else None,
                }
            )
        )


if __name__ == "__main__":
    main()
