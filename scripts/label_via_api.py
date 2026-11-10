"""Label full-row review sheets through the Claude API (instead of an agent).

One conversation per sheet: the review guide as cached system prompt, the
sheet image, the list of its rows. The model may call the tool `zoom` to see
part of a row larger and twice as dense (0.05 s), as the agents rendered their
own frames. The final answer is JSON (one entry per row) written to
`decisions.jsonl` in the same format the agents write, so
`labels_from_review.py` turns it into a label file. Token use and cost are
summed in `api_usage.json`.

    uv run python scripts/label_via_api.py --review-dir <dir> [--model claude-opus-5-5] [--effort high] [--max-zooms 6]
"""

from __future__ import annotations

import argparse
import json
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

from boxinggpt_ml.data.claude_api import Usage, ask, image_block, make_client
from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.review import Item, render
from boxinggpt_ml.env import ROOT, load_env

SCHEMA: Any = {
    "type": "object",
    "properties": {
        "rows": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "id": {"type": "integer"},
                    "strikes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "hand": {"type": "string", "enum": ["left", "right"]},
                                "slot": {"type": "integer"},
                                "kind": {"type": "string", "enum": ["strike", "feint"]},
                            },
                            "required": ["hand", "slot", "kind"],
                            "additionalProperties": False,
                        },
                    },
                    "unclear": {"type": "boolean"},
                },
                "required": ["id", "strikes", "unclear"],
                "additionalProperties": False,
            },
        }
    },
    "required": ["rows"],
    "additionalProperties": False,
}

TASK = """You label thrown punches in boxing video for a punch detection model. Precision matters: your
answers become training and test labels. Follow the guide below exactly.

Each sheet shows several full rows. A row is one second of one named fighter (header `#id A 63.0s`
or `#id B ...`), 10 crops 0.1 s apart (slots 0 to 9, left to right). Only the named fighter has
coloured arms (green = his left arm, magenta = his right arm, as the pose model sees them); the other
person is drawn thin and white. For every row, list every punch of the named fighter that starts in
that second with the arm colour and the first slot where the arm clearly starts to extend, mark clear
feints with kind "feint", and set unclear only when the named fighter cannot be judged for most of the
second (hidden, no skeleton, not a boxer, replay). Answer for every row id you are given, nothing else.

The crops on the sheet are small. Use the tool `zoom` whenever a row is not clear at a glance: close
exchanges, several arm movements, a possible feint, an arm hidden behind the opponent, unsure which
arm. It shows the named fighter of one row larger, every 0.05 s, with the same colours; each crop is
labelled with its position on the row ("slot 3.5" lies between slots 3 and 4). Report slots of the
row (whole numbers). Zoom on rows you would otherwise guess on; do not zoom on clearly quiet rows.

GUIDE:
"""


ZOOM_TOOL: Any = {
    "name": "zoom",
    "description": (
        "Show the named fighter of one row of the current sheet larger (360 px crops, both fighters "
        "drawn as on the sheet) every 0.05 s, from half a slot before `slot_from` to two slots after "
        "`slot_to` (at most 16 crops). Use it to decide close or unclear rows."
    ),
    "input_schema": {
        "type": "object",
        "properties": {
            "id": {"type": "integer", "description": "row id on the current sheet"},
            "slot_from": {"type": "integer", "minimum": 0, "maximum": 9},
            "slot_to": {"type": "integer", "minimum": 0, "maximum": 9},
        },
        "required": ["id", "slot_from", "slot_to"],
    },
}


def row_list(items: dict[int, Any], ids: list[int]) -> str:
    return "\n".join(f"#{i} fighter {'AB'[items[i]['fighter']]} from {items[i]['t_from']:.1f} s" for i in ids)


def examples(dirs: list[Path], per_dir: int) -> list[dict[str, Any]]:
    """Labelled sheets of other rounds (the busiest of each folder) with their answers, so the model
    learns the counting convention; cached together with the system prompt."""
    blocks: list[dict[str, Any]] = []
    for ex in dirs:
        ex_items = {it["id"]: it for it in json.loads((ex / "items.json").read_text())["items"]}
        dec = {int(x["id"]): x for x in map(json.loads, (ex / "decisions.jsonl").read_text().splitlines()) if x}
        ex_sheets = json.loads((ex / "sheets.json").read_text())
        busy = sorted(ex_sheets, key=lambda sh: -sum(len(dec.get(i, {}).get("strikes", [])) for i in sh["items"]))
        for sh in busy[:per_dir]:
            ids = [int(i) for i in sh["items"]]
            answer = {
                "rows": [
                    {
                        "id": i,
                        "strikes": [
                            {"hand": st["hand"], "slot": st["slot"], "kind": st.get("kind", "strike")}
                            for st in dec.get(i, {}).get("strikes", [])
                        ],
                        "unclear": bool(dec.get(i, {}).get("unclear", False)),
                    }
                    for i in ids
                ]
            }
            blocks += [
                {"type": "text", "text": f"EXAMPLE (labelled by a careful reviewer). Rows:\n{row_list(ex_items, ids)}"},
                image_block(ex / str(sh["sheet"])),
                {"type": "text", "text": f"Correct answer:\n{json.dumps(answer)}"},
            ]
    if blocks:
        blocks[-1]["cache_control"] = {"type": "ephemeral"}
        blocks.append({"type": "text", "text": "END OF EXAMPLES. Now label this sheet:"})
    return blocks


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--review-dir", type=Path, required=True)
    ap.add_argument("--model", default="claude-opus-5-5")
    ap.add_argument("--effort", default="high")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--max-sheets", type=int, default=0)
    ap.add_argument("--max-zooms", type=int, default=6, help="zoom calls per sheet, 0 = no tool")
    ap.add_argument("--example-dirs", type=Path, nargs="*", default=[], help="agent labelled full review folders")
    ap.add_argument("--examples-per-dir", type=int, default=2)
    args = ap.parse_args()
    d = args.review_dir
    meta = json.loads((d / "items.json").read_text())
    items = {it["id"]: it for it in meta["items"]}
    sheets = json.loads((d / "sheets.json").read_text())
    if args.max_sheets:
        sheets = sheets[: args.max_sheets]
    system = TASK + (ROOT / "docs/review_guide.md").read_text()
    client = make_client()
    usage = Usage(args.model, args.effort)
    env = load_env()
    vid = str(meta["meta"]["video_id"])
    video = env.ml_data_root / "videos" / vid / "source.mp4"
    fighters = load_fighters(env.ml_data_root / "runs" / vid, str(meta["meta"]["groups_key"]))
    tools = [ZOOM_TOOL] if args.max_zooms else []

    def zoom(ids: list[int], x: dict[str, Any]) -> list[dict[str, Any]]:
        row_id, a, b = int(x["id"]), int(x["slot_from"]), int(x["slot_to"])
        if row_id not in ids:
            raise ValueError(f"row {row_id} is not on this sheet")
        a, b = sorted((max(0, min(9, a)), max(0, min(9, b))))
        it = items[row_id]
        t0 = float(it["t_from"])
        times = [round(t0 + 0.1 * a - 0.05 + 0.05 * j, 3) for j in range(min(16, (2 * (b - a) + 9) // 4 * 4))]
        rows = [
            Item(n, "zoom", int(it["fighter"]), t0, t0, t0 + 1.0, times[n * 4 : n * 4 + 4])
            for n in range((len(times) + 3) // 4)
        ]
        with tempfile.TemporaryDirectory() as tmp:
            render(video, fighters, rows, Path(tmp), len(rows), 360)
            img = image_block(Path(tmp) / "sheet_000.jpg")
        text = f"Row #{row_id} (fighter {'AB'[int(it['fighter'])]}), slots {a} to {b}, enlarged:"
        return [{"type": "text", "text": text}, img]

    answers: dict[int, dict[str, object]] = {}

    shots = examples(args.example_dirs, args.examples_per_dir)

    def label(sheet: dict[str, object]) -> None:
        ids = [int(i) for i in sheet["items"]]  # type: ignore[union-attr]
        rows = "\n".join(f"#{i} fighter {'AB'[items[i]['fighter']]} from {items[i]['t_from']:.1f} s" for i in ids)
        content = [
            *shots,
            image_block(d / str(sheet["sheet"])),
            {"type": "text", "text": f"Rows on this sheet, top to bottom:\n{rows}"},
        ]
        got = ask(client, usage, system, content, SCHEMA, tools, lambda _name, x: zoom(ids, x), args.max_zooms)
        found = {int(x["id"]): x for x in got["rows"] if int(x["id"]) in ids}
        for i in ids:
            answers[i] = found.get(i, {"id": i, "strikes": [], "unclear": True})

    with ThreadPoolExecutor(args.workers) as pool:
        list(pool.map(label, sheets))
    with (d / "decisions.jsonl").open("w") as f:
        for i in sorted(answers):
            a = answers[i]
            strikes = [
                {"hand": s["hand"], "slot": s["slot"], **({"kind": "feint"} if s["kind"] == "feint" else {})}
                for s in a["strikes"]  # type: ignore[union-attr]
            ]
            f.write(json.dumps({"id": i, "strikes": strikes, **({"unclear": True} if a["unclear"] else {})}) + "\n")
    report = usage.report(max_zooms=args.max_zooms, rows=len(answers))
    (d / "api_usage.json").write_text(json.dumps(report, indent=1))
    print(json.dumps(report))


if __name__ == "__main__":
    main()
