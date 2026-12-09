"""Image features of `strike-spotter` from a frozen, pretrained image model (DINOv2 small).

Per fighter and 30 Hz step: a square crop around the fighter's box (side `MARGIN`
times the longer box side) from the source frame nearest to the step, resized to
`SIZE` and passed through DINOv2 small. Kept per crop: the class token and the mean
of the patch tokens (`EMB` values), once for the crop and once for its mirror image,
so the mirror augmentation can swap them (`mirror`). Pretrained features instead of
crops learned from scratch, which overfit on our few rounds (glove branch, A3).

Stored as float16 [2 * EMB] per fighter and step: crop first, mirror image second.
For the model each half is reduced to `DIM` values by a PCA fitted on the training
rounds (`fit_pca`, file `dino/pca.npz`), so the model sees `N_DINO` values, and the
mean over 1 s around each step is subtracted (`change`): the model sees how the
picture of a fighter changes, not how the fighter looks (raw features overfit to the
look of the training fighters, test F1 0.576 against 0.599 without the image branch).
"""

from __future__ import annotations

import cv2
import numpy as np

SIZE = 224
MARGIN = 1.15
EMB = 2 * 384
DIM = 64
N_DINO = 2 * DIM
MEAN = np.array([0.485, 0.456, 0.406], np.float32)
STD = np.array([0.229, 0.224, 0.225], np.float32)


def fighter_crop(frame_bgr: np.ndarray, box: np.ndarray, k: float) -> np.ndarray | None:
    """Normalised RGB crop [3, SIZE, SIZE] around `box` (x, y, w, h in analysis pixels, times `k`
    for the source frame); None for a missing box."""
    if not np.all(np.isfinite(box)) or box[2] <= 1 or box[3] <= 1:
        return None
    cx, cy = (box[0] + box[2] / 2) * k, (box[1] + box[3] / 2) * k
    half = MARGIN * max(box[2], box[3]) * k / 2
    x0, y0 = round(cx - half), round(cy - half)
    side = max(round(2 * half), 2)
    h, w = frame_bgr.shape[:2]
    pad = cv2.copyMakeBorder(
        frame_bgr[max(y0, 0) : min(y0 + side, h), max(x0, 0) : min(x0 + side, w)],
        max(-y0, 0),
        max(y0 + side - h, 0),
        max(-x0, 0),
        max(x0 + side - w, 0),
        cv2.BORDER_CONSTANT,
    )
    rgb = cv2.resize(pad, (SIZE, SIZE), interpolation=cv2.INTER_AREA)[:, :, ::-1].astype(np.float32) / 255.0
    return ((rgb - MEAN) / STD).transpose(2, 0, 1)


def embed(hidden: np.ndarray) -> np.ndarray:
    """Class token and mean patch token [B, EMB] of DINOv2 output [B, 1 + patches, 384]."""
    return np.concatenate([hidden[:, 0], hidden[:, 1:].mean(axis=1)], axis=1)


def mirror(feat: np.ndarray) -> np.ndarray:
    """Features of the horizontally flipped picture: crop and mirror image swapped (any leading
    shape; stored [2 * EMB] or model [N_DINO] features)."""
    half = feat.shape[-1] // 2
    return np.concatenate([feat[..., half:], feat[..., :half]], axis=-1)


def fit_pca(feat: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Mean [EMB] and projection [EMB, DIM] (scaled to unit variance) of features [N, EMB]."""
    mean = feat.mean(axis=0)
    _, sv, vt = np.linalg.svd(feat - mean, full_matrices=False)
    std = sv[:DIM] / np.sqrt(max(len(feat) - 1, 1))
    return mean.astype(np.float32), (vt[:DIM].T / std).astype(np.float32)


def reduce(feat: np.ndarray, mean: np.ndarray, proj: np.ndarray) -> np.ndarray:
    """Stored features [..., 2 * EMB] to model features [..., N_DINO]: each half projected."""
    return np.concatenate([(feat[..., :EMB] - mean) @ proj, (feat[..., EMB:] - mean) @ proj], axis=-1)


def change(feat: np.ndarray, ok: np.ndarray, half: int = 15) -> np.ndarray:
    """Features [S, 2, N] minus their mean over the usable steps within `half` steps
    (per fighter); 0 where not usable."""
    okf = ok.astype(np.float32)[..., None]
    zero = np.zeros((1, *feat.shape[1:]), np.float32)
    c = np.cumsum(np.concatenate([zero, feat * okf]), axis=0)
    n = np.cumsum(np.concatenate([zero[..., :1], okf]), axis=0)
    i = np.arange(len(feat))
    lo, hi = np.clip(i - half, 0, len(feat)), np.clip(i + half + 1, 0, len(feat))
    mean = (c[hi] - c[lo]) / np.maximum(n[hi] - n[lo], 1.0)
    return np.where(ok[..., None], feat - mean, 0.0).astype(np.float32)
