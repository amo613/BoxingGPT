#!/usr/bin/env bash
# Local MLflow server (Spec 0001b); binds to 127.0.0.1 only.
set -euo pipefail
: "${ML_DATA_ROOT:?set ML_DATA_ROOT (for example ~/BoxingGPT-data)}"
mkdir -p "$ML_DATA_ROOT/mlflow/artifacts"
exec uv run mlflow server \
  --backend-store-uri "sqlite:///$ML_DATA_ROOT/mlflow/mlflow.db" \
  --artifacts-destination "$ML_DATA_ROOT/mlflow/artifacts" \
  --host 127.0.0.1 --port 5000
