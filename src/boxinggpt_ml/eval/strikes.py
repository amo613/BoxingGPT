"""Event level measures of thrown strikes: peak rule, matching within 0.2 s, count error."""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from boxinggpt_ml.data.fighters import RATE_HZ

BEFORE_STEPS = round(0.2 * RATE_HZ)
AFTER_STEPS = round(0.25 * RATE_HZ)


@dataclass(frozen=True)
class Event:
    t: float
    fighter: int
    hand: int
    peak: float


def extract(probs: np.ndarray, t: np.ndarray, tau: float, valid: np.ndarray | None = None) -> list[Event]:
    """Strike starts: value above `tau` and the highest of the same hand from -0.2 s to +0.25 s.

    `valid` is `[T]` or `[T, 2]` (per fighter); peaks outside it are ignored."""
    out: list[Event] = []
    n = probs.shape[0]
    for g in range(2):
        for h in range(2):
            p = probs[:, g, h]
            for i in np.flatnonzero(p > tau):
                if valid is not None and not (valid[i, g] if valid.ndim == 2 else valid[i]):
                    continue
                a, b = max(0, i - BEFORE_STEPS), min(n, i + AFTER_STEPS + 1)
                if p[i] >= p[a:b].max() and not np.any(p[a:i] == p[i]):
                    out.append(Event(float(t[i]), g, h, float(p[i])))
    return sorted(out, key=lambda e: e.t)


def match(pred: list[Event], true: list[tuple[float, int, int]], tol: float = 0.2) -> tuple[int, int, int, list[bool]]:
    """Greedy matching of predicted and labelled starts (same fighter and hand, within `tol`)."""
    used = [False] * len(true)
    hit: list[bool] = []
    for e in sorted(pred, key=lambda e: -e.peak):
        best, best_d = -1, tol + 1e-9
        for j, (tt, g, h) in enumerate(true):
            d = abs(tt - e.t)
            if not used[j] and g == e.fighter and h == e.hand and d <= best_d:
                best, best_d = j, d
        if best >= 0:
            used[best] = True
        hit.append(best >= 0)
    tp = sum(hit)
    return tp, len(pred) - tp, len(true) - tp, hit


def f1(tp: int, fp: int, fn: int) -> float:
    return 2 * tp / max(2 * tp + fp + fn, 1)


def count_errors(pred: list[Event], true: list[tuple[float, int, int]]) -> list[float]:
    """Relative error of thrown strikes per fighter (both hands)."""
    out = []
    for g in range(2):
        n_true = sum(1 for _, gg, _ in true if gg == g)
        n_pred = sum(1 for e in pred if e.fighter == g)
        out.append(abs(n_pred - n_true) / max(n_true, 1))
    return out
