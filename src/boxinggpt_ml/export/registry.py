"""MLflow model registry helpers (plain artifact folders, no MLflow model flavour)."""

from __future__ import annotations

import mlflow
from mlflow.exceptions import MlflowException
from mlflow.tracking import MlflowClient


def next_version(name: str) -> int:
    """Version the registry will hand out next for `name`."""
    try:
        return max(int(v.version) for v in MlflowClient().search_model_versions(f"name='{name}'")) + 1
    except ValueError:
        return 1


def register(name: str, run: mlflow.ActiveRun, artifact_path: str = "model") -> int:
    """Register the run's artifact folder as a new version of `name`."""
    client = MlflowClient()
    try:
        client.get_registered_model(name)
    except MlflowException:
        client.create_registered_model(name)
    mv = client.create_model_version(name, source=f"{run.info.artifact_uri}/{artifact_path}", run_id=run.info.run_id)
    return int(mv.version)
