"""Round events (knockdown, standing count, clinch, referee break and pause) through the Claude API.

Renders overview sheets of the round (both fighters, one crop every 0.5 s)
into `review/<video>/r<round>_events/`, asks the model sheet by sheet (review
guide, section round events) and writes the merged events into the label
file as `events`: `{"type", "t_from_s", "t_to_s", "group" (A, B or null),
"pause_reason" (pauses only)}`.

    uv run python scripts/events_via_api.py --labels data/labels/strikes/<set>/<video>/<round>.json ...
    uv run python scripts/events_via_api.py --set v2 [--model claude-opus-5-5]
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

STEP_S = 0.5
PER_ROW = 6
ROWS_PER_SHEET = 4
TYPES = ["knockdown", "standing_count", "clinch", "referee_break", "referee_pause"]
MERGE_GAP_S = 1.0  # spans of one type closer than this (also across sheets) are one event

SCHEMA: Any = {
    "type": "object",
    "properties": {
        "events": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "type": {"type": "string", "enum": TYPES},
                    "from_s": {"type": "number"},
                    "to_s": {"type": "number"},
                    "fighter": {"type": "string", "enum": ["A", "B", "none"]},
                    "pause_reason": {"type": "string", "enum": ["other", "doctor", "none"]},
                },
                "required": ["type", "from_s", "to_s", "fighter", "pause_reason"],
                "additionalProperties": False,
            },
        }
    },
    "required": ["events"],
    "additionalProperties": False,
}

TASK = """You mark events in boxing video for an event detection model. Precision matters: your answers
become training and test labels. Follow the section "Round events" of the guide below.

Each sheet shows rows of crops of both fighters, one crop every 0.5 s with its video time. List every
knockdown, standing count, clinch, referee break and referee pause on this sheet with first and last
time; an empty list when there is none. An event running over the sheet edge ends at the last crop.

GUIDE:
"""


def merge(events: list[dict[str, Any]]) -> list[dict[str, Any]]:
    out: list[dict[str, Any]] = []
    for e in sorted(events, key=lambda e: (e["type"], e["group"] or "", e["t_from_s"])):
        last = out[-1] if out else None
        if (
            last is not None
            and last["type"] == e["type"]
            and last["group"] == e["group"]
            and e["t_from_s"] - last["t_to_s"] <= MERGE_GAP_S
        ):
            last["t_to_s"] = max(last["t_to_s"], e["t_to_s"])
        else:
            out.append(dict(e))
    return sorted(out, key=lambda e: e["t_from_s"])


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--labels", nargs="*", default=[])
    ap.add_argument("--set", help="all rounds of a label set")
    ap.add_argument("--model", default="claude-opus-5-5")
    ap.add_argument("--effort", default="high")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--redo", action="store_true")
    args = ap.parse_args()
    env = load_env()
    client = make_client()
    usage = Usage(args.model, args.effort)
    system = TASK + (ROOT / "docs/review_guide.md").read_text()
    paths = (
        [Path(p) for p in args.labels]
        if args.labels
        else sorted((ROOT / "data/labels/strikes" / args.set).glob("*/*.json"))
    )
    done = 0
    for path in paths:
        lab = json.loads(path.read_text())
        if "events" in lab and not args.redo:
            continue
        vid = str(lab["bout_video_id"])
        f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
        t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])
        times = [round(t0 + STEP_S * j, 2) for j in range(int((t1 - t0) / STEP_S) + 1)]
        items = [
            Item(n, "overview", -1, -1.0, times[a], times[min(a + PER_ROW, len(times)) - 1], times[a : a + PER_ROW])
            for n, a in enumerate(range(0, len(times), PER_ROW))
        ]
        if len(items[-1].frame_times) < PER_ROW:  # rows on a sheet need the same width
            items[-1].frame_times += [items[-1].frame_times[-1]] * (PER_ROW - len(items[-1].frame_times))
        out = env.ml_data_root / "review" / vid / f"r{lab['round']}_events"
        sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, ROWS_PER_SHEET, 400)
        found: list[dict[str, Any]] = []

        def one(sheet: dict[str, object], out: Path = out, found: list[dict[str, Any]] = found) -> None:
            got = ask(client, usage, system, [image_block(out / str(sheet["sheet"]))], SCHEMA)
            for e in got["events"]:
                found.append(
                    {
                        "type": e["type"],
                        "t_from_s": round(float(e["from_s"]), 2),
                        "t_to_s": round(max(float(e["from_s"]), float(e["to_s"])), 2),
                        "group": None if e["fighter"] == "none" else e["fighter"],
                        **({"pause_reason": e["pause_reason"]} if e["type"] == "referee_pause" else {}),
                    }
                )

        with ThreadPoolExecutor(args.workers) as pool:
            list(pool.map(one, sheets))
        lab["events"] = merge(found)
        lab["events_by"] = f"{args.model} api"
        path.write_text(json.dumps(lab, indent=1) + "\n")
        done += 1
        counts = {t: sum(1 for e in lab["events"] if e["type"] == t) for t in TYPES}
        print(json.dumps({"labels": str(path), **counts, "cost_usd": round(usage.cost(), 2)}), flush=True)
    print(json.dumps(usage.report(rounds=done)))


if __name__ == "__main__":
    main()
