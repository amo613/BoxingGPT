"""Add a boxer head to the `person-reid` graph: logistic regression on the
L2 normalised embedding, trained on the identity checks (P1/P2 = boxer, R/O =
not a boxer). Prints the leave one video out accuracy, writes the ONNX with the
second output `boxer` [batch] (probability).

uv run python scripts/build_reid_role.py --onnx <reid.onnx> --size 256x128 --norm half --out <reid_role.onnx>
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np
import onnx
from onnx import TensorProto, helper, numpy_helper

sys.path.insert(0, str(Path(__file__).parent))
from reid_eval import load_boxes, onnx_backend

from boxinggpt_ml.env import load_env

SCALE = 10.0  # inputs of the regression: normalised embedding times this


def fit(x: np.ndarray, y: np.ndarray, l2: float = 1.0, steps: int = 800) -> tuple[np.ndarray, float]:
    w, b = np.zeros(x.shape[1]), 0.0
    for _ in range(steps):
        p = 1 / (1 + np.exp(-(x @ w + b)))
        w -= 2.0 * (x.T @ (p - y) / len(y) + l2 * w / len(y))
        b -= 2.0 * float((p - y).mean())
    return w, b


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--onnx", type=Path, required=True)
    ap.add_argument("--size", default="256x128")
    ap.add_argument("--norm", default="half")
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    env = load_env()
    boxes = load_boxes(env.ml_data_root)
    emb = onnx_backend(f"{args.onnx}:{args.size}:{args.norm}")([b.crop for b in boxes])
    x = emb / np.linalg.norm(emb, axis=1, keepdims=True) * SCALE
    y = np.array([b.label in ("P1", "P2") for b in boxes], float)
    vids = np.array([b.video for b in boxes])
    prob = np.zeros(len(y))
    for v in np.unique(vids):
        held = vids == v
        w, b = fit(x[~held], y[~held])
        prob[held] = 1 / (1 + np.exp(-(x[held] @ w + b)))
    acc = float(((prob > 0.5) == y).mean())
    worst = min(float(((prob[vids == v] > 0.5) == y[vids == v]).mean()) for v in np.unique(vids))
    w, b = fit(x, y)
    model = onnx.load(str(args.onnx))
    g = model.graph
    emb_name = g.output[0].name
    batch = g.output[0].type.tensor_type.shape.dim[0].dim_value
    g.initializer.extend(
        [
            numpy_helper.from_array((w * SCALE).astype(np.float32)[:, None], "boxer_w"),
            numpy_helper.from_array(np.array([b], np.float32), "boxer_b"),
            numpy_helper.from_array(np.array([batch], np.int64), "boxer_shape"),
        ]
    )
    g.node.extend(
        [
            helper.make_node("LpNormalization", [emb_name], ["boxer_n"], axis=1, p=2),
            helper.make_node("MatMul", ["boxer_n", "boxer_w"], ["boxer_mm"]),
            helper.make_node("Add", ["boxer_mm", "boxer_b"], ["boxer_logit"]),
            helper.make_node("Sigmoid", ["boxer_logit"], ["boxer_p"]),
            helper.make_node("Reshape", ["boxer_p", "boxer_shape"], ["boxer"]),
        ]
    )
    g.output.append(helper.make_tensor_value_info("boxer", TensorProto.FLOAT, [batch]))
    onnx.checker.check_model(model)
    onnx.save(model, str(args.out))
    print(json.dumps({"boxes": len(y), "videos": len(np.unique(vids)), "lovo_acc": acc, "lovo_worst_video": worst}))


if __name__ == "__main__":
    main()
