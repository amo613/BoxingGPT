"""Image motion features of `strike-spotter` (image branch, no learned weights).

Per fighter and 30 Hz step: dense optical flow (Farnebäck, OpenCV) inside a
square crop around the upper body and both gloves, between the source frame
nearest to the step and the frame before it, with the same crop box on both
frames. The flow is scaled to crop units per 1/30 s and the crop's median
flow is removed (camera pan and the fighter's own step), so what remains is
arm and body motion relative to the fighter. It does not depend on the
keypoints of the arms, which are often wrong in close exchanges.

| slice | content                                                    |
|-------|------------------------------------------------------------|
| 0:32  | mean flow (dx, dy) per cell of a 4 x 4 grid, row by row     |
| 32:48 | 90th percentile of the flow magnitude per cell              |

`mirror` gives the features of the horizontally flipped crop (for the mirror
augmentation of the keypoints).
"""

from __future__ import annotations

import cv2
import numpy as np

from boxinggpt_ml.data.fighters import L_HIP, L_SHOULDER, MIN_SCORE, R_HIP, R_SHOULDER

CROP = 64
GRID = 4
N_MOTION = 3 * GRID * GRID
REACH = 2.8  # crop side in torso lengths: shoulders plus a fully extended arm on either side
CLIP = 12.0


def upper_body_box(kp: np.ndarray, bbox: np.ndarray, k: float) -> tuple[float, float, float] | None:
    """Centre and side (video pixels) of the crop around one fighter, from Halpe keypoints
    [26, 3] and box [4] in analysis pixels (`k` scales to video pixels)."""
    ok = np.isfinite(kp[:, 0]) & (np.nan_to_num(kp[:, 2]) >= MIN_SCORE)
    if ok[L_SHOULDER] and ok[R_SHOULDER]:
        sh = (kp[L_SHOULDER, :2] + kp[R_SHOULDER, :2]) / 2
        if ok[L_HIP] and ok[R_HIP]:
            torso = float(np.linalg.norm(sh - (kp[L_HIP, :2] + kp[R_HIP, :2]) / 2))
        else:
            torso = 1.5 * float(np.linalg.norm(kp[L_SHOULDER, :2] - kp[R_SHOULDER, :2]))
        if torso > 2.0:
            side = REACH * torso
            return float(sh[0]) * k, float(sh[1] + 0.25 * torso) * k, side * k
    if np.isfinite(bbox[0]) and bbox[3] > 4.0:
        x, y, w, h = (float(v) for v in bbox)
        return (x + w / 2) * k, (y + 0.35 * h) * k, 0.9 * h * k
    return None


def crop(gray: np.ndarray, box: tuple[float, float, float], size: int = CROP) -> np.ndarray:
    """Square crop [size, size] around `box` (area resampling); outside the frame is black."""
    cx, cy, side = box
    n = max(round(side), 2)
    x0, y0 = round(cx - side / 2), round(cy - side / 2)
    h, w = gray.shape
    pad = max(0, -x0, -y0, x0 + n - w, y0 + n - h)
    if pad:
        gray = cv2.copyMakeBorder(gray, pad, pad, pad, pad, cv2.BORDER_CONSTANT, value=0)
        x0, y0 = x0 + pad, y0 + pad
    return cv2.resize(gray[y0 : y0 + n, x0 : x0 + n], (size, size), interpolation=cv2.INTER_AREA)


def flow_features(prev: np.ndarray, cur: np.ndarray, per_step: float) -> np.ndarray:
    """Features [N_MOTION] from two crops; `per_step` scales the flow of one source frame
    interval to 1/30 s (fps / 30)."""
    flow = cv2.calcOpticalFlowFarneback(prev, cur, None, 0.5, 3, 9, 3, 5, 1.1, 0)  # type: ignore[call-overload]
    flow = flow * per_step / CROP * 10.0  # tenths of the crop side per 1/30 s
    flow -= np.median(flow.reshape(-1, 2), axis=0)
    c = CROP // GRID
    cells = flow.reshape(GRID, c, GRID, c, 2)
    mean = cells.mean(axis=(1, 3))  # [GRID, GRID, 2]
    # Arms are thin in the crop: the 90th percentile of a cell keeps them, a mean would not.
    mag = np.percentile(np.linalg.norm(cells, axis=4).transpose(0, 2, 1, 3).reshape(GRID, GRID, -1), 90, axis=2)
    out = np.concatenate([mean.reshape(-1), mag.reshape(-1)]).astype(np.float32)
    return np.clip(out, -CLIP, CLIP)


def mirror(feat: np.ndarray) -> np.ndarray:
    """Features of the horizontally flipped crop: columns reversed, dx negated (any leading shape)."""
    lead = feat.shape[:-1]
    mean = feat[..., : 2 * GRID * GRID].reshape(*lead, GRID, GRID, 2)[..., ::-1, :].copy()
    mean[..., 0] = -mean[..., 0]
    mag = feat[..., 2 * GRID * GRID :].reshape(*lead, GRID, GRID)[..., ::-1]
    return np.concatenate([mean.reshape(*lead, -1), mag.reshape(*lead, -1)], axis=-1)


def on_grid(t_store: np.ndarray, feat: np.ndarray, ok: np.ndarray, grid: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Stored features [S, 2, N] at times `t_store` mapped onto a 30 Hz `grid` (nearest,
    within 1/60 s); steps without a stored value are 0 and not ok."""
    n = len(grid)
    out = np.zeros((n, 2, feat.shape[-1]), np.float32)
    good = np.zeros((n, 2), bool)
    if len(t_store) == 0:
        return out, good
    j = np.clip(np.searchsorted(t_store, grid), 1, len(t_store) - 1)
    j = np.where(np.abs(t_store[j - 1] - grid) <= np.abs(t_store[j] - grid), j - 1, j)
    near = np.abs(t_store[j] - grid) <= 1.0 / 60 + 1e-6
    out[near] = feat[j[near]]
    good[near] = ok[j[near]]
    out[~good] = 0.0
    return out, good
