import numpy as np
import torch

from boxinggpt_ml.data.motion import CROP, GRID, N_MOTION, crop, flow_features, mirror, on_grid
from boxinggpt_ml.data.strike_dataset import Augment, _augment_batch  # pyright: ignore[reportPrivateUsage]
from boxinggpt_ml.data.strike_features import N_FEAT
from boxinggpt_ml.models.strike_spotter import StrikeSpotter


def test_mirror_twice_is_identity_and_flips_dx() -> None:
    f = np.random.default_rng(0).standard_normal((3, 2, N_MOTION)).astype(np.float32)
    assert np.allclose(mirror(mirror(f)), f)
    m = mirror(f)
    # cell (row 0, col 0) dx moves to (row 0, col GRID - 1) with the opposite sign
    assert np.isclose(m[0, 0, 2 * (GRID - 1)], -f[0, 0, 0])
    assert np.isclose(m[0, 0, 2 * (GRID - 1) + 1], f[0, 0, 1])


def test_flow_sees_a_moving_bar_on_the_right_side() -> None:
    a = np.zeros((CROP, CROP), np.uint8)
    b = np.zeros((CROP, CROP), np.uint8)
    a[30:36, 40:50] = 255
    b[30:36, 44:54] = 255  # moved 4 px to the right
    feat = flow_features(a, b, 1.0)
    dx = feat[: 2 * GRID * GRID : 2].reshape(GRID, GRID)
    assert dx[:, 2:].max() > dx[:, :2].max()


def test_crop_outside_the_frame_is_black() -> None:
    img = np.full((100, 100), 200, np.uint8)
    c = crop(img, (0.0, 0.0, 50.0))
    assert c.shape == (CROP, CROP)
    assert c[0, 0] == 0 and c[-1, -1] == 200


def test_on_grid_maps_nearest_within_half_a_step() -> None:
    t = np.array([0.0, 1 / 30, 2 / 30, 1.0])
    feat = np.arange(4, dtype=np.float32)[:, None, None] * np.ones((4, 2, N_MOTION), np.float32)
    ok = np.ones((4, 2), bool)
    grid = np.array([0.001, 2 / 30, 0.5])
    out, good = on_grid(t, feat, ok, grid)
    assert good[:2].all() and not good[2].any()
    assert out[1, 0, 0] == 2.0 and out[2].sum() == 0


def test_augment_keeps_motion_shapes() -> None:
    rng = np.random.default_rng(1)
    b, t = 4, 76
    xy = rng.standard_normal((b, t, 2, 17, 2)).astype(np.float32) * 50 + 200
    mask = np.ones((b, t, 2, 17), bool)
    tgt = np.zeros((b, 2, 4), np.float32)
    mot = (rng.standard_normal((b, t, 2, N_MOTION)).astype(np.float32), np.ones((b, t, 2), bool))
    _, _, _, out = _augment_batch(xy, mask, tgt, rng, Augment(), 45, mot)
    assert out is not None and out[0].shape == (b, t, 2, N_MOTION) and out[1].shape == (b, t, 2)


def test_model_ignores_motion_without_flag() -> None:
    torch.manual_seed(0)
    m = StrikeSpotter(16, (1, 2), 0.0, fuse=True, motion=N_MOTION).eval()
    x = torch.randn(2, 60, 2, N_FEAT + 1 + N_MOTION)
    x[..., N_FEAT] = 0.0  # flag off
    y = x.clone()
    y[..., N_FEAT + 1 :] = torch.randn_like(y[..., N_FEAT + 1 :])
    assert m(x).shape == (2, 2, 2)
    assert torch.allclose(m(x), m(y))
