"""Decide candidate rows through the Claude API: is a punch starting at the yellow crop?

Takes a candidate review folder (`strike_candidates.py --mode candidates`),
renders every row again denser and wider (12 crops 0.05 s apart from 0.3 s
before to 0.25 s after the candidate, both fighters in one crop) into
`<dir>/verify/`, asks the model sheet by sheet and writes `decisions.jsonl` in
the candidate format (`{"id": 3, "hands": ["left"]}`), so `labels_from_review.py`
turns it into a label file.

    uv run python scripts/verify_via_api.py --review-dir <dir> [--model claude-opus-5-5] [--effort high]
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

SCHEMA: Any = {
    "type": "object",
    "properties": {
        "rows": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "id": {"type": "integer"},
                    "hands": {"type": "array", "items": {"type": "string", "enum": ["left", "right"]}},
                    "feint": {"type": "boolean"},
                    "unclear": {"type": "boolean"},
                },
                "required": ["id", "hands", "feint", "unclear"],
                "additionalProperties": False,
            },
        }
    },
    "required": ["rows"],
    "additionalProperties": False,
}

TASK = """You check punch candidates in boxing video for a punch detection model. Precision matters: your
answers become training and test labels. The guide below defines what counts as a punch.

Each sheet shows up to four rows. A row is one moment of one named fighter (header `#id A 63.40s`):
12 crops 0.05 s apart from 0.30 s before to 0.25 s after the moment (offset above each crop), the
yellow crop is the moment. Both fighters are in the crop; only the named fighter has coloured arms
(green = his left arm, magenta = his right arm, as the pose model sees them), the other is drawn thin
and white. Question per row: does the named fighter START a thrown punch (the arm leaves the guard and
extends towards the opponent; landed, blocked or missed) within 0.15 s of the yellow crop? Answer the
arm colour(s) of punches that start there, an empty list when none does. A punch that started clearly
before (more than 0.15 s, already extended at the yellow crop) or starts clearly after does not count
for this row. Set feint when a clear feint (starts like a punch, stops at half extension or less)
starts there instead. Set unclear only when the named fighter cannot be seen for most of the row.
Answer for every row id you are given.

GUIDE:
"""


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--review-dir", type=Path, required=True)
    ap.add_argument("--model", default="claude-opus-5-5")
    ap.add_argument("--effort", default="high")
    ap.add_argument("--workers", type=int, default=6)
    args = ap.parse_args()
    d = args.review_dir
    meta_items = json.loads((d / "items.json").read_text())
    meta, items = meta_items["meta"], meta_items["items"]
    env = load_env()
    vid = str(meta["video_id"])
    f = load_fighters(env.ml_data_root / "runs" / vid, str(meta["groups_key"]))
    rows = [
        Item(
            int(it["id"]),
            "dispute",
            int(it["fighter"]),
            round(float(it["t_center"]), 3),  # equal to a crop time: yellow border
            float(it["t_center"]) - 0.3,
            float(it["t_center"]) + 0.25,
            [round(float(it["t_center"]) + 0.05 * j, 3) for j in range(-6, 6)],
        )
        for it in items
    ]
    out = d / "verify"
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, rows, out, ROWS_PER_SHEET, 200, wide=True)
    client = make_client()
    usage = Usage(args.model, args.effort)
    system = TASK + (ROOT / "docs/review_guide.md").read_text()
    by_id = {r.id: r for r in rows}
    answers: dict[int, dict[str, Any]] = {}

    def one(sheet: dict[str, object]) -> None:
        ids = [int(i) for i in sheet["items"]]  # type: ignore[union-attr]
        text = "\n".join(f"#{i} fighter {'AB'[by_id[i].fighter]} at {by_id[i].t_center:.2f} s" for i in ids)
        got = ask(
            client, usage, system, [image_block(out / str(sheet["sheet"])), {"type": "text", "text": text}], SCHEMA
        )
        for x in got["rows"]:
            if int(x["id"]) in ids:
                answers[int(x["id"])] = x

    with ThreadPoolExecutor(args.workers) as pool:
        list(pool.map(one, sheets))
    with (d / "decisions.jsonl").open("w") as fh:
        for i in sorted(by_id):
            a = answers.get(i, {"hands": [], "unclear": True, "feint": False})
            row = {"id": i, "hands": sorted(set(a["hands"]))}
            if a["unclear"]:
                row["unclear"] = True
            fh.write(json.dumps(row) + "\n")
    report = usage.report(rows=len(by_id), punches=sum(len(a["hands"]) for a in answers.values()))
    (d / "api_usage.json").write_text(json.dumps(report, indent=1))
    print(json.dumps(report))


if __name__ == "__main__":
    main()
