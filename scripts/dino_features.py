"""DINOv2 image features (`boxinggpt_ml.data.dino`) for every round of a dataset list.

Stored per round as `<ML_DATA_ROOT>/dino/<video>/r<round>.npz`: `t` [S] (time of the
source frame), `feat` [S, 2, N_DINO] float16, `ok` [S, 2]; one entry per 30 Hz step
from 3 s before the round to 3 s after. Existing files are kept. One process, the
model runs on CoreML (about 330 crops per second on the M5 Pro).

    uv run python scripts/dino_features.py --dataset data/datasets/strike_v5.json \
        --model ~/BoxingGPT-data/downloads/dinov2s/dinov2s_b32_224.onnx
    uv run python scripts/dino_features.py --dataset data/datasets/strike_v5.json --fit-pca

`--fit-pca` fits the projection of `boxinggpt_ml.data.dino` on the train rounds only
(every 5th step, crops and mirror images) and writes `<ML_DATA_ROOT>/dino/pca.npz`.
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import cv2
import numpy as np
import onnxruntime as ort

from boxinggpt_ml.data.dino import EMB, embed, fighter_crop, fit_pca
from boxinggpt_ml.data.fighters import RATE_HZ, load_fighters
from boxinggpt_ml.env import ROOT, load_env

MARGIN_S = 3.0
BATCH = 32


class Embedder:
    """DINOv2 with a fixed batch: collects crops, runs full batches, returns features per slot."""

    def __init__(self, model: Path) -> None:
        providers: list[str | tuple[str, dict[str, str]]] = [
            ("CoreMLExecutionProvider", {"MLComputeUnits": "ALL", "ModelFormat": "MLProgram"}),
            "CPUExecutionProvider",
        ]
        self.sess = ort.InferenceSession(str(model), providers=providers)
        self.crops: list[np.ndarray] = []
        self.slots: list[tuple[int, int, int]] = []

    def add(self, crop: np.ndarray, slot: tuple[int, int, int], out: np.ndarray) -> None:
        self.crops.append(crop)
        self.slots.append(slot)
        if len(self.crops) == BATCH:
            self.flush(out)

    def flush(self, out: np.ndarray) -> None:
        if not self.crops:
            return
        n = len(self.crops)
        x = np.zeros((BATCH, *self.crops[0].shape), np.float32)
        x[:n] = np.stack(self.crops)
        hidden = np.asarray(self.sess.run(None, {"pixel_values": x})[0])[:n]
        for (row, g, half), e in zip(self.slots, embed(hidden), strict=True):
            out[row, g, half * e.shape[0] : (half + 1) * e.shape[0]] = e
        self.crops, self.slots = [], []


def one(label_path: Path, emb: Embedder) -> str:
    env = load_env()
    lab = json.loads(label_path.read_text())
    vid, rnd = str(lab["bout_video_id"]), int(lab["round"])
    out = env.ml_data_root / "dino" / vid / f"r{rnd}.npz"
    if out.exists():
        return f"{vid[:8]} r{rnd}: exists"
    started = time.time()
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    grid = np.arange(float(lab["t_start_s"]) - MARGIN_S, float(lab["t_end_s"]) + MARGIN_S, 1.0 / RATE_HZ)
    j = np.clip(np.searchsorted(f.t, grid), 1, len(f.t) - 1)
    rows = np.unique(np.where(np.abs(f.t[j - 1] - grid) <= np.abs(f.t[j] - grid), j - 1, j))
    by_frame = {int(f.frame_index[r]): int(r) for r in rows}
    first, last = min(by_frame), max(by_frame)
    cap = cv2.VideoCapture(str(env.ml_data_root / "videos" / vid / "source.mp4"))
    k = cap.get(cv2.CAP_PROP_FRAME_HEIGHT) / f.size[1]
    feat = np.zeros((len(rows), 2, 2 * EMB), np.float32)
    ok = np.zeros((len(rows), 2), bool)
    slot = {int(r): n for n, r in enumerate(rows)}
    pos = first
    cap.set(cv2.CAP_PROP_POS_FRAMES, pos)
    while pos <= last:
        good, frame = cap.read()
        if not good:
            break
        r = by_frame.get(pos)
        if r is not None:
            for g in range(2):
                if np.isnan(f.kpt[r, g, 0, 0]):
                    continue
                crop = fighter_crop(frame, f.bbox[r, g], k)
                if crop is None:
                    continue
                ok[slot[r], g] = True
                emb.add(crop, (slot[r], g, 0), feat)
                emb.add(np.ascontiguousarray(crop[:, :, ::-1]), (slot[r], g, 1), feat)
        pos += 1
    emb.flush(feat)
    cap.release()
    out.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(out, t=f.t[rows], feat=feat.astype(np.float16), ok=ok)
    return f"{vid[:8]} r{rnd}: {len(rows)} steps, ok {ok.mean():.2f}, {time.time() - started:.0f} s"


def pca(ds: dict[str, list[dict[str, str]]]) -> str:
    env = load_env()
    parts = []
    for e in ds["rounds"]:
        if e["split"] != "train":
            continue
        z = np.load(env.ml_data_root / "dino" / e["video_id"] / f"r{e['round']}.npz")
        f = z["feat"][::5][z["ok"][::5]].astype(np.float32)
        parts += [f[:, :EMB], f[:, EMB:]]
    mean, proj = fit_pca(np.concatenate(parts))
    out = env.ml_data_root / "dino" / "pca.npz"
    np.savez(out, mean=mean, proj=proj)
    return f"pca from {sum(len(p) for p in parts)} crops: {out}"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, required=True)
    ap.add_argument("--model", type=Path, help="DINOv2 small ONNX with input [32, 3, 224, 224]")
    ap.add_argument("--fit-pca", action="store_true", help="fit the projection on the train rounds")
    args = ap.parse_args()
    ds = json.loads((ROOT / args.dataset).read_text())
    if args.fit_pca:
        print(pca(ds))
        return
    if args.model is None:
        raise SystemExit("--model is required to compute features")
    emb = Embedder(args.model.expanduser())
    # Test rounds first, so a first check is possible early.
    for e in sorted(ds["rounds"], key=lambda e: e["split"] != "test"):
        print(one(ROOT / e["labels"], emb), flush=True)


if __name__ == "__main__":
    main()
