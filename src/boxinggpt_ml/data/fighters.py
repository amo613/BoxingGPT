"""Fighter export of a worker run (`fighters.npz`) and resampling to 30 Hz.

Keypoints follow the Halpe 26 order of the `pose` model; temporal models use
the first 17 (COCO). Index 0 of the fighter axis is group A, 1 is group B.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np

RATE_HZ = 30.0
MIN_SCORE = 0.3

L_SHOULDER, R_SHOULDER, L_ELBOW, R_ELBOW, L_WRIST, R_WRIST, L_HIP, R_HIP = 5, 6, 7, 8, 9, 10, 11, 12
NOSE, L_EYE, R_EYE = 0, 1, 2
COCO = 17
MIRROR = [0, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16, 15]


@dataclass
class Fighters:
    kpt: np.ndarray  # [F, 2, 26, 3] x, y, score; NaN when the fighter is missing
    bbox: np.ndarray  # [F, 2, 4]
    track: np.ndarray  # [F, 2]
    stance: np.ndarray  # [F, 2] -1 unknown, 0 orthodox, 1 southpaw
    live: np.ndarray  # [F] bool
    cam: np.ndarray  # [F, 4] dx, dy, scale, response
    t: np.ndarray  # [F] t_video_s
    frame_index: np.ndarray  # [F]
    size: tuple[int, int]
    fps: float


def run_files(run_dir: Path) -> dict[str, Path]:
    run = json.loads((run_dir / "run.json").read_text())
    return {k: Path(v) for k, v in run["files"].items()}


def groups_key(run_dir: Path) -> str:
    """Cache key of the `groups` stage of the current run (labels refer to its A and B)."""
    return str(json.loads((run_dir / "run.json").read_text())["stages"]["groups"]["key"])


def load_fighters(run_dir: Path, key: str | None = None) -> Fighters:
    """Fighters of the current run, or of the `groups` cache entry `key` when given."""
    path = run_files(run_dir)["fighters"] if key is None else run_dir.parents[1] / "analysis" / key / "fighters.npz"
    z = np.load(path)
    size = z["size"]
    return Fighters(
        kpt=z["kpt"],
        bbox=z["bbox"],
        track=z["track"],
        stance=z["stance"],
        live=z["live"].astype(bool),
        cam=z["cam"],
        t=z["t"],
        frame_index=z["frame_index"],
        size=(int(size[0]), int(size[1])),
        fps=float(z["fps"][0]),
    )


@dataclass
class Seq30:
    """Keypoints on a fixed 30 Hz grid (linear interpolation, one frame lookahead)."""

    t: np.ndarray  # [T]
    xy: np.ndarray  # [T, 2, 17, 2] pixels, 0 where missing
    mask: np.ndarray  # [T, 2, 17] bool
    present: np.ndarray  # [T, 2] fighter present
    live: np.ndarray  # [T] bool
    stance: np.ndarray  # [T, 2]


def resample_30hz(f: Fighters, t_start: float, t_end: float) -> Seq30:
    grid = np.arange(t_start, t_end, 1.0 / RATE_HZ)
    n = len(grid)
    xy = np.zeros((n, 2, COCO, 2), np.float32)
    mask = np.zeros((n, 2, COCO), bool)
    present = np.zeros((n, 2), bool)
    stance = np.full((n, 2), -1, np.int8)
    idx = np.clip(np.searchsorted(f.t, grid, side="right") - 1, 0, len(f.t) - 1)
    nxt = np.clip(idx + 1, 0, len(f.t) - 1)
    span = np.maximum(f.t[nxt] - f.t[idx], 1e-9)
    w = np.clip((grid - f.t[idx]) / span, 0.0, 1.0)[:, None]
    live = f.live[idx]
    for g in range(2):
        a = f.kpt[idx, g, :COCO, :]
        b = f.kpt[nxt, g, :COCO, :]
        ok_a = np.isfinite(a[..., 0]) & (a[..., 2] >= MIN_SCORE)
        ok_b = np.isfinite(b[..., 0]) & (b[..., 2] >= MIN_SCORE)
        both = ok_a & ok_b
        pa = np.nan_to_num(a[..., :2])
        pb = np.nan_to_num(b[..., :2])
        interp = pa + (pb - pa) * w[:, :, None]
        use_a = ok_a & ~ok_b
        out = np.where(both[..., None], interp, np.where(use_a[..., None], pa, 0.0))
        xy[:, g] = out
        mask[:, g] = both | use_a
        present[:, g] = np.isfinite(f.kpt[idx, g, 0, 0]) | np.isfinite(f.bbox[idx, g, 0])
        stance[:, g] = f.stance[idx, g]
    return Seq30(t=grid, xy=xy, mask=mask, present=present, live=live, stance=stance)
