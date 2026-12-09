"""Import a pretrained ONNX model (person-detector, pose, shot-boundary) as a
registered MLflow model version with model.json and golden.npz, ready for
`publish_model.py`.

Example:
    uv run python scripts/import_base_model.py --name pose --onnx path/to/end2end.onnx \
        --preprocessing '{"image_size": [256, 192], "mean": [...], "std": [...]}' --source URL
"""

from __future__ import annotations

import argparse
import json
import shutil
import tempfile
from pathlib import Path

import mlflow
import numpy as np

from boxinggpt_ml.env import load_env
from boxinggpt_ml.export.manifest import build_manifest, run_cpu, write_golden, write_manifest
from boxinggpt_ml.export.registry import next_version, register
from boxinggpt_ml.tracking import git_info


def feeds_for(onnx: Path, seed: int) -> dict[str, np.ndarray]:
    import onnxruntime as ort

    s = ort.InferenceSession(str(onnx), providers=["CPUExecutionProvider"])
    rng = np.random.default_rng(seed)
    out: dict[str, np.ndarray] = {}
    for i in s.get_inputs():
        shape = [d if isinstance(d, int) else 1 for d in i.shape]
        out[i.name] = rng.uniform(0.0, 1.0, size=shape).astype(np.float32)
    return out


def letterboxed_frame(video: Path, at: float, hw: tuple[int, ...]) -> np.ndarray:
    """Frame at fraction `at` of the video, letterboxed (grey 114) to `hw`, scaled to 0..1, NCHW."""
    import cv2

    cap = cv2.VideoCapture(str(video))
    n = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
    cap.set(cv2.CAP_PROP_POS_FRAMES, int(n * at))
    ok, bgr = cap.read()
    cap.release()
    if not ok:
        raise SystemExit(f"cannot read a frame of {video}")
    h, w = int(hw[0]), int(hw[1])
    s = min(w / bgr.shape[1], h / bgr.shape[0])
    nw, nh = round(bgr.shape[1] * s), round(bgr.shape[0] * s)
    canvas = np.full((h, w, 3), 114, np.uint8)
    y0, x0 = (h - nh) // 2, (w - nw) // 2
    canvas[y0 : y0 + nh, x0 : x0 + nw] = cv2.resize(bgr, (nw, nh), interpolation=cv2.INTER_AREA)
    rgb = canvas[:, :, ::-1].astype(np.float32) / 255.0
    return rgb.transpose(2, 0, 1)[None].copy()


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", required=True)
    ap.add_argument("--onnx", required=True, type=Path)
    ap.add_argument("--preprocessing", required=True, help="JSON object")
    ap.add_argument("--source", required=True, help="where the weights come from")
    ap.add_argument("--tolerance-coreml", type=float, default=1e-2)
    ap.add_argument("--opset", type=int, default=None)
    ap.add_argument("--feed-scale", type=float, default=1.0, help="scale of the random golden inputs")
    ap.add_argument(
        "--golden-video", type=Path, default=None, help="take 3 letterboxed frames of this video as golden inputs"
    )
    args = ap.parse_args()

    env = load_env()
    mlflow.set_tracking_uri(env.mlflow_tracking_uri)
    mlflow.set_experiment("base-models")
    version = next_version(args.name)
    commit, dirty = git_info()
    with mlflow.start_run(run_name=f"import-{args.name}") as run, tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp) / "model"
        d.mkdir()
        shutil.copy(args.onnx, d / "model.onnx")
        feeds = []
        for i in range(3):
            f = feeds_for(d / "model.onnx", seed=i)
            if args.golden_video is not None:
                name = next(iter(f))
                f = {name: letterboxed_frame(args.golden_video, (i + 1) / 4, f[name].shape[2:])}
            feeds.append({k: (v * args.feed_scale).astype(np.float32) for k, v in f.items()})
        outs = run_cpu(d / "model.onnx", feeds)
        write_golden(d / "golden.npz", feeds, outs)
        manifest = build_manifest(
            name=args.name,
            version=version,
            onnx_path=d / "model.onnx",
            run_id=run.info.run_id,
            git_commit=commit,
            git_dirty=dirty,
            data_version="pretrained",
            preprocessing=json.loads(args.preprocessing),
            tolerance_coreml=args.tolerance_coreml,
            opset=args.opset,
        )
        write_manifest(d / "model.json", manifest)
        mlflow.log_params({"source": args.source, "name": args.name})
        mlflow.log_artifacts(str(d), artifact_path="model")
        got = register(args.name, run)
        if got != version:
            raise SystemExit(f"registry gave version {got}, expected {version}; run again")
    print(f"registered {args.name} version {version}")


if __name__ == "__main__":
    main()
