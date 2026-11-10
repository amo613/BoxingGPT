"""Pseudo labels from a teacher (Spec 0004a training data beyond the Claude labels).

The teacher (an ensemble with a longer lookahead, trained by
`train-strike-spotter --config configs/teacher.yaml --save-teacher <file>`)
runs over the live time of whole analysed videos. Peaks above `--high` become
strikes; time where every hand of a fighter stays below `--low` and no peak
lies near is reviewed negative time; everything else is left out. Files are
`strike_labels_v1` with `"labeled_by": "teacher"`, `"weight"` and one file per
chunk of `--chunk-s` seconds.

    uv run python scripts/pseudo_labels.py --teacher <file.pt> --videos <id> ... [--high 0.7 --low 0.15]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
import torch

from boxinggpt_ml.data.fighters import groups_key, load_fighters, resample_30hz
from boxinggpt_ml.data.strike_dataset import PAD_S, Round
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.eval.strikes import extract
from boxinggpt_ml.models.strike_spotter import Ensemble
from boxinggpt_ml.train.strike_spotter import predict_all


def labelled_spans(vid: str) -> list[tuple[float, float]]:
    """Time already labelled by Claude (never pseudo labelled)."""
    out = []
    for f in (ROOT / "data/labels/strikes").glob(f"*/{vid}/*.json"):
        lab = json.loads(f.read_text())
        if lab.get("labeled_by") != "teacher":
            out.append((float(lab["t_start_s"]) - 5, float(lab["t_end_s"]) + 5))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--teacher", type=Path, required=True)
    ap.add_argument("--videos", nargs="+", required=True)
    ap.add_argument("--high", type=float, default=0.7)
    ap.add_argument("--low", type=float, default=0.15)
    ap.add_argument("--margin-s", type=float, default=0.4, help="no negatives this close to an uncertain peak")
    ap.add_argument("--chunk-s", type=float, default=60.0)
    ap.add_argument("--weight", type=float, default=0.5)
    ap.add_argument("--set", default="pseudo_v1")
    args = ap.parse_args()
    env = load_env()
    device = "mps" if torch.backends.mps.is_available() else "cpu"
    teacher: Ensemble = torch.load(args.teacher, weights_only=False).to(device).eval()
    total = {"chunks": 0, "strikes": 0, "reviewed_s": 0.0}
    for vid in args.videos:
        run_dir = env.ml_data_root / "runs" / vid
        key = groups_key(run_dir)
        f = load_fighters(run_dir, key)
        events = json.loads((run_dir / "events.json").read_text())
        skip = labelled_spans(vid)
        out_dir = ROOT / "data/labels/strikes" / args.set / vid
        out_dir.mkdir(parents=True, exist_ok=True)
        t0 = float(f.t[0])
        while t0 < float(f.t[-1]) - 5:
            t1 = min(t0 + args.chunk_s, float(f.t[-1]))
            c0, c1 = t0, t1
            t0 = t1
            if any(a < c1 and b > c0 for a, b in skip):
                continue
            seq = resample_30hz(f, c0 - PAD_S, c1 + PAD_S)
            inside = (seq.t >= c0) & (seq.t <= c1)
            both = seq.present.all(axis=1) & seq.live & inside
            if both.mean() < 0.3:
                continue
            n = len(seq.t)
            rd = Round(vid, "", 0, seq, np.zeros((n, 2, 4), np.float32), [], np.repeat(both[:, None], 2, 1), c0, c1)
            probs, _ = predict_all(teacher, rd)
            sure = extract(probs, seq.t, args.high, rd.reviewed)
            unsure = [e for e in extract(probs, seq.t, args.low, rd.reviewed) if e.peak < args.high]
            reviewed = {}
            for g in range(2):
                ok = both.copy()
                for e in unsure:
                    if e.fighter == g:
                        ok &= np.abs(seq.t - e.t) > args.margin_s
                windows, start = [], None
                for i, v in enumerate(ok):
                    if v and start is None:
                        start = i
                    if (not v or i == n - 1) and start is not None:
                        end = i if v else i - 1
                        if seq.t[end] - seq.t[start] >= 0.5:
                            windows.append([round(float(seq.t[start]), 3), round(float(seq.t[end]), 3)])
                        start = None
                reviewed["AB"[g]] = windows
            strikes = [
                {
                    "t_s": round(e.t, 3),
                    "group": "AB"[e.fighter],
                    "hand": ("left", "right")[e.hand],
                    "confidence": round(e.peak, 3),
                }
                for e in sure
            ]
            label = {
                "format": "strike_labels_v1",
                "bout_video_id": vid,
                "media_sha256": events.get("media_sha256"),
                "round": int(c0),
                "t_start_s": round(c0, 3),
                "t_end_s": round(c1, 3),
                "complete": True,
                "labeled_by": "teacher",
                "method": f"pseudo_{args.teacher.stem}",
                "weight": args.weight,
                "strikes": strikes,
                "reviewed_windows": [],
                "reviewed_windows_by_group": reviewed,
                "analysis_groups_key": key,
            }
            (out_dir / f"{int(c0)}.json").write_text(json.dumps(label) + "\n")
            total["chunks"] += 1
            total["strikes"] += len(strikes)
            total["reviewed_s"] += sum(b - a for w in reviewed.values() for a, b in w) / 2
        print(vid, json.dumps(total), flush=True)
    print(json.dumps(total))


if __name__ == "__main__":
    main()
