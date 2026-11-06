"""Score the analysis' fighter groups against the identity checks (AC-3 group checks).

Per video, P1 and P2 are mapped to A and B by majority. Per check tile:
- `wrong_person`: A or B sits on the referee, another person or a bad box,
- `swapped`: A sits on the boxer mapped to B (or the reverse),
- `missed`: a boxer has a box but neither A nor B,
- `ok`: everything else with at least one boxer box.

uv run python scripts/group_checks_eval.py [--items-name items.json]
"""

from __future__ import annotations

import argparse
import json
from collections import Counter

from boxinggpt_ml.env import load_env


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--items-name", default="items.json", help="items file whose `group` fields are scored")
    args = ap.parse_args()
    env = load_env()
    total: Counter[str] = Counter()
    for d in sorted((env.ml_data_root / "review").glob("*/identity")):
        checks = d / "checks.jsonl"
        if not checks.exists() or not (d / args.items_name).exists():
            continue
        items = {it["id"]: it for it in json.loads((d / args.items_name).read_text())["items"]}
        rows = [json.loads(x) for x in checks.read_text().splitlines() if x.strip()]
        votes: Counter[tuple[str, str]] = Counter()
        for c in rows:
            for p in items[c["id"]]["persons"]:
                lab = c["boxes"].get(str(p["n"]))
                if p["group"] in ("A", "B") and lab in ("P1", "P2"):
                    votes[(lab, p["group"])] += 1
        keep = votes[("P1", "A")] + votes[("P2", "B")] >= votes[("P1", "B")] + votes[("P2", "A")]
        mapping = {"P1": "A", "P2": "B"} if keep else {"P1": "B", "P2": "A"}
        res: Counter[str] = Counter()
        for c in rows:
            persons = items[c["id"]]["persons"]
            labs = {p["n"]: c["boxes"].get(str(p["n"])) for p in persons}
            if not any(v in ("P1", "P2") for v in labs.values()):
                res["no_boxer_box"] += 1
                continue
            err = None
            for p in persons:
                lab = labs[p["n"]]
                if p["group"] in ("A", "B") and lab not in ("P1", "P2"):
                    err = err or "wrong_person"
                elif p["group"] in ("A", "B") and lab in ("P1", "P2") and mapping[lab] != p["group"]:
                    err = err or "swapped"
                elif p["group"] is None and lab in ("P1", "P2"):
                    err = err or "missed"
            res[err or "ok"] += 1
        judged = sum(v for k, v in res.items() if k != "no_boxer_box")
        print(
            f"{d.parent.name[:8]} "
            + " ".join(f"{k}={v}" for k, v in sorted(res.items()))
            + f" ok_rate={res['ok'] / max(judged, 1):.2f}"
        )
        total.update(res)
    judged = sum(v for k, v in total.items() if k != "no_boxer_box")
    print(
        "total "
        + " ".join(f"{k}={v}" for k, v in sorted(total.items()))
        + f" ok_rate={total['ok'] / max(judged, 1):.3f}"
    )


if __name__ == "__main__":
    main()
