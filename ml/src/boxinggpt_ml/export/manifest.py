"""Build, validate and write `model.json`, `golden.npz`, and check parity."""

from __future__ import annotations

import datetime as dt
import hashlib
import json
from pathlib import Path
from typing import Any

import numpy as np
import onnxruntime as ort

from boxinggpt_ml.contracts.model_manifest import ModelManifest

TOLERANCE = 1e-3
TOLERANCE_COREML = 1e-2


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def tensor_specs(path: Path) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    """Inputs and outputs of an ONNX file as `{name, shape, dtype}`."""
    s = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])

    def spec(v: Any) -> dict[str, Any]:
        dtype = str(v.type).removeprefix("tensor(").removesuffix(")").replace("float", "float32")
        dtype = dtype.replace("float3232", "float32")
        return {"name": v.name, "shape": [d if isinstance(d, int) else str(d) for d in v.shape], "dtype": dtype}

    return [spec(i) for i in s.get_inputs()], [spec(o) for o in s.get_outputs()]


def run_cpu(path: Path, feeds: list[dict[str, np.ndarray]]) -> list[dict[str, np.ndarray]]:
    """Outputs of ONNX Runtime on the CPU for each feed."""
    s = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    names = [o.name for o in s.get_outputs()]
    out: list[dict[str, np.ndarray]] = []
    for f in feeds:
        values = [np.asarray(v) for v in s.run(None, f)]
        out.append(dict(zip(names, values, strict=True)))
    return out


def write_golden(path: Path, feeds: list[dict[str, np.ndarray]], outs: list[dict[str, np.ndarray]]) -> None:
    arrays: dict[str, np.ndarray] = {}
    for i, (f, o) in enumerate(zip(feeds, outs, strict=True)):
        for k, v in f.items():
            arrays[f"input_{k}_{i}"] = v
        for k, v in o.items():
            arrays[f"output_{k}_{i}"] = v
    np.savez(path, **arrays)  # pyright: ignore[reportArgumentType]


def build_manifest(
    *,
    name: str,
    version: int,
    onnx_path: Path,
    run_id: str,
    git_commit: str,
    git_dirty: bool,
    data_version: str,
    preprocessing: dict[str, Any],
    tolerance: float = TOLERANCE,
    tolerance_coreml: float = TOLERANCE_COREML,
    opset: int | None = 17,
    calibration: dict[str, Any] | None = None,
    train_until: str | None = None,
) -> dict[str, Any]:
    """`model.json` content, validated against the backend contract."""
    inputs, outputs = tensor_specs(onnx_path)
    m: dict[str, Any] = {
        "schema_version": 1,
        "name": name,
        "version": version,
        "mlflow_run_id": run_id,
        "git_commit": git_commit,
        "git_dirty": git_dirty,
        "data_version": data_version,
        "opset": opset,
        "onnxruntime_version": ort.__version__,
        "inputs": inputs,
        "outputs": outputs,
        "preprocessing": preprocessing,
        "sha256": sha256_file(onnx_path),
        "tolerance": tolerance,
        "tolerance_coreml": tolerance_coreml,
        "created_at": dt.datetime.now(dt.UTC).isoformat(timespec="seconds"),
        "format": "onnx",
    }
    if opset is None:
        del m["opset"]
    if calibration is not None:
        m["calibration"] = calibration
    if train_until is not None:
        m["train_until"] = train_until
    ModelManifest.model_validate(m)
    return m


def write_manifest(path: Path, manifest: dict[str, Any]) -> None:
    ModelManifest.model_validate(manifest)
    path.write_text(json.dumps(manifest, indent=2) + "\n")


def max_abs_diff(a: dict[str, np.ndarray], b: dict[str, np.ndarray]) -> float:
    return max(float(np.max(np.abs(a[k].astype(np.float64) - b[k].astype(np.float64)))) for k in a)
