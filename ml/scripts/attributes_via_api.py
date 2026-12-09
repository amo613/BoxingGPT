"""Technique, target, outcome and impact for every labelled punch, through the Claude API.

Renders one attribute row per punch (8 crops, 0.1 s before to 0.6 s after the
start, both fighters) into `review/<video>/r<round>_attributes/`, asks the
model sheet by sheet (review guide, section punch attributes) and writes the
answers into the label file: `technique`, `target`, `outcome`,
`impact_rating`. Rows the model calls `not_a_punch` keep their label and are
listed as `attribute_doubts` (for adjudication).

    uv run python scripts/attributes_via_api.py --labels data/labels/strikes/<set>/<video>/<round>.json ...
    uv run python scripts/attributes_via_api.py --set v2 [--model claude-opus-5-5] [--effort high]
"""

from __future__ import annotations

import argparse
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

from boxinggpt_ml.data.claude_api import Usage, ask, image_block, make_client
from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.review import Item, render
from boxinggpt_ml.env import ROOT, load_env

ROWS_PER_SHEET = 4

TECHNIQUES = ["jab", "cross", "hook", "uppercut", "overhand", "unclear"]
OUTCOMES = ["landed_clean", "landed_partial", "blocked", "parried", "missed", "unknown"]

SCHEMA: Any = {
    "type": "object",
    "properties": {
        "rows": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "id": {"type": "integer"},
                    "technique": {"type": "string", "enum": TECHNIQUES},
                    "target": {"type": "string", "enum": ["head", "body", "unclear"]},
                    "outcome": {"type": "string", "enum": OUTCOMES},
                    "impact": {"type": "string", "enum": ["none", "low", "medium", "high"]},
                    "not_a_punch": {"type": "boolean"},
                },
                "required": ["id", "technique", "target", "outcome", "impact", "not_a_punch"],
                "additionalProperties": False,
            },
        }
    },
    "required": ["rows"],
    "additionalProperties": False,
}

TASK = """You describe punches in boxing video for a punch analysis model. Precision matters: your
answers become training and test labels. Follow the section "Punch attributes" of the guide below.

Each sheet shows up to four rows; each row is one punch (header `#id A left 241.30s`: fighter A
throws with the green arm, which starts at the yellow crop). For every row give technique, target,
outcome, impact (only for landed punches) and not_a_punch. Answer for every row id you are given.

GUIDE:
"""


def rounds_from(args: argparse.Namespace) -> list[Path]:
    if args.labels:
        return [Path(p) for p in args.labels]
    return sorted((ROOT / "data/labels/strikes" / args.set).glob("*/*.json"))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--labels", nargs="*", default=[])
    ap.add_argument("--set", help="all rounds of a label set")
    ap.add_argument("--model", default="claude-opus-5-5")
    ap.add_argument("--effort", default="high")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--redo", action="store_true", help="also rounds that already have attributes")
    args = ap.parse_args()
    env = load_env()
    client = make_client()
    usage = Usage(args.model, args.effort)
    system = TASK + (ROOT / "docs/review_guide.md").read_text()
    summary = []
    for path in rounds_from(args):
        lab = json.loads(path.read_text())
        strikes = lab["strikes"]
        if not strikes or (lab.get("attributes_by") and not args.redo):
            continue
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
            for n, s in enumerate(strikes)
        ]
        out = env.ml_data_root / "review" / vid / f"r{lab['round']}_attributes"
        sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, ROWS_PER_SHEET, 300)
        answers: dict[int, dict[str, Any]] = {}

        def one(
            sheet: dict[str, object], out: Path = out, items: list[Item] = items, answers: dict[int, Any] = answers
        ) -> None:
            ids = [int(i) for i in sheet["items"]]  # type: ignore[union-attr]
            rows = "\n".join(
                f"#{i} fighter {'AB'[items[i].fighter]} {items[i].hands[0]} arm at {items[i].t_center:.2f} s"
                for i in ids
            )
            content = [image_block(out / str(sheet["sheet"])), {"type": "text", "text": f"Rows:\n{rows}"}]
            got = ask(client, usage, system, content, SCHEMA)
            for x in got["rows"]:
                if int(x["id"]) in ids:
                    answers[int(x["id"])] = x

        with ThreadPoolExecutor(args.workers) as pool:
            list(pool.map(one, sheets))
        (out / "attributes.jsonl").write_text("".join(json.dumps(answers[i]) + "\n" for i in sorted(answers)))
        doubts = []
        for n, s in enumerate(strikes):
            a = answers.get(n)
            if a is None:
                continue
            if a["not_a_punch"]:
                doubts.append({"t_s": s["t_s"], "group": s["group"], "hand": s["hand"]})
                continue
            s["technique"] = None if a["technique"] == "unclear" else a["technique"]
            s["target"] = None if a["target"] == "unclear" else a["target"]
            s["outcome"] = a["outcome"]
            s["impact_rating"] = None if a["impact"] == "none" else a["impact"]
        lab["attributes_by"] = f"{args.model} api"
        lab["attribute_doubts"] = doubts
        path.write_text(json.dumps(lab, indent=1) + "\n")
        summary.append({"labels": str(path.relative_to(ROOT)), "punches": len(strikes), "doubts": len(doubts)})
        print(json.dumps({**summary[-1], "cost_usd": round(usage.cost(), 2)}), flush=True)
    print(json.dumps(usage.report(rounds=len(summary))))


if __name__ == "__main__":
    main()
