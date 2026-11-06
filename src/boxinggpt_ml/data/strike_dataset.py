"""Training data of `strike-spotter`: labelled rounds as 30 Hz sequences with
targets, sampling only inside reviewed windows, and augmentation on keypoints."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

import numpy as np

from boxinggpt_ml.data.fighters import MIRROR, RATE_HZ, Seq30, load_fighters, resample_30hz
from boxinggpt_ml.data.strike_features import LOOKAHEAD, WINDOW, features, window_at

SIGMA_STEPS = 2.0  # bell of two frames (sigma) around each labelled onset
PAD_S = (WINDOW - LOOKAHEAD) / RATE_HZ + 0.2


@dataclass
class Round:
    video_id: str
    kind: str  # amateur_fixed | tv
    round: int
    seq: Seq30
    target: np.ndarray  # [T, 2, 2] bell targets
    onsets: list[tuple[float, int, int]]  # (t_s, fighter, hand)
    reviewed: np.ndarray  # [T, 2] bool: evaluated step inside a reviewed window of that fighter
    t_start: float
    t_end: float


def load_round(label_file: Path, ml_data_root: Path, kind: str) -> Round:
    lab = json.loads(label_file.read_text())
    f = load_fighters(ml_data_root / "runs" / lab["bout_video_id"], lab.get("analysis_groups_key"))
    t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])
    seq = resample_30hz(f, t0 - PAD_S, t1 + PAD_S)
    n = len(seq.t)
    target = np.zeros((n, 2, 2), np.float32)
    onsets: list[tuple[float, int, int]] = []
    steps = np.arange(n)
    for s in lab["strikes"]:
        g = 0 if s["group"] == "A" else 1
        h = 0 if s["hand"] == "left" else 1
        pos = (float(s["t_s"]) - seq.t[0]) * RATE_HZ
        bell = np.exp(-0.5 * ((steps - pos) / SIGMA_STEPS) ** 2)
        target[:, g, h] = np.maximum(target[:, g, h], bell)
        onsets.append((float(s["t_s"]), g, h))
    reviewed = np.zeros((n, 2), bool)
    by_group = lab.get("reviewed_windows_by_group") or {"A": lab["reviewed_windows"], "B": lab["reviewed_windows"]}
    for g, key in enumerate("AB"):
        for a, b in by_group[key]:
            reviewed[:, g] |= (seq.t >= a) & (seq.t <= b)
    reviewed &= ((seq.t >= t0) & (seq.t <= t1))[:, None]
    return Round(lab["bout_video_id"], kind, int(lab["round"]), seq, target, onsets, reviewed, t0, t1)


@dataclass
class Augment:
    p_mirror: float = 0.5
    rot_deg: float = 15.0
    scale: tuple[float, float] = (0.8, 1.25)
    perspective: float = 0.1
    stretch: tuple[float, float] = (0.8, 1.25)
    noise: float = 0.01
    drop_point: float = 0.05
    drop_frame: float = 0.05


def _augment_window(
    xy: np.ndarray, mask: np.ndarray, tgt: np.ndarray, rng: np.random.Generator, a: Augment
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Augment raw keypoints of a window ([T, 2, 17, 2] in pixels) and its target [2, 2]."""
    xy = xy.copy()
    mask = mask.copy()
    tgt = tgt.copy()
    centre = np.where(mask[..., None], xy, np.nan).reshape(-1, 2)
    c = np.nanmean(centre, axis=0) if np.isfinite(centre).any() else np.zeros(2)
    p = xy - c
    if rng.random() < a.p_mirror:
        p[..., 0] = -p[..., 0]
        p = p[:, :, MIRROR]
        mask = mask[:, :, MIRROR]
        tgt = tgt[:, ::-1]
    ang = np.deg2rad(rng.uniform(-a.rot_deg, a.rot_deg))
    rot = np.array([[np.cos(ang), -np.sin(ang)], [np.sin(ang), np.cos(ang)]])
    s = rng.uniform(*a.scale)
    persp = np.diag([1.0 + rng.uniform(-a.perspective, a.perspective), 1.0])
    p = p @ (rot @ persp).T * s
    scale_px = np.nanmax(np.abs(np.where(mask[..., None], p, np.nan))) if mask.any() else 1.0
    p += rng.normal(0, a.noise * max(float(scale_px), 1.0), p.shape)
    xy = p + c
    mask &= rng.random(mask.shape) >= a.drop_point
    drop = rng.random(xy.shape[0]) < a.drop_frame
    for i in np.flatnonzero(drop):
        if i > 0:
            xy[i] = xy[i - 1]
            mask[i] = mask[i - 1]
    return xy, mask, tgt


def stretch_time(xy: np.ndarray, mask: np.ndarray, factor: float, anchor: int) -> tuple[np.ndarray, np.ndarray]:
    """Resample a sequence in time around step `anchor` (the evaluated step, so the
    target stays aligned); factor > 1 slows down. Steps without source are masked."""
    n = xy.shape[0]
    src = anchor + (np.arange(n) - anchor) / factor
    inside = (src >= 0) & (src <= n - 1)
    src = np.clip(src, 0, n - 1)
    i0 = np.clip(np.floor(src).astype(int), 0, n - 1)
    i1 = np.clip(i0 + 1, 0, n - 1)
    w = (src - i0)[:, None, None, None]
    out = xy[i0] * (1 - w) + xy[i1] * w
    m = mask[i0] & mask[i1] & inside[:, None, None]
    return out.astype(np.float32), m


class StrikeSamples:
    """Draws training windows from labelled rounds."""

    def __init__(self, rounds: list[Round], aug: Augment | None, pos_share: float = 0.3, seed: int = 0) -> None:
        self.rounds = rounds
        self.aug = aug
        self.rng = np.random.default_rng(seed)
        self.pos_share = pos_share
        self.index = [(r, i) for r, rd in enumerate(rounds) for i in np.flatnonzero(rd.reviewed.any(axis=1))]
        self.pos = [
            (r, i) for (r, i) in self.index if (rounds[r].target[i] * rounds[r].reviewed[i][:, None]).max() > 0.5
        ]

    def window(self, r: int, i: int) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        rd = self.rounds[r]
        tgt = rd.target[i]
        weight = rd.reviewed[i].astype(np.float32)
        # One extra step in front so the first wrist speed of the window is real,
        # as in the streaming features of the worker.
        end = i + LOOKAHEAD + 1
        start = end - WINDOW - 1
        a, b = max(start, 0), min(end, len(rd.seq.t))
        xy = np.zeros((WINDOW + 1, 2, 17, 2), np.float32)
        mask = np.zeros((WINDOW + 1, 2, 17), bool)
        xy[a - start : b - start] = rd.seq.xy[a:b]
        mask[a - start : b - start] = rd.seq.mask[a:b]
        if self.aug is not None:
            st = self.rng.uniform(*self.aug.stretch)
            xy, mask = stretch_time(xy, mask, st, anchor=WINDOW - LOOKAHEAD)
            xy, mask, tgt = _augment_window(xy, mask, tgt, self.rng, self.aug)
        feat = features(xy, mask)[1:]
        return feat, tgt.astype(np.float32), weight

    def batch(self, size: int) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        n_pos = int(size * self.pos_share) if self.pos else 0
        picks = [self.pos[j] for j in self.rng.integers(0, len(self.pos), n_pos)] if n_pos else []
        picks += [self.index[j] for j in self.rng.integers(0, len(self.index), size - n_pos)]
        xs, ys, ws = zip(*(self.window(r, i) for r, i in picks), strict=True)
        return np.stack(xs), np.stack(ys), np.stack(ws)


def all_windows(rd: Round) -> tuple[np.ndarray, np.ndarray]:
    """Windows for every reviewed step of a round (no augmentation), with step indices."""
    feat = features(rd.seq.xy, rd.seq.mask)
    idx = np.flatnonzero(rd.reviewed.any(axis=1))
    return np.stack([window_at(feat, int(i)) for i in idx]) if len(idx) else np.zeros(
        (0, WINDOW, 2, 60), np.float32
    ), idx
