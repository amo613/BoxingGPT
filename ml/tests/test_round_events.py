"""Third person values and event spans: the same cases as `domain::round_events` tests in the backend."""

import numpy as np
import torch

from boxinggpt_ml.data.third_person import N_THIRD, third_person
from boxinggpt_ml.train.round_events import ALONG, N_IN, PRESENT, spans, swap_fighters

A = [0.0, 0.0, 100.0, 200.0]
B = [400.0, 0.0, 100.0, 200.0]
REFEREE = [200.0, 0.0, 100.0, 200.0]
FAR = [5000.0, 0.0, 100.0, 200.0]


def test_third_person_between_the_fighters() -> None:
    v = third_person(np.array([A, B], np.float32), np.array([FAR, REFEREE], np.float32))
    np.testing.assert_allclose(v, [1.0, 0.5, 0.0, 1.0, 0.0, 1 / 3], atol=1e-6)
    missing = np.array([A, [np.nan] * 4], np.float32)
    assert not third_person(missing, np.array([REFEREE], np.float32)).any()
    assert not third_person(np.array([A, B], np.float32), np.array([FAR], np.float32)).any()
    assert len(v) == N_THIRD


def test_spans_median_removes_single_spikes() -> None:
    p = np.zeros(30, np.float32)
    p[3] = 0.9
    p[10:16] = 0.8
    assert spans(p, np.arange(30) * 0.1, (0.5, 0.3, 0.3)) == [(1.0, 1.5)]


def test_spans_median_gap_and_minimum() -> None:
    t = np.arange(40) * 0.1
    p = np.zeros(40, np.float32)
    p[list(range(5, 10)) + list(range(14, 19)) + list(range(30, 33))] = 0.9
    assert len(spans(p, t, (0.5, 0.3, 0.3))) == 2
    s = spans(p, t, (0.5, 0.3, 0.6))
    assert len(s) == 1
    assert abs(s[0][0] - 0.5) < 1e-9 and abs(s[0][1] - 1.8) < 1e-9


def test_swap_twice_is_identity_and_mirrors_along() -> None:
    x = torch.rand(1, 5, N_IN)
    x[..., PRESENT] = 1.0
    assert torch.allclose(swap_fighters(swap_fighters(x)), x)
    assert torch.allclose(swap_fighters(x)[..., ALONG], 1.0 - x[..., ALONG])


def test_lead_flags_match_the_worker() -> None:
    """Same cases as `domain::strike_features::lead_flags` in the backend."""
    from types import SimpleNamespace

    from boxinggpt_ml.train.strike_attributes import lead_flags

    def flags(stance: int, hand: int) -> list[float]:
        rd = SimpleNamespace(seq=SimpleNamespace(stance=np.array([[stance, stance]])))
        p = SimpleNamespace(rd=0, step=0, fighter=0, hand=hand)
        return lead_flags([rd], [p])[0].tolist()  # type: ignore[list-item]

    assert flags(0, 0) == [1.0, 1.0]
    assert flags(0, 1) == [0.0, 1.0]
    assert flags(1, 1) == [1.0, 1.0]
    assert flags(-1, 0) == [0.0, 0.0]
