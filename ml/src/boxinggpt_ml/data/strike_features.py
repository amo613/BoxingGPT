"""Input features of `strike-spotter` v1 (Spec 0004a).

Per 30 Hz step and fighter (own group first in the fighter axis is not
needed: the encoder is shared, every fighter gets its own vector):

| slice   | content                                                            |
|---------|--------------------------------------------------------------------|
| 0:34    | 17 COCO points (x, y) relative to the own hip centre / torso length |
|         | (without hips: shoulder centre / shoulder width); 0 when missing    |
| 34:51   | 17 masks (1 present, 0 missing)                                     |
| 51:55   | speed of left and right wrist (vx, vy) in body units per second     |
| 55:57   | vector to the opponent's hip centre in own body units               |
| 57:59   | distance of left and right wrist to the opponent's head             |
| 59      | opponent mask (1 present)                                           |

The Rust stage `strikes` must compute exactly the same values (parity test
against `golden.npz`).
"""

from __future__ import annotations

import numpy as np

from boxinggpt_ml.data.fighters import (
    L_EYE,
    L_HIP,
    L_SHOULDER,
    L_WRIST,
    NOSE,
    R_EYE,
    R_HIP,
    R_SHOULDER,
    R_WRIST,
    RATE_HZ,
)

N_FEAT = 60
WINDOW = 60
LOOKAHEAD = 15
CLIP = 12.0


def body_frame(xy: np.ndarray, mask: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Origin [T, 2], scale [T] and validity [T] of the body coordinate frame."""
    hips = mask[:, L_HIP] & mask[:, R_HIP]
    sh = mask[:, L_SHOULDER] & mask[:, R_SHOULDER]
    hip_mid = (xy[:, L_HIP] + xy[:, R_HIP]) / 2
    sh_mid = (xy[:, L_SHOULDER] + xy[:, R_SHOULDER]) / 2
    torso = np.linalg.norm(sh_mid - hip_mid, axis=1)
    sh_w = np.linalg.norm(xy[:, L_SHOULDER] - xy[:, R_SHOULDER], axis=1)
    use_hip = hips & sh & (torso > 1.0)
    use_sh = ~use_hip & sh & (sh_w > 1.0)
    origin = np.where(use_hip[:, None], hip_mid, sh_mid)
    scale = np.where(use_hip, torso, sh_w)
    ok = use_hip | use_sh
    return origin, np.where(ok, scale, 1.0), ok


def head_point(xy: np.ndarray, mask: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    eyes = mask[:, L_EYE] & mask[:, R_EYE]
    eye_mid = (xy[:, L_EYE] + xy[:, R_EYE]) / 2
    head = np.where(mask[:, NOSE, None], xy[:, NOSE], eye_mid)
    return head, mask[:, NOSE] | eyes


def features(xy: np.ndarray, mask: np.ndarray) -> np.ndarray:
    """Features [T, 2, 60] from keypoints [T, 2, 17, 2] and masks [T, 2, 17] on the 30 Hz grid."""
    t_len = xy.shape[0]
    out = np.zeros((t_len, 2, N_FEAT), np.float32)
    frames = [body_frame(xy[:, g], mask[:, g]) for g in range(2)]
    heads = [head_point(xy[:, g], mask[:, g]) for g in range(2)]
    for g in range(2):
        o = 1 - g
        origin, scale, ok = frames[g]
        m = mask[:, g] & ok[:, None]
        rel = (xy[:, g] - origin[:, None, :]) / scale[:, None, None]
        rel = np.where(m[..., None], rel, 0.0)
        out[:, g, 0:34] = rel.reshape(t_len, 34)
        out[:, g, 34:51] = m.astype(np.float32)
        for j, w in enumerate((L_WRIST, R_WRIST)):
            prev = np.roll(rel[:, w], 1, axis=0)
            okv = m[:, w] & np.roll(m[:, w], 1)
            okv[0] = False
            v = (rel[:, w] - prev) * RATE_HZ
            out[:, g, 51 + 2 * j : 53 + 2 * j] = np.where(okv[:, None], v, 0.0)
        o_origin, _, o_ok = frames[o]
        both = ok & o_ok
        out[:, g, 55:57] = np.where(both[:, None], (o_origin - origin) / scale[:, None], 0.0)
        head, head_ok = heads[o]
        for j, w in enumerate((L_WRIST, R_WRIST)):
            okd = m[:, w] & head_ok
            d = np.linalg.norm(xy[:, g, w] - head, axis=1) / scale
            out[:, g, 57 + j] = np.where(okd, d, 0.0)
        out[:, g, 59] = o_ok.astype(np.float32)
        out[~ok, g, :] = 0.0
    return np.clip(out, -CLIP, CLIP)


def window_at(feat: np.ndarray, i_eval: int, window: int = WINDOW, lookahead: int = LOOKAHEAD) -> np.ndarray:
    """Window [window, 2, F] whose evaluated step `i_eval` lies `lookahead` steps before its end (zero padded)."""
    end = i_eval + lookahead + 1
    start = end - window
    w = np.zeros((window, 2, feat.shape[2]), np.float32)
    a, b = max(start, 0), min(end, feat.shape[0])
    if b > a:
        w[a - start : b - start] = feat[a:b]
    return w
