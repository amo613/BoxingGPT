"""`gong-detector`: YAMNet plus a logistic head on its 521 class scores,
trained on bells near the marked round boundaries (data/labels/rounds).

Weak labels: per boundary the patch with the highest bell score inside the
window around it (start: -6 to +1 s, end: -2.5 to +1 s) is a gong, if that
score stands out; patches farther than 6 s from every boundary are no gong.
Reports leave one video out precision and recall (a detection within 1.5 s of
a boundary window counts), writes the ONNX with the second output `gong`.

uv run python scripts/train_gong.py --yamnet <yamnet.onnx> --out <gong.onnx>
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
import onnx
from onnx import TensorProto, helper, numpy_helper

from boxinggpt_ml.audio.yamnet import BELL_CLASSES, load_audio, log_mel
from boxinggpt_ml.env import ROOT, load_env

HOP_FRAMES = 10  # 0.1 s


def scores_of(vid: str, yamnet: Path, cache: Path, win: list[tuple[float, float]]) -> tuple[np.ndarray, np.ndarray]:
    """YAMNet scores every 0.5 s, and every 0.1 s within 8 s of the boundary windows."""
    import onnxruntime as ort

    from boxinggpt_ml.audio.yamnet import HOP, PATCH, SR

    f = cache / f"{vid}.npz"
    if f.exists():
        z = np.load(f)
        return z["t"], z["s"]
    root = load_env().ml_data_root
    mel = log_mel(load_audio(root / "videos" / vid / "source.mp4"))
    starts = set(range(0, max(1, len(mel) - PATCH + 1), 5 * HOP_FRAMES))
    for a, b in win:
        lo = max(0, int((a - 8.0) * SR / HOP) - PATCH // 2)
        hi = min(len(mel) - PATCH, int((b + 8.0) * SR / HOP))
        starts.update(range(lo - lo % HOP_FRAMES, hi + 1, HOP_FRAMES))
    order = sorted(s for s in starts if 0 <= s <= len(mel) - PATCH)
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 2
    opts.inter_op_num_threads = 1
    opts.add_session_config_entry("session.intra_op.allow_spinning", "0")
    sess = ort.InferenceSession(str(yamnet), opts)
    name = sess.get_inputs()[0].name
    out = np.zeros((len(order), 521), np.float32)
    for k, st in enumerate(order):
        out[k] = np.asarray(sess.run(None, {name: mel[None, None, st : st + PATCH]})[0])[0]
    t = (np.array(order) * HOP + PATCH * HOP / 2) / SR
    cache.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(f, t=t, s=out.astype(np.float16))
    return t, out


def windows(rounds: list[dict[str, float]]) -> list[tuple[float, float]]:
    out = []
    for r in rounds:
        out.append((float(r["start_s"]) - 6.0, float(r["start_s"]) + 1.0))
        out.append((float(r["end_s"]) - 2.5, float(r["end_s"]) + 1.0))
    return out


def fit(x: np.ndarray, y: np.ndarray, w_pos: float, l2: float = 1.0, steps: int = 600) -> tuple[np.ndarray, float]:
    w, b = np.zeros(x.shape[1]), 0.0
    sw = np.where(y > 0, w_pos, 1.0)
    for _ in range(steps):
        p = 1 / (1 + np.exp(-(x @ w + b)))
        g = sw * (p - y)
        w -= 0.5 * (x.T @ g / sw.sum() + l2 * w / len(y))
        b -= 0.5 * float(g.sum() / sw.sum())
    return w, b


def peaks(t: np.ndarray, p: np.ndarray, thr: float, gap_s: float = 2.0) -> list[float]:
    out: list[float] = []
    for i in np.argsort(-p):
        if p[i] < thr:
            break
        if all(abs(t[i] - u) >= gap_s for u in out):
            out.append(float(t[i]))
    return sorted(out)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--yamnet", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--min-bell", type=float, default=-3.0, help="weak positive only if its bell score exceeds this")
    args = ap.parse_args()
    env = load_env()
    cache = env.ml_data_root / "features" / "yamnet"
    bell_idx = list(BELL_CLASSES)
    data = {}
    for f in sorted((ROOT / "data/labels/rounds").glob("*.json")):
        lab = json.loads(f.read_text())
        vid = lab["bout_video_id"]
        win = windows(lab["rounds"])
        t, s = scores_of(vid, args.yamnet, cache, win)
        s = s.astype(np.float32)
        bell = s[:, bell_idx].max(axis=1)
        pos = []
        for a, b in win:
            m = np.flatnonzero((t >= a) & (t <= b))
            if len(m) and bell[m].max() > args.min_bell:
                pos.append(int(m[np.argmax(bell[m])]))
        far = np.ones(len(t), bool)
        for a, b in win:
            far &= (t < a - 5.0) | (t > b + 5.0)
        data[vid] = (t, s, np.array(pos, int), np.flatnonzero(far), win)
        print(f"{vid[:8]}: {len(win)} boundaries, {len(pos)} weak gongs", flush=True)

    def xy(vids: list[str], rng: np.random.Generator) -> tuple[np.ndarray, np.ndarray]:
        xs, ys = [], []
        for v in vids:
            _, s, pos, far, _ = data[v]
            neg = rng.choice(far, min(len(far), 3000), replace=False)
            xs += [s[pos], s[neg]]
            ys += [np.ones(len(pos)), np.zeros(len(neg))]
        x = np.concatenate(xs)
        return x / 10.0, np.concatenate(ys)

    rng = np.random.default_rng(0)
    vids = sorted(data)
    tp = fp = fn = 0
    for v in vids:
        x, y = xy([u for u in vids if u != v], rng)
        w, b = fit(x, y, w_pos=float((y == 0).sum() / max((y == 1).sum(), 1)) ** 0.5)
        t, s, _, _, win = data[v]
        p = 1 / (1 + np.exp(-(s / 10.0 @ w + b)))
        det = peaks(t, p, 0.5)
        hit_w = [any(a - 1.5 <= d <= b + 1.5 for d in det) for a, b in win]
        ok_d = [any(a - 1.5 <= d <= b + 1.5 for a, b in win) for d in det]
        tp += sum(ok_d)
        fp += len(det) - sum(ok_d)
        fn += len(win) - sum(hit_w)
        print(f"  {v[:8]}: windows {len(win)} found {sum(hit_w)}, detections {len(det)} false {len(det) - sum(ok_d)}")
    prec, rec = tp / max(tp + fp, 1), (sum(len(data[v][4]) for v in vids) - fn) / sum(len(data[v][4]) for v in vids)
    print(json.dumps({"lovo_precision": prec, "lovo_window_recall": rec}))
    x, y = xy(vids, rng)
    w, b = fit(x, y, w_pos=float((y == 0).sum() / max((y == 1).sum(), 1)) ** 0.5)
    model = onnx.load(str(args.yamnet))
    g = model.graph
    scores = g.output[0].name
    g.initializer.extend(
        [
            numpy_helper.from_array((w / 10.0).astype(np.float32)[:, None], "gong_w"),
            numpy_helper.from_array(np.array([b], np.float32), "gong_b"),
            numpy_helper.from_array(np.array([1], np.int64), "gong_shape"),
        ]
    )
    g.node.extend(
        [
            helper.make_node("MatMul", [scores, "gong_w"], ["gong_mm"]),
            helper.make_node("Add", ["gong_mm", "gong_b"], ["gong_logit"]),
            helper.make_node("Sigmoid", ["gong_logit"], ["gong_p"]),
            helper.make_node("Reshape", ["gong_p", "gong_shape"], ["gong"]),
        ]
    )
    g.output.append(helper.make_tensor_value_info("gong", TensorProto.FLOAT, [1]))
    onnx.checker.check_model(model)
    onnx.save(model, str(args.out))
    print(f"written {args.out}")


if __name__ == "__main__":
    main()
