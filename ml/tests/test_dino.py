import numpy as np

from boxinggpt_ml.data.dino import DIM, EMB, N_DINO, SIZE, change, fighter_crop, fit_pca, mirror, reduce


def test_mirror_swaps_crop_and_mirror_image() -> None:
    f = np.arange(3 * 2 * EMB, dtype=np.float32).reshape(3, 2 * EMB)
    m = mirror(f)
    assert np.array_equal(m[:, :EMB], f[:, EMB:])
    assert np.array_equal(mirror(m), f)


def test_reduce_commutes_with_mirror() -> None:
    rng = np.random.default_rng(0)
    mean, proj = fit_pca(rng.normal(size=(200, EMB)).astype(np.float32))
    f = rng.normal(size=(5, 2 * EMB)).astype(np.float32)
    r = reduce(f, mean, proj)
    assert r.shape == (5, N_DINO) and proj.shape == (EMB, DIM)
    assert np.allclose(reduce(mirror(f), mean, proj), mirror(r), atol=1e-4)


def test_crop_shape_and_padding_at_the_frame_edge() -> None:
    frame = np.full((100, 200, 3), 255, np.uint8)
    crop = fighter_crop(frame, np.array([-20.0, 10.0, 40.0, 80.0]), 1.0)
    assert crop is not None and crop.shape == (3, SIZE, SIZE)
    # The left part lies outside the frame: black border, the right part white.
    assert crop[0, SIZE // 2, 0] < crop[0, SIZE // 2, -1]


def test_missing_box_gives_no_crop() -> None:
    frame = np.zeros((100, 200, 3), np.uint8)
    assert fighter_crop(frame, np.array([np.nan, 0.0, 10.0, 10.0]), 1.0) is None


def test_change_drops_the_steady_look() -> None:
    feat = np.full((40, 2, 4), 3.0, np.float32)
    feat[20, 0] += 1.0
    ok = np.ones((40, 2), bool)
    ok[5, 1] = False
    out = change(feat, ok, half=2)
    assert np.allclose(out[0], 0.0) and out[20, 0, 0] > 0.7 and out[5, 1, 0] == 0.0
