"""Glove crops (`boxinggpt_ml.data.glove`) for every round of a dataset list.

Stored per round as `<ML_DATA_ROOT>/glove/<video>/r<round>.npz`: `t` [S] (time of
the source frame), `feat` [S, 2, N_GLOVE] uint8, `ok` [S, 2]; one entry per 30 Hz
step from 3 s before the round to 3 s after. Existing files are kept.

    uv run python scripts/glove_features.py --dataset data/datasets/strike_v4.json [--workers 6]
"""

from __future__ import annotations

import argparse
import json
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import cv2
import numpy as np

from boxinggpt_ml.data.fighters import RATE_HZ, load_fighters
from boxinggpt_ml.data.glove import N_GLOVE, glove_crops
from boxinggpt_ml.env import ROOT, load_env

MARGIN_S = 3.0


def one(label_path: str) -> str:
    env = load_env()
    lab = json.loads(Path(label_path).read_text())
    vid, rnd = str(lab["bout_video_id"]), int(lab["round"])
    out = env.ml_data_root / "glove" / vid / f"r{rnd}.npz"
    if out.exists():
        return f"{vid[:8]} r{rnd}: exists"
    started = time.time()
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    grid = np.arange(float(lab["t_start_s"]) - MARGIN_S, float(lab["t_end_s"]) + MARGIN_S, 1.0 / RATE_HZ)
    j = np.clip(np.searchsorted(f.t, grid), 1, len(f.t) - 1)
    rows = np.unique(np.where(np.abs(f.t[j - 1] - grid) <= np.abs(f.t[j] - grid), j - 1, j))
    by_frame = {int(f.frame_index[r]): int(r) for r in rows}
    first, last = min(by_frame), max(by_frame)
    cap = cv2.VideoCapture(str(env.ml_data_root / "videos" / vid / "source.mp4"))
    k = cap.get(cv2.CAP_PROP_FRAME_HEIGHT) / f.size[1]
    feat = np.zeros((len(rows), 2, N_GLOVE), np.uint8)
    ok = np.zeros((len(rows), 2), bool)
    slot = {int(r): n for n, r in enumerate(rows)}
    pos = first
    cap.set(cv2.CAP_PROP_POS_FRAMES, pos)
    while pos <= last:
        good, frame = cap.read()
        if not good:
            break
        r = by_frame.get(pos)
        if r is not None:
            gray = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
            for g in range(2):
                feat[slot[r], g], ok[slot[r], g] = glove_crops(gray, f.kpt[r, g], k)
        pos += 1
    cap.release()
    out.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(out, t=f.t[rows], feat=feat, ok=ok)
    return f"{vid[:8]} r{rnd}: {len(rows)} steps, ok {ok.mean():.2f}, {time.time() - started:.0f} s"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, required=True)
    ap.add_argument("--workers", type=int, default=6)
    args = ap.parse_args()
    ds = json.loads((ROOT / args.dataset).read_text())
    paths = [str(ROOT / e["labels"]) for e in ds["rounds"]]
    cv2.setNumThreads(1)
    with ProcessPoolExecutor(args.workers) as pool:
        for msg in pool.map(one, paths):
            print(msg, flush=True)


if __name__ == "__main__":
    main()
