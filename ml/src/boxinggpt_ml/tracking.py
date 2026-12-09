"""MLflow logging helper: parameters, metrics, git commit, dirty flag, DVC data version, device."""

from __future__ import annotations

import hashlib
import subprocess
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path
from typing import Any

import mlflow
import torch
import yaml

from boxinggpt_ml.env import ROOT, load_env


def git_info(repo: Path = ROOT) -> tuple[str, bool]:
    """Commit hash and whether the working tree has uncommitted changes."""
    commit = subprocess.run(["git", "-C", str(repo), "rev-parse", "HEAD"], capture_output=True, text=True)
    status = subprocess.run(["git", "-C", str(repo), "status", "--porcelain"], capture_output=True, text=True)
    return (commit.stdout.strip() or "uncommitted"), bool(status.stdout.strip())


def device() -> torch.device:
    """Apple GPU (MPS) or Nvidia GPU (CUDA, e.g. on Modal) when available, else CPU."""
    if torch.backends.mps.is_available():
        return torch.device("mps")
    return torch.device("cuda") if torch.cuda.is_available() else torch.device("cpu")


def data_version(dvc_files: list[Path]) -> str:
    """DVC version of the data: hash over the md5 entries of the given `.dvc` files."""
    h = hashlib.sha256()
    for f in sorted(dvc_files):
        meta = yaml.safe_load(f.read_text())
        for out in meta.get("outs", []):
            h.update(f"{f.name}:{out.get('md5', '')}".encode())
    return h.hexdigest()[:16]


@contextmanager
def start_run(experiment: str, run_name: str, params: dict[str, Any], data_ver: str) -> Generator[mlflow.ActiveRun]:
    """MLflow run with the provenance tags of Spec 0001b."""
    env = load_env()
    mlflow.set_tracking_uri(env.mlflow_tracking_uri)
    mlflow.set_experiment(experiment)
    commit, dirty = git_info()
    with mlflow.start_run(run_name=run_name) as run:
        mlflow.set_tags(
            {"git_commit": commit, "git_dirty": str(dirty).lower(), "data_version": data_ver, "device": str(device())}
        )
        mlflow.log_params(params)
        yield run
