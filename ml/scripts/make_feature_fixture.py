"""Write the parity fixture of the strike features for the Rust test
(`backend/crates/domain/testdata/strike_features.npz`)."""

from __future__ import annotations

import numpy as np

from boxinggpt_ml.data.strike_features import features
from boxinggpt_ml.env import ROOT


def main() -> None:
    rng = np.random.default_rng(3)
    t_len = 90
    base = rng.uniform(-60, 60, (2, 17, 2)).astype(np.float32)
    base[:, 11] = [[-12, 20], [-12, 20]]
    base[:, 12] = [[12, 20], [12, 20]]
    base[:, 5] = [[-20, -40], [-20, -40]]
    base[:, 6] = [[20, -40], [20, -40]]
    xy = np.zeros((t_len, 2, 17, 2), np.float32)
    for i in range(t_len):
        xy[i, 0] = base[0] + [400 + 2 * i, 300] + rng.normal(0, 3, (17, 2))
        xy[i, 1] = base[1] + [600 - i, 310] + rng.normal(0, 3, (17, 2))
    mask = rng.random((t_len, 2, 17)) > 0.15
    mask[40:45, 1] = False  # opponent missing for a while
    mask[60, 0, 11] = False  # hips missing: shoulder frame
    xy = np.where(mask[..., None], xy, 0.0).astype(np.float32)
    feat = features(xy, mask)
    out = ROOT.parent / "backend" / "crates" / "domain" / "testdata" / "strike_features.npz"
    out.parent.mkdir(parents=True, exist_ok=True)
    np.savez(out, xy=xy, mask=mask.astype(np.uint8), feat=feat)
    print(out)


if __name__ == "__main__":
    main()
