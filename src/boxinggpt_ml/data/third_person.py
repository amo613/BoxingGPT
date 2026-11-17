"""The third person between the fighters (mostly the referee), per analysis frame, from every person box.

The Rust function `domain::events::third_person` computes the same values from the detections of a frame that are
not one of the two fighters; here the fighter detections are recognised by their exact box (the fighter file
copies the detection box). Values: present, along (0 at fighter A, 1 at fighter B), distance from the line
between the fighters, size, distance from their midpoint (all lengths in mean fighter box heights) and the
number of other people that close (divided by 3). All 0 when a fighter is missing or nobody is close.
"""

from __future__ import annotations

import json
from functools import cache
from pathlib import Path

import numpy as np

N_THIRD = 6
NEAR = 2.5  # fighter heights from the midpoint between the fighters


def third_person(fighters: np.ndarray, others: np.ndarray) -> np.ndarray:
    """`fighters` [2, 4] boxes (x, y, w, h; NaN when missing), `others` [K, 4] -> [N_THIRD]."""
    out = np.zeros(N_THIRD, np.float64)
    if not np.isfinite(fighters).all() or len(others) == 0:
        return out
    f = fighters.astype(np.float64)
    ca = f[0, :2] + f[0, 2:] / 2
    cb = f[1, :2] + f[1, 2:] / 2
    h = (f[0, 3] + f[1, 3]) / 2
    if h <= 0:
        return out
    m = (ca + cb) / 2
    o = others.astype(np.float64)
    c = o[:, :2] + o[:, 2:] / 2
    dist = np.hypot(c[:, 0] - m[0], c[:, 1] - m[1]) / h
    k = int(np.argmin(dist))
    if dist[k] > NEAR:
        return out
    v = cb - ca
    length = max(float(np.hypot(v[0], v[1])), 1e-3)
    d = c[k] - ca
    out[0] = 1.0
    out[1] = np.clip((d[0] * v[0] + d[1] * v[1]) / (length * length), -1.0, 2.0)
    out[2] = min(abs(v[0] * d[1] - v[1] * d[0]) / (length * h), 3.0)
    out[3] = min(o[k, 3] / h, 2.0)
    out[4] = dist[k]
    out[5] = min(int((dist <= NEAR).sum()), 3) / 3.0
    return out


def frame_features(bbox: np.ndarray, start: np.ndarray, det_bbox: np.ndarray, frames: np.ndarray) -> np.ndarray:
    """Third person values for the analysis frames `frames`: `bbox` [n, 2, 4] fighter boxes, `start` and
    `det_bbox` the detection file. -> [len(frames), N_THIRD]."""
    out = np.zeros((len(frames), N_THIRD), np.float32)
    for i, fr in enumerate(frames):
        dets = det_bbox[start[fr] : start[fr + 1]]
        fb = bbox[fr]
        keep = np.ones(len(dets), bool)
        for g in range(2):
            if np.isfinite(fb[g]).all():
                keep &= ~(dets == fb[g]).all(1)
        out[i] = third_person(fb, dets[keep])
    return out


@cache
def _detect_index(analysis_root: Path) -> dict[tuple[int, int, int], list[str]]:
    idx: dict[tuple[int, int, int], list[str]] = {}
    for d in sorted(analysis_root.iterdir()):
        try:
            fi = json.loads((d / "frames.json").read_text())["index"]
        except (OSError, ValueError, KeyError):
            continue
        if (d / "detect.npz").exists() and fi:
            idx.setdefault((len(fi), int(fi[0]), int(fi[-1])), []).append(d.name)
    return idx


def detect_for(analysis_root: Path, frame_index: np.ndarray, bbox: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """The cached detection file (`start`, `bbox`) of the run a fighter file came from: same analysis
    frames and every fighter box among its detections."""
    for key in _detect_index(analysis_root).get((len(frame_index), int(frame_index[0]), int(frame_index[-1])), []):
        z = np.load(analysis_root / key / "detect.npz")
        start, det = z["start"], z["bbox"]
        rows = [f for f in range(0, len(frame_index), max(1, len(frame_index) // 300)) if np.isfinite(bbox[f]).all()]
        if all((det[start[f] : start[f + 1]] == bbox[f, g]).all(1).any() for f in rows for g in range(2)):
            return start, det
    raise FileNotFoundError(f"no detection file for the fighter file with {len(frame_index)} frames")
