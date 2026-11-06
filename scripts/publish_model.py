"""Publish a registered model version to MODEL_DIR/<name>/<version>; never overwrites.

Example: uv run python scripts/publish_model.py --name pose --version 1
"""

from __future__ import annotations

import argparse
import json
import shutil
import tempfile
from pathlib import Path

import mlflow
import mlflow.artifacts
from mlflow.tracking import MlflowClient

from boxinggpt_ml.contracts.model_manifest import ModelManifest
from boxinggpt_ml.env import load_env
from boxinggpt_ml.export.manifest import sha256_file


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", required=True)
    ap.add_argument("--version", required=True, type=int)
    args = ap.parse_args()
    env = load_env()
    target = env.model_dir / args.name / str(args.version)
    if target.exists():
        raise SystemExit(f"{target} exists; published versions are never overwritten")
    mlflow.set_tracking_uri(env.mlflow_tracking_uri)
    mv = MlflowClient().get_model_version(args.name, str(args.version))
    with tempfile.TemporaryDirectory() as tmp:
        local = Path(mlflow.artifacts.download_artifacts(artifact_uri=mv.source, dst_path=tmp))
        manifest = ModelManifest.model_validate(json.loads((local / "model.json").read_text()))
        if manifest.name != args.name or manifest.version != args.version:
            raise SystemExit("model.json does not match the registered name and version")
        if sha256_file(local / "model.onnx") != manifest.sha256:
            raise SystemExit("checksum of model.onnx does not match model.json")
        target.parent.mkdir(parents=True, exist_ok=True)
        staging = target.with_name(f".{target.name}.tmp")
        shutil.copytree(local, staging)
        staging.rename(target)
    print(f"published {target}")


if __name__ == "__main__":
    main()
