"""Compare person appearance embeddings on the identity checks (group checks).

For every labelled person box (`P1`, `P2`, `R`, `O` from `checks.jsonl`) it
computes an embedding per backend and measures, per video:
- `p1p2_acc`: the two boxers told apart by the nearest leave one out centroid,
- `intruder_auc`: boxers against referee and other people by the distance to
  the nearer boxer centroid,
- `pair_auc`: same person against different person over all box pairs.

uv run python scripts/reid_eval.py --backends hsv onnx:<model.onnx>:256x128[:imagenet|raw|half] dinov2_s
"""

from __future__ import annotations

import argparse
import json
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import cv2
import numpy as np

from boxinggpt_ml.env import load_env

IMAGENET_MEAN = np.array([0.485, 0.456, 0.406], np.float32)
IMAGENET_STD = np.array([0.229, 0.224, 0.225], np.float32)


@dataclass
class Box:
    video: str
    label: str
    crop: np.ndarray  # RGB
    app: np.ndarray  # [3, 72] HSV histograms of the analysis (0 when missing)


def load_boxes(root: Path) -> list[Box]:
    out: list[Box] = []
    for d in sorted((root / "review").glob("*/identity")):
        checks = d / "checks.jsonl"
        if not checks.exists():
            continue
        meta = json.loads((d / "items.json").read_text())
        vid = meta["bout_video_id"]
        run = json.loads((root / "runs_window_backup" / vid / "run.json").read_text())
        pose = np.load(root / "analysis" / run["stages"]["pose"]["key"] / "pose.npz")
        frames = json.loads((root / "analysis" / run["stages"]["detect"]["key"] / "frames.json").read_text())
        items = {it["id"]: it for it in meta["items"]}
        cap = cv2.VideoCapture(str(root / "videos" / vid / "source.mp4"))
        for line in checks.read_text().splitlines():
            if not line.strip():
                continue
            c = json.loads(line)
            it = items[c["id"]]
            cap.set(cv2.CAP_PROP_POS_FRAMES, int(frames["index"][it["frame"]]))
            ok, img = cap.read()
            if not ok:
                continue
            for p in it["persons"]:
                lab = c["boxes"].get(str(p["n"]))
                if lab not in ("P1", "P2", "R", "O"):
                    continue
                x, y, w, h = p["bbox"]
                x0, y0 = max(0, int(x)), max(0, int(y))
                x1, y1 = min(img.shape[1], int(x + w)), min(img.shape[0], int(y + h))
                if x1 - x0 < 8 or y1 - y0 < 16:
                    continue
                crop = cv2.cvtColor(img[y0:y1, x0:x1], cv2.COLOR_BGR2RGB)
                out.append(Box(vid, lab, crop, np.nan_to_num(pose["app"][p["pose"]])))
        cap.release()
    return out


def hsv_dist(a: np.ndarray, b: np.ndarray) -> float:
    ds = []
    for r in range(3):
        if a[r].sum() > 0 and b[r].sum() > 0:
            bc = float(np.sqrt(a[r] / a[r].sum() * b[r] / b[r].sum()).sum())
            ds.append(np.sqrt(max(0.0, 1.0 - min(bc, 1.0))))
    return float(np.mean(ds)) if ds else 0.5


def prep(crop: np.ndarray, h: int, w: int, norm: str = "imagenet") -> np.ndarray:
    x = cv2.resize(crop, (w, h), interpolation=cv2.INTER_AREA).astype(np.float32) / 255.0
    if norm == "imagenet":
        x = (x - IMAGENET_MEAN) / IMAGENET_STD
    elif norm == "half":
        x = (x - 0.5) / 0.5
    return x.transpose(2, 0, 1)


def onnx_backend(spec: str) -> Callable[[list[np.ndarray]], np.ndarray]:
    import onnxruntime as ort

    parts = spec.split(":")
    path, size = parts[0], parts[1]
    norm = parts[2] if len(parts) > 2 else "imagenet"
    h, w = (int(v) for v in size.split("x"))
    sess = ort.InferenceSession(path)
    name = sess.get_inputs()[0].name
    fixed = sess.get_inputs()[0].shape[0]

    def run(crops: list[np.ndarray]) -> np.ndarray:
        outs = []
        step = fixed if isinstance(fixed, int) else 64
        for s in range(0, len(crops), step):
            part = [prep(c, h, w, norm) for c in crops[s : s + step]]
            n = len(part)
            while isinstance(fixed, int) and len(part) < fixed:
                part.append(part[-1])
            o = np.asarray(sess.run(None, {name: np.stack(part)})[0])[:n]
            if o.ndim == 3:  # tokens: class token plus mean of the patch tokens
                o = np.concatenate([o[:, 0], o[:, 1:].mean(1)], axis=1)
            outs.append(o.reshape(n, -1))
        return np.concatenate(outs)

    return run


def dinov2_backend(size: str) -> Callable[[list[np.ndarray]], np.ndarray]:
    import torch

    model: Any = torch.hub.load("facebookresearch/dinov2", f"dinov2_vit{size}14")
    model.eval()

    def run(crops: list[np.ndarray]) -> np.ndarray:
        outs = []
        with torch.no_grad():
            for s in range(0, len(crops), 64):
                x = torch.from_numpy(np.stack([prep(c, 224, 112) for c in crops[s : s + 64]]))
                f = model.forward_features(x)
                outs.append(torch.cat([f["x_norm_clstoken"], f["x_norm_patchtokens"].mean(1)], 1).numpy())
        return np.concatenate(outs)

    return run


def auc(pos: np.ndarray, neg: np.ndarray) -> float:
    """Probability that a positive scores lower (closer) than a negative."""
    if len(pos) == 0 or len(neg) == 0:
        return float("nan")
    allv = np.concatenate([pos, neg])
    ranks = allv.argsort().argsort().astype(float)
    r_pos = ranks[: len(pos)].sum()
    return float(1.0 - (r_pos - len(pos) * (len(pos) - 1) / 2) / (len(pos) * len(neg)))


def evaluate(boxes: list[Box], dist: np.ndarray) -> dict[str, dict[str, float]]:
    out: dict[str, dict[str, float]] = {}
    for vid in sorted({b.video for b in boxes}):
        idx = [i for i, b in enumerate(boxes) if b.video == vid]
        labels = np.array([boxes[i].label for i in idx])
        d = dist[np.ix_(idx, idx)]
        fighters = np.flatnonzero(np.isin(labels, ["P1", "P2"]))
        intruders = np.flatnonzero(np.isin(labels, ["R", "O"]))
        correct, near_f, near_i = 0, [], []
        for i in range(len(idx)):
            cents: dict[str, float] = {}
            for p in ("P1", "P2"):
                members = [j for j in np.flatnonzero(labels == p) if j != i]
                cents[p] = float(d[i, members].mean()) if members else np.inf
            if labels[i] in ("P1", "P2"):
                correct += int(min(cents.items(), key=lambda kv: kv[1])[0] == labels[i])
                near_f.append(min(cents.values()))
            else:
                near_i.append(min(cents.values()))
        same, diff = [], []
        for a in range(len(idx)):
            for b in range(a + 1, len(idx)):
                if labels[a] in ("P1", "P2") or labels[b] in ("P1", "P2"):
                    (same if labels[a] == labels[b] and labels[a] in ("P1", "P2") else diff).append(d[a, b])
        out[vid] = {
            "boxes": float(len(idx)),
            "p1p2_acc": correct / max(len(fighters), 1),
            "intruder_auc": auc(np.array(near_f), np.array(near_i)) if len(intruders) else float("nan"),
            "pair_auc": auc(np.array(same), np.array(diff)),
        }
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--backends", nargs="+", default=["hsv"])
    args = ap.parse_args()
    env = load_env()
    boxes = load_boxes(env.ml_data_root)
    print(f"{len(boxes)} boxes from {len({b.video for b in boxes})} videos", flush=True)
    for spec in args.backends:
        if spec == "hsv":
            n = len(boxes)
            dist = np.zeros((n, n), np.float32)
            for a in range(n):
                for b in range(a + 1, n):
                    if boxes[a].video == boxes[b].video:
                        dist[a, b] = dist[b, a] = hsv_dist(boxes[a].app, boxes[b].app)
        else:
            fn = dinov2_backend(spec.split("_")[1]) if spec.startswith("dinov2") else onnx_backend(spec[5:])
            emb = fn([b.crop for b in boxes])
            emb = emb / np.maximum(np.linalg.norm(emb, axis=1, keepdims=True), 1e-9)
            dist = 1.0 - emb @ emb.T
        res = evaluate(boxes, dist)
        keys = ["p1p2_acc", "intruder_auc", "pair_auc"]
        mean = {k: float(np.nanmean([r[k] for r in res.values()])) for k in keys}
        worst = {k: float(np.nanmin([r[k] for r in res.values()])) for k in keys}
        print(f"{spec}: mean {json.dumps({k: round(v, 3) for k, v in mean.items()})}", flush=True)
        print(f"{' ' * len(spec)}  worst {json.dumps({k: round(v, 3) for k, v in worst.items()})}", flush=True)
        for vid, r in res.items():
            print(f"    {vid[:8]} " + " ".join(f"{k}={r[k]:.3f}" for k in ["boxes", *keys]))


if __name__ == "__main__":
    main()
