"""Technique, target, outcome and impact per labelled punch, reviewed sheet by sheet.

`make` renders one attribute row per punch (8 crops, 0.1 s before to 0.6 s after
the start, both fighters; review guide, section "Punch attributes") into
`review/<video>/r<round>_attributes/`. A reviewer writes `decisions.jsonl` there,
one object per row id: `{"id": 3, "technique": "jab", "target": "head",
"outcome": "blocked", "impact": "none", "not_a_punch": false}`. `apply` writes a
copy of the label file with these attributes into the set `--set` (the source
label file is never changed); rows called `not_a_punch` keep their punch and are
listed as `attribute_doubts`.

    uv run python scripts/attributes_review.py make --labels data/labels/strikes/<set>/<video>/<round>.json
    uv run python scripts/attributes_review.py apply --labels <same file> [--set attr_v1]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.review import Item, render
from boxinggpt_ml.env import ROOT, load_env

ROWS_PER_SHEET = 4


def review_dir(lab: dict[str, object]) -> Path:
    return load_env().ml_data_root / "review" / str(lab["bout_video_id"]) / f"r{lab['round']}_attributes"


def make(path: Path) -> None:
    env = load_env()
    lab = json.loads(path.read_text())
    vid = str(lab["bout_video_id"])
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    items = [
        Item(
            n,
            "punch",
            0 if s["group"] == "A" else 1,
            float(s["t_s"]),
            float(s["t_s"]) - 0.1,
            float(s["t_s"]) + 0.6,
            [round(float(s["t_s"]) + 0.1 * j, 3) for j in range(-1, 7)],
            [str(s["hand"])],
        )
        for n, s in enumerate(lab["strikes"])
    ]
    out = review_dir(lab)
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, ROWS_PER_SHEET, 300)
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    rows = [{"id": it.id, "fighter": "AB"[it.fighter], "arm": it.hands[0], "t_s": it.t_center} for it in items]
    (out / "rows.json").write_text(json.dumps(rows, indent=1))
    print(json.dumps({"out": str(out), "punches": len(items), "sheets": len(sheets)}))


def apply(path: Path, label_set: str, by: str) -> None:
    lab = json.loads(path.read_text())
    dec = {
        int(d["id"]): d
        for d in (json.loads(x) for x in (review_dir(lab) / "decisions.jsonl").read_text().splitlines() if x.strip())
    }
    doubts = []
    for n, s in enumerate(lab["strikes"]):
        a = dec.get(n)
        if a is None:
            continue
        if a.get("not_a_punch"):
            doubts.append({"t_s": s["t_s"], "group": s["group"], "hand": s["hand"]})
            continue
        s["technique"] = None if a["technique"] == "unclear" else a["technique"]
        s["target"] = None if a["target"] == "unclear" else a["target"]
        s["outcome"] = a["outcome"]
        s["impact_rating"] = None if a["impact"] == "none" else a["impact"]
    lab["attributes_by"] = by
    lab["attribute_doubts"] = doubts
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / f"{lab['round']}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(json.dumps({"out": str(out), "decided": len(dec), "punches": len(lab["strikes"]), "doubts": len(doubts)}))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["make", "apply"])
    ap.add_argument("--labels", type=Path, required=True)
    ap.add_argument("--set", default="attr_v1")
    ap.add_argument("--by", default="claude review", help="who decided the attributes (model)")
    args = ap.parse_args()
    make(args.labels) if args.cmd == "make" else apply(args.labels, args.set, args.by)


if __name__ == "__main__":
    main()
