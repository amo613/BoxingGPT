import numpy as np
import torch

from boxinggpt_ml.data.glove import GLOVE, N_GLOVE, glove_crops, mirror
from boxinggpt_ml.data.strike_dataset import Augment, _augment_batch  # pyright: ignore[reportPrivateUsage]
from boxinggpt_ml.data.strike_features import N_FEAT
from boxinggpt_ml.models.strike_spotter import StrikeSpotter


def test_mirror_swaps_hands_and_flips_each_crop() -> None:
    f = np.random.default_rng(0).random((3, 2, N_GLOVE)).astype(np.float32)
    assert np.allclose(mirror(mirror(f)), f)
    c = f.reshape(3, 2, 2, GLOVE, GLOVE)
    m = mirror(f).reshape(3, 2, 2, GLOVE, GLOVE)
    assert np.allclose(m[:, :, 0], c[:, :, 1, :, ::-1])


def test_crop_sits_beyond_the_wrist_along_the_forearm() -> None:
    gray = np.zeros((400, 400), np.uint8)
    gray[195:205, 255:265] = 255  # glove just beyond the right wrist
    kp = np.full((26, 3), np.nan, np.float32)
    points = {5: (100, 100), 6: (160, 100), 11: (100, 200), 12: (160, 200), 8: (200, 200), 10: (240, 200)}
    for i, (x, y) in points.items():
        kp[i] = (x, y, 0.9)
    crops, found = glove_crops(gray, kp, 1.0)
    left, right = crops.reshape(2, GLOVE, GLOVE)
    assert found and left.max() == 0 and right.max() > 100


def test_augment_keeps_glove_shapes() -> None:
    rng = np.random.default_rng(1)
    b, t = 4, 76
    xy = rng.standard_normal((b, t, 2, 17, 2)).astype(np.float32) * 50 + 200
    mask = np.ones((b, t, 2, 17), bool)
    tgt = np.zeros((b, 2, 4), np.float32)
    mot = (rng.random((b, t, 2, N_GLOVE)).astype(np.float32), np.ones((b, t, 2), bool))
    _, _, _, out = _augment_batch(xy, mask, tgt, rng, Augment(), 45, mot, "glove")
    assert out is not None and out[0].shape == (b, t, 2, N_GLOVE)
    assert out[0].min() >= 0.0 and out[0].max() <= 1.0  # crops are blended, never scaled


def test_model_ignores_glove_crops_without_flag() -> None:
    torch.manual_seed(0)
    m = StrikeSpotter(16, (1, 2), 0.0, fuse=True, glove=GLOVE).eval()
    assert m.n_in == N_FEAT + 1 + N_GLOVE
    x = torch.rand(2, 60, 2, m.n_in)
    x[..., N_FEAT] = 0.0
    y = x.clone()
    y[..., N_FEAT + 1 :] = torch.rand_like(y[..., N_FEAT + 1 :])
    assert m(x).shape == (2, 2, 2)
    assert torch.allclose(m(x), m(y))
