# BoxingGPT ML workbench

Python 3.12 with uv, PyTorch (MPS), MLflow (local server), DVC (store in `.dvc/config.local`).

## Commands
```bash
uv sync --locked && uv run pytest && uv run ruff check . && uv run pyright
./scripts/mlflow_server.sh                       # 127.0.0.1:5000
uv run contracts-sync / uv run contracts-check   # types from backend/contracts/schemas
uv run python scripts/import_base_model.py ...   # pretrained ONNX -> registry
uv run python scripts/publish_model.py --name <n> --version <v>
uv run python scripts/strike_candidates.py --video-id <id> --t-start S --t-end E --round N [--mode full]
uv run python scripts/labels_from_review.py --review-dir <dir> [--gongs ...]
uv run train-strike-spotter
```

## Data
`.env` (from `.env.example`): `ML_DATA_ROOT`, `MLFLOW_TRACKING_URI`, `MODEL_DIR`. Labels in `data/labels/strikes/seed_v1/` and dataset lists in `data/datasets/` are versioned with DVC; videos never go into DVC.
Review rules for labelling: `docs/review_guide.md`.
