"""Training data of `strike-spotter`: labelled rounds as 30 Hz sequences with
targets, sampling only inside reviewed windows, and augmentation on keypoints
(and on the motion features of the image branch, when a round has them)."""

from __future__ import annotations

import json
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path

import numpy as np

from boxinggpt_ml.data import dino, glove
from boxinggpt_ml.data.fighters import MIRROR, RATE_HZ, Seq30, load_fighters, resample_30hz
from boxinggpt_ml.data.motion import mirror, on_grid
from boxinggpt_ml.data.strike_features import LOOKAHEAD, N_FEAT, WINDOW, features, window_at

SIGMA_STEPS = 2.0  # bell of two frames (sigma) around each labelled onset
PAD_S = (WINDOW - LOOKAHEAD) / RATE_HZ + 0.2


@dataclass
class Round:
    video_id: str
    kind: str  # amateur_fixed | tv
    round: int
    seq: Seq30
    target: np.ndarray  # [T, 2, 4] bell targets: strike left, right, feint left, right
    onsets: list[tuple[float, int, int]]  # (t_s, fighter, hand)
    reviewed: np.ndarray  # [T, 2] bool: evaluated step inside a reviewed window of that fighter
    t_start: float
    t_end: float
    has_feints: bool = False  # reviewed with guide 2 (feints marked)
    feint_onsets: list[tuple[float, int, int]] | None = None
    weight: float = 1.0  # loss weight of the round (pseudo labels lower)
    motion: np.ndarray | None = None  # [T, 2, N] image branch: motion features (data/motion.py) or glove crops
    motion_ok: np.ndarray | None = None  # [T, 2]
    image: str = "motion"  # kind of the image branch: "motion" or "glove" (data/glove.py)


def load_round(label_file: Path, ml_data_root: Path, kind: str, motion: bool | str = False) -> Round:
    """A labelled round; with `motion` also its image branch: True or "motion" for the motion
    features (scripts/motion_features.py), "glove" for the glove crops (scripts/glove_features.py),
    "dino" for the DINOv2 image features (scripts/dino_features.py)."""
    lab = json.loads(label_file.read_text())
    f = _fighters(ml_data_root / "runs" / lab["bout_video_id"], lab.get("analysis_groups_key"))
    t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])
    seq = resample_30hz(f, t0 - PAD_S, t1 + PAD_S)
    n = len(seq.t)
    target = np.zeros((n, 2, 4), np.float32)
    onsets: list[tuple[float, int, int]] = []
    feint_onsets: list[tuple[float, int, int]] = []
    steps = np.arange(n)
    has_feints = "feints" in lab
    for col, key, out in ((0, "strikes", onsets), (2, "feints", feint_onsets)):
        for s in lab.get(key, []):
            g = 0 if s["group"] == "A" else 1
            h = 0 if s["hand"] == "left" else 1
            pos = (float(s["t_s"]) - seq.t[0]) * RATE_HZ
            bell = np.exp(-0.5 * ((steps - pos) / SIGMA_STEPS) ** 2)
            target[:, g, col + h] = np.maximum(target[:, g, col + h], bell)
            out.append((float(s["t_s"]), g, h))
    reviewed = np.zeros((n, 2), bool)
    by_group = lab.get("reviewed_windows_by_group") or {"A": lab["reviewed_windows"], "B": lab["reviewed_windows"]}
    for g, key in enumerate("AB"):
        for a, b in by_group[key]:
            reviewed[:, g] |= (seq.t >= a) & (seq.t <= b)
    reviewed &= ((seq.t >= t0) & (seq.t <= t1))[:, None]
    mot = mot_ok = None
    image = "motion" if motion is True else str(motion or "motion")
    if motion:
        path = ml_data_root / image / lab["bout_video_id"] / f"r{lab['round']}.npz"
        if not path.exists():
            raise SystemExit(f"{image} features missing: {path} (run scripts/{image}_features.py)")
        z = np.load(path)
        feat = z["feat"].astype(np.float32) * (1.0 / 255.0 if image == "glove" else 1.0)
        if image == "dino":
            feat = dino.change(dino.reduce(feat, *_dino_pca(ml_data_root)), z["ok"])
        mot, mot_ok = on_grid(z["t"], feat, z["ok"], seq.t)
    return Round(
        lab["bout_video_id"],
        kind,
        int(lab["round"]),
        seq,
        target,
        onsets,
        reviewed,
        t0,
        t1,
        has_feints,
        feint_onsets,
        float(lab.get("weight", 1.0)),
        mot,
        mot_ok,
        image,
    )


def with_motion(pose: np.ndarray, mot: np.ndarray | None, mot_ok: np.ndarray | None) -> np.ndarray:
    """Model input per step and fighter: pose features, then (image branch) the motion flag and features."""
    if mot is None or mot_ok is None:
        return pose
    return np.concatenate([pose, mot_ok[..., None].astype(np.float32), mot], axis=-1)


def round_features(rd: Round) -> np.ndarray:
    """Model input [T, 2, F] for every step of a round."""
    return with_motion(features(rd.seq.xy, rd.seq.mask), rd.motion, rd.motion_ok)


_fighters = lru_cache(maxsize=4)(load_fighters)


@lru_cache(maxsize=1)
def _dino_pca(ml_data_root: Path) -> tuple[np.ndarray, np.ndarray]:
    path = ml_data_root / "dino" / "pca.npz"
    if not path.exists():
        raise SystemExit(f"DINOv2 projection missing: {path} (scripts/dino_features.py --fit-pca)")
    z = np.load(path)
    return z["mean"], z["proj"]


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

    def __init__(
        self,
        rounds: list[Round],
        aug: Augment | None,
        pos_share: float = 0.3,
        seed: int = 0,
        window: int = WINDOW,
        lookahead: int = LOOKAHEAD,
    ) -> None:
        self.window = window
        self.lookahead = lookahead
        self.rounds = rounds
        self.aug = aug
        self.rng = np.random.default_rng(seed)
        self.pos_share = pos_share
        self.index = [(r, i) for r, rd in enumerate(rounds) for i in np.flatnonzero(rd.reviewed.any(axis=1))]
        self.pos = [
            (r, i) for (r, i) in self.index if (rounds[r].target[i] * rounds[r].reviewed[i][:, None]).max() > 0.5
        ]

    def batch(self, size: int) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """A batch of inputs [B, window, 2, F], targets [B, 2, 4] and weights [B, 2, 4] (vectorised)."""
        n_pos = int(size * self.pos_share) if self.pos else 0
        picks = [self.pos[j] for j in self.rng.integers(0, len(self.pos), n_pos)] if n_pos else []
        picks += [self.index[j] for j in self.rng.integers(0, len(self.index), size - n_pos)]
        if not hasattr(self, "_big_xy"):
            self._stack()
        r = np.array([p[0] for p in picks])
        i = np.array([p[1] for p in picks])
        row = self._offset[r] + i  # row of the evaluated step in the stacked arrays
        past = self.window - self.lookahead
        idx = row[:, None] + np.arange(-past, self.lookahead + 1)[None, :]  # [B, window + 1]
        xy = self._big_xy[idx]
        mask = self._big_mask[idx]
        tgt = self._big_tgt[row].copy()
        weight = self._big_w[row].copy()
        mot = None
        if self._big_mot is not None and self._big_mok is not None:
            mot = (self._big_mot[idx], self._big_mok[idx])
        if self.aug is not None:
            xy, mask, tgt, mot = _augment_batch(xy, mask, tgt, self.rng, self.aug, past, mot, self.rounds[0].image)
        b, n = xy.shape[:2]
        feat = features(xy.reshape(b * n, 2, 17, 2), mask.reshape(b * n, 2, 17)).reshape(b, n, 2, N_FEAT)
        feat = with_motion(feat, *(mot if mot is not None else (None, None)))
        return feat[:, 1:], tgt.astype(np.float32), weight

    def _stack(self) -> None:
        """All rounds in one array with zero padding around each (for one gather per batch)."""
        front, back = self.window + 1, self.lookahead + 1
        xs, ms, ts, ws, offs, mots, moks = [], [], [], [], [], [], []
        use_motion = all(rd.motion is not None for rd in self.rounds)
        n = 0
        for rd in self.rounds:
            t_len = len(rd.seq.t)
            offs.append(n + front)
            xy = np.zeros((front + t_len + back, 2, 17, 2), np.float32)
            m = np.zeros((front + t_len + back, 2, 17), bool)
            xy[front : front + t_len] = rd.seq.xy
            m[front : front + t_len] = rd.seq.mask
            tg = np.zeros((front + t_len + back, 2, 4), np.float32)
            tg[front : front + t_len] = rd.target
            rev = rd.reviewed.astype(np.float32) * rd.weight
            w = np.stack([rev, rev, rev * rd.has_feints, rev * rd.has_feints], axis=2)
            wp = np.zeros((front + t_len + back, 2, 4), np.float32)
            wp[front : front + t_len] = w
            xs.append(xy)
            ms.append(m)
            ts.append(tg)
            ws.append(wp)
            if use_motion and rd.motion is not None and rd.motion_ok is not None:
                mo = np.zeros((front + t_len + back, 2, rd.motion.shape[-1]), np.float32)
                mk = np.zeros((front + t_len + back, 2), bool)
                mo[front : front + t_len] = rd.motion
                mk[front : front + t_len] = rd.motion_ok
                mots.append(mo)
                moks.append(mk)
            n += front + t_len + back
        self._big_xy = np.concatenate(xs)
        self._big_mask = np.concatenate(ms)
        self._big_tgt = np.concatenate(ts)
        self._big_w = np.concatenate(ws)
        self._offset = np.array(offs)
        self._big_mot = np.concatenate(mots) if use_motion else None
        self._big_mok = np.concatenate(moks) if use_motion else None


def _augment_batch(
    xy: np.ndarray,
    mask: np.ndarray,
    tgt: np.ndarray,
    rng: np.random.Generator,
    a: Augment,
    anchor: int,
    mot: tuple[np.ndarray, np.ndarray] | None = None,
    image: str = "motion",
) -> tuple[np.ndarray, np.ndarray, np.ndarray, tuple[np.ndarray, np.ndarray] | None]:
    """Augment a batch of raw keypoints [B, T, 2, 17, 2] (pixels) and its targets [B, 2, 4]:
    time stretch around the evaluated step `anchor`, mirror with hand swap,
    rotation, scale, perspective squeeze, noise, dropped points and frames.
    The image branch `mot` ([B, T, 2, N], ok [B, T, 2]) follows the same time stretch
    (motion flow per step shrinks when slowed down; glove crops are blended), mirror
    and dropped frames."""
    b, t_len = xy.shape[:2]
    fac = rng.uniform(*a.stretch, size=b)
    src = anchor + (np.arange(t_len)[None, :] - anchor) / fac[:, None]
    inside = (src >= 0) & (src <= t_len - 1)
    src = np.clip(src, 0, t_len - 1)
    i0 = np.floor(src).astype(int)
    i1 = np.clip(i0 + 1, 0, t_len - 1)
    w = (src - i0)[:, :, None, None, None]
    bi = np.arange(b)[:, None]
    w = w.astype(np.float32)
    xy = xy[bi, i0] * (1 - w) + xy[bi, i1] * w
    mask = mask[bi, i0] & mask[bi, i1] & inside[:, :, None, None]
    if mot is not None:
        mw = w[..., 0]  # [B, T, 1, 1]
        mv = mot[0][bi, i0] * (1 - mw) + mot[0][bi, i1] * mw
        if image == "motion":
            mv = mv / fac[:, None, None, None].astype(np.float32)
        mot = (mv.astype(np.float32), mot[1][bi, i0] & mot[1][bi, i1] & inside[:, :, None])
    # Centre per sample.
    cnt = mask.sum(axis=(1, 2, 3))
    c = ((xy * mask[..., None]).sum(axis=(1, 2, 3)) / np.maximum(cnt, 1)[:, None]).astype(np.float32)
    p = xy - c[:, None, None, None, :]
    # Mirror with hand swap.
    mir = rng.random(b) < a.p_mirror
    pm = p[:, :, :, MIRROR].copy()
    pm[..., 0] = -pm[..., 0]
    p = np.where(mir[:, None, None, None, None], pm, p)
    mask = np.where(mir[:, None, None, None], mask[:, :, :, MIRROR], mask)
    tgt = np.where(mir[:, None, None], tgt[:, :, [1, 0, 3, 2]], tgt)
    if mot is not None:
        flip = glove.mirror if image == "glove" else dino.mirror if image == "dino" else mirror
        mot = (np.where(mir[:, None, None, None], flip(mot[0]), mot[0]), mot[1])
    # Rotation, scale, perspective squeeze.
    ang = np.deg2rad(rng.uniform(-a.rot_deg, a.rot_deg, size=b))
    cos, sin = np.cos(ang), np.sin(ang)
    rot = np.stack([np.stack([cos, -sin], 1), np.stack([sin, cos], 1)], 1)  # [B, 2, 2]
    persp = np.zeros((b, 2, 2))
    persp[:, 0, 0] = 1.0 + rng.uniform(-a.perspective, a.perspective, size=b)
    persp[:, 1, 1] = 1.0
    m = ((rot @ persp) * rng.uniform(*a.scale, size=b)[:, None, None]).astype(np.float32)
    mm = m[:, None, None, None]  # [B, 1, 1, 1, 2, 2]
    p = np.stack(
        [p[..., 0] * mm[..., 0, 0] + p[..., 1] * mm[..., 0, 1], p[..., 0] * mm[..., 1, 0] + p[..., 1] * mm[..., 1, 1]],
        axis=-1,
    )
    # Keypoint noise relative to the size of the pose.
    size_px = np.where(mask[..., None], np.abs(p), 0.0).max(axis=(1, 2, 3, 4))
    noise = (a.noise * np.maximum(size_px, 1.0)).astype(np.float32)[:, None, None, None, None]
    p = p + rng.standard_normal(p.shape, dtype=np.float32) * noise
    xy = (p + c[:, None, None, None, :]).astype(np.float32)
    mask = mask & (rng.random(mask.shape) >= a.drop_point)
    # Dropped frames repeat the previous frame.
    keep = rng.random((b, t_len)) >= a.drop_frame
    keep[:, 0] = True
    src_i = np.maximum.accumulate(np.where(keep, np.arange(t_len)[None, :], 0), axis=1)
    xy = xy[bi, src_i]
    mask = mask[bi, src_i]
    if mot is not None:
        mot = (mot[0][bi, src_i], mot[1][bi, src_i])
    return xy, mask, tgt, mot


def all_windows(rd: Round, window: int = WINDOW, lookahead: int = LOOKAHEAD) -> tuple[np.ndarray, np.ndarray]:
    """Windows for every reviewed step of a round (no augmentation), with step indices."""
    feat = round_features(rd)
    idx = np.flatnonzero(rd.reviewed.any(axis=1))
    return np.stack([window_at(feat, int(i), window, lookahead) for i in idx]) if len(idx) else np.zeros(
        (0, window, 2, feat.shape[2]), np.float32
    ), idx
