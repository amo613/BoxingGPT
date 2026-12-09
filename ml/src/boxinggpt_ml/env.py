"""Environment of the workbench, checked once at start."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path

from dotenv import load_dotenv

ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Env:
    ml_data_root: Path
    mlflow_tracking_uri: str
    model_dir: Path


def load_env() -> Env:
    """Read `.env` and the process environment; exit with a clear message when something is missing."""
    load_dotenv(ROOT / ".env")
    missing = [k for k in ("ML_DATA_ROOT", "MLFLOW_TRACKING_URI", "MODEL_DIR") if not os.environ.get(k)]
    if missing:
        raise SystemExit(f"missing environment variables: {', '.join(missing)} (see .env.example)")
    return Env(
        ml_data_root=Path(os.environ["ML_DATA_ROOT"]).expanduser(),
        mlflow_tracking_uri=os.environ["MLFLOW_TRACKING_URI"],
        model_dir=Path(os.environ["MODEL_DIR"]).expanduser(),
    )
