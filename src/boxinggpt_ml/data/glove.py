"""Glove crops of `strike-spotter` (glove branch, Spec 0004c version 3).

Per fighter and 30 Hz step: two small grey crops, one around each glove (left
hand first), from the source frame nearest to the step. The glove lies beyond
the wrist along the forearm, so the crop centre is the wrist moved
`AHEAD` forearm lengths further; the crop side is `SIDE` torso lengths. A hand
without a wrist keypoint gets a black crop. The model learns what matters in
the crops (motion blur, glove shape) with a small convolution net.

Stored flat as uint8 [2 * GLOVE * GLOVE] per fighter and step: left crop rows,
then right crop rows.
"""

from __future__ import annotations

import numpy as np

from boxinggpt_ml.data.fighters import (
    L_ELBOW,
    L_HIP,
    L_SHOULDER,
    L_WRIST,
    MIN_SCORE,
    R_ELBOW,
    R_HIP,
    R_SHOULDER,
    R_WRIST,
)
from boxinggpt_ml.data.motion import crop

GLOVE = 24
N_GLOVE = 2 * GLOVE * GLOVE
AHEAD = 0.35
SIDE = 0.7


def _torso(kp: np.ndarray, ok: np.ndarray) -> float | None:
    if not (ok[L_SHOULDER] and ok[R_SHOULDER]):
        return None
    sh = (kp[L_SHOULDER, :2] + kp[R_SHOULDER, :2]) / 2
    if ok[L_HIP] and ok[R_HIP]:
        t = float(np.linalg.norm(sh - (kp[L_HIP, :2] + kp[R_HIP, :2]) / 2))
    else:
        t = 1.5 * float(np.linalg.norm(kp[L_SHOULDER, :2] - kp[R_SHOULDER, :2]))
    return t if t > 2.0 else None


def glove_boxes(kp: np.ndarray, k: float) -> list[tuple[float, float, float] | None]:
    """Centre and side (video pixels) of the left and right glove crop, from Halpe
    keypoints [26, 3] in analysis pixels (`k` scales to video pixels)."""
    ok = np.isfinite(kp[:, 0]) & (np.nan_to_num(kp[:, 2]) >= MIN_SCORE)
    torso = _torso(kp, ok)
    out: list[tuple[float, float, float] | None] = []
    for wrist, elbow in ((L_WRIST, L_ELBOW), (R_WRIST, R_ELBOW)):
        if torso is None or not ok[wrist]:
            out.append(None)
            continue
        c = kp[wrist, :2].copy()
        if ok[elbow]:
            c = c + AHEAD * (kp[wrist, :2] - kp[elbow, :2])
        out.append((float(c[0]) * k, float(c[1]) * k, SIDE * torso * k))
    return out


def glove_crops(gray: np.ndarray, kp: np.ndarray, k: float) -> tuple[np.ndarray, bool]:
    """Flat crops [N_GLOVE] uint8 of both gloves and whether at least one hand was found."""
    out = np.zeros((2, GLOVE, GLOVE), np.uint8)
    found = False
    for h, box in enumerate(glove_boxes(kp, k)):
        if box is not None:
            out[h] = crop(gray, box, GLOVE)
            found = True
    return out.reshape(-1), found


def mirror(feat: np.ndarray) -> np.ndarray:
    """Crops of the horizontally flipped picture: hands swapped, each crop flipped (any leading shape)."""
    lead = feat.shape[:-1]
    c = feat.reshape(*lead, 2, GLOVE, GLOVE)[..., ::-1, :, ::-1]
    return np.ascontiguousarray(c).reshape(*lead, N_GLOVE)
