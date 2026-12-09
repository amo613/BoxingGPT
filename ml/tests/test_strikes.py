import numpy as np

from boxinggpt_ml.data.strike_features import N_FEAT, WINDOW, features, window_at
from boxinggpt_ml.eval.strikes import Event, count_errors, extract, f1, match


def _pose_seq(t_len: int) -> tuple[np.ndarray, np.ndarray]:
    xy = np.zeros((t_len, 2, 17, 2), np.float32)
    base = np.array(
        [
            [0, -60],
            [5, -65],
            [-5, -65],
            [10, -62],
            [-10, -62],
            [20, -40],
            [-20, -40],
            [30, -20],
            [-30, -20],
            [35, 0],
            [-35, 0],
            [12, 20],
            [-12, 20],
            [12, 60],
            [-12, 60],
            [12, 100],
            [-12, 100],
        ],
        np.float32,
    )
    xy[:, 0] = base + np.array([100, 200])
    xy[:, 1] = base + np.array([300, 200])
    return xy, np.ones((t_len, 2, 17), bool)


def test_feature_shape_and_normalisation() -> None:
    xy, mask = _pose_seq(80)
    feat = features(xy, mask)
    assert feat.shape == (80, 2, N_FEAT)
    # Hips at +-12, shoulders at +-20 around the same x: hip centre is the origin.
    assert abs(feat[5, 0, 2 * 11] - 12 / 60) < 1e-5
    assert feat[5, 0, 59] == 1.0
    assert window_at(feat, 10).shape == (WINDOW, 2, N_FEAT)


def test_missing_fighter_gives_zeros() -> None:
    xy, mask = _pose_seq(10)
    mask[:, 1] = False
    feat = features(xy, mask)
    assert np.all(feat[:, 1] == 0)
    assert np.all(feat[:, 0, 59] == 0)


def test_peak_rule_and_matching() -> None:
    t = np.arange(90) / 30.0
    probs = np.zeros((90, 2, 2), np.float32)
    probs[30, 0, 0] = 0.9
    probs[33, 0, 0] = 0.7  # within 0.25 s after a higher value: no second strike
    probs[60, 1, 1] = 0.8
    ev = extract(probs, t, 0.5)
    assert [(round(e.t, 2), e.fighter, e.hand) for e in ev] == [(1.0, 0, 0), (2.0, 1, 1)]
    tp, fp, fn, _ = match(ev, [(1.05, 0, 0), (2.5, 1, 1)])
    assert (tp, fp, fn) == (1, 1, 1)
    assert f1(1, 1, 1) == 0.5
    assert count_errors([Event(1.0, 0, 0, 0.9)], [(1.0, 0, 0), (1.5, 0, 1)]) == [0.5, 0.0]


def test_stretch_keeps_the_evaluated_step() -> None:
    from boxinggpt_ml.data.strike_dataset import stretch_time
    from boxinggpt_ml.data.strike_features import LOOKAHEAD, WINDOW

    n = WINDOW + 1
    xy = np.zeros((n, 2, 17, 2), np.float32)
    xy[:, 0, 0, 0] = np.arange(n)
    mask = np.ones((n, 2, 17), bool)
    anchor = WINDOW - LOOKAHEAD
    for factor in (0.8, 1.25):
        out, m = stretch_time(xy, mask, factor, anchor)
        assert out[anchor, 0, 0, 0] == anchor
        assert m[anchor].all()
