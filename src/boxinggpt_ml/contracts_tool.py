"""Generate the contract types from the backend schemas and check them.

`uv run contracts-sync` writes `src/boxinggpt_ml/contracts/*.py` and
`CONTRACTS_COMMIT`; `uv run contracts-check` fails when they differ from what
the backend schemas generate today.
"""

from __future__ import annotations

import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BACKEND = ROOT.parent / "backend"
SCHEMAS = BACKEND / "contracts" / "schemas"
OUT = ROOT / "src" / "boxinggpt_ml" / "contracts"


def _module_name(schema: Path) -> str:
    return schema.stem.replace("-", "_") + ".py"


def _generate(schema: Path, target: Path) -> None:
    subprocess.run(
        [
            sys.executable,
            "-m",
            "datamodel_code_generator",
            "--input",
            str(schema),
            "--input-file-type",
            "jsonschema",
            "--output",
            str(target),
            "--output-model-type",
            "pydantic_v2.BaseModel",
            "--target-python-version",
            "3.12",
            "--disable-timestamp",
            "--use-standard-collections",
            "--use-union-operator",
        ],
        check=True,
        capture_output=True,
    )


def _backend_commit() -> str:
    out = subprocess.run(["git", "-C", str(BACKEND), "rev-parse", "HEAD"], capture_output=True, text=True)
    return out.stdout.strip() or "uncommitted"


def sync() -> None:
    """Regenerate all contract modules."""
    for schema in sorted(SCHEMAS.glob("*.json")):
        _generate(schema, OUT / _module_name(schema))
    (ROOT / "CONTRACTS_COMMIT").write_text(_backend_commit() + "\n")
    print(f"generated {len(list(SCHEMAS.glob('*.json')))} contract module(s)")


def check() -> None:
    """Exit with an error when a generated module is stale."""
    stale: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        for schema in sorted(SCHEMAS.glob("*.json")):
            target = Path(tmp) / _module_name(schema)
            _generate(schema, target)
            current = OUT / _module_name(schema)
            if not current.exists() or current.read_text() != target.read_text():
                stale.append(current.name)
    if stale:
        print("stale contracts: " + ", ".join(stale) + " (run: uv run contracts-sync)", file=sys.stderr)
        raise SystemExit(1)
    print("contracts up to date")
