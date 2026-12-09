"""Stance of the analysis against the identity checks.

Truth per video and boxer: majority of the labelled stances (`orthodox`,
`southpaw`; boxers with no clear label are skipped). At every check tile where
the boxer carries group A or B in `items_<tag>.json`, the run's stance of that
group at that frame is compared with the truth.

uv run python scripts/stance_eval.py --runs-dir ~/BoxingGPT-data/runs --tag full
"""

from __future__ import annotations

import argparse
import json
from collections import Counter
from pathlib import Path

import numpy as np

from boxinggpt_ml.env import load_env


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs-dir", type=Path, required=True)
    ap.add_argument("--tag", required=True)
    args = ap.parse_args()
    root = load_env().ml_data_root
    total: Counter[str] = Counter()
    for d in sorted((root / "review").glob("*/identity")):
        vid = d.parent.name
        items_f = d / f"items_{args.tag}.json"
        if not items_f.exists() or not (d / "checks.jsonl").exists():
            continue
        rows = [json.loads(x) for x in (d / "checks.jsonl").read_text().splitlines() if x.strip()]
        votes: dict[str, Counter[str]] = {"P1": Counter(), "P2": Counter()}
        for c in rows:
            for p, s in c.get("stance", {}).items():
                if p in votes and s in ("orthodox", "southpaw"):
                    votes[p][s] += 1
        truth = {p: v.most_common(1)[0][0] for p, v in votes.items() if v}
        if not truth:
            continue
        run = json.loads((args.runs_dir / vid / "run.json").read_text())
        a = root / "analysis"
        stance = np.load(a / run["stages"]["groups"]["key"] / "fighters.npz")["stance"]
        new_index = json.loads((a / run["stages"]["detect"]["key"] / "frames.json").read_text())["index"]
        pos = {int(i): k for k, i in enumerate(new_index)}
        old = json.loads((root / "runs_window_backup" / vid / "run.json").read_text())
        old_index = json.loads((a / old["stages"]["detect"]["key"] / "frames.json").read_text())["index"]
        items = {it["id"]: it for it in json.loads(items_f.read_text())["items"]}
        res: Counter[str] = Counter()
        for c in rows:
            it = items[c["id"]]
            f = pos.get(int(old_index[it["frame"]]))
            if f is None:
                continue
            for p in it["persons"]:
                lab = c["boxes"].get(str(p["n"]))
                if lab not in truth or p["group"] not in ("A", "B"):
                    continue
                s = int(stance[f, 0 if p["group"] == "A" else 1])
                if s < 0:
                    res["unknown"] += 1
                else:
                    res["right" if ("orthodox", "southpaw")[s] == truth[lab] else "wrong"] += 1
        known = res["right"] + res["wrong"]
        print(
            f"{vid[:8]} truth {truth} "
            + " ".join(f"{k}={v}" for k, v in sorted(res.items()))
            + f" acc={res['right'] / max(known, 1):.2f}"
        )
        total.update(res)
    known = total["right"] + total["wrong"]
    print(
        "total " + " ".join(f"{k}={v}" for k, v in sorted(total.items())) + f" acc={total['right'] / max(known, 1):.3f}"
    )


if __name__ == "__main__":
    main()
