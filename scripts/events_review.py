"""Round events (knockdown, standing count, clinch, referee break and pause) reviewed sheet by sheet.

`make` renders the overview sheets of a labelled round (both fighters, one crop every
0.5 s, review guide section "Round events") into `review/<video>/r<round>_<name>/`. A
reviewer writes `decisions.jsonl` there, one line per sheet:
`{"sheet": "sheet_003.jpg", "events": [{"type": "clinch", "from_s": 61.5, "to_s": 63.0,
"fighter": "none", "pause_reason": "none"}]}`. `apply` merges the events (one type and
fighter closer than 1 s is one event) into a copy of the label file in the set `--set`;
the source label file is never changed.

    uv run python scripts/events_review.py make --labels data/labels/strikes/<set>/<video>/<round>.json \
        [--name events52]
    uv run python scripts/events_review.py apply --labels <same file> --set <label set> [--name events52] [--by model]

Second look at knockdowns and standing counts: `spots-make --spots <json>` renders one sheet per
spot (both fighters, a crop every 0.25 s from 1.5 s before to 4.5 s after the spot) into
`r<round>_<name>`; the reviewer writes one line per sheet: `{"sheet": "sheet_000.jpg", "kind":
"knockdown", "fighter": "A", "from_s": 121.0, "to_s": 125.5}` with kind `knockdown`,
`standing_count`, `slip` or `none`. `spots-apply` replaces the knockdowns and standing counts
around each spot by that decision (an unclear one keeps the first look) in a copy in `--set`.

    uv run python scripts/events_review.py spots-make --labels <file with events> --spots <json> --name kdcheck
    uv run python scripts/events_review.py spots-apply --labels <same file> --set <label set> --name kdcheck
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.review import Item, render
from boxinggpt_ml.env import ROOT, load_env

STEP_S = 0.5
PER_ROW = 6
ROWS_PER_SHEET = 4
TYPES = ["knockdown", "standing_count", "clinch", "referee_break", "referee_pause"]
MERGE_GAP_S = 1.0  # spans of one type and fighter closer than this (also across sheets) are one event


def review_dir(lab: dict[str, Any], name: str) -> Path:
    return load_env().ml_data_root / "review" / str(lab["bout_video_id"]) / f"r{lab['round']}_{name}"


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


def make(path: Path, name: str) -> None:
    env = load_env()
    lab = json.loads(path.read_text())
    vid = str(lab["bout_video_id"])
    out = review_dir(lab, name)
    if (out / "sheets.json").exists():
        print(json.dumps({"out": str(out), "exists": True}))
        return
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])
    times = [round(t0 + STEP_S * j, 2) for j in range(int((t1 - t0) / STEP_S) + 1)]
    items = [
        Item(n, "overview", -1, -1.0, times[a], times[min(a + PER_ROW, len(times)) - 1], times[a : a + PER_ROW])
        for n, a in enumerate(range(0, len(times), PER_ROW))
    ]
    if len(items[-1].frame_times) < PER_ROW:  # rows on a sheet need the same width
        items[-1].frame_times += [items[-1].frame_times[-1]] * (PER_ROW - len(items[-1].frame_times))
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, ROWS_PER_SHEET, 400)
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    print(json.dumps({"out": str(out), "sheets": len(sheets)}))


def apply(path: Path, label_set: str, name: str, by: str) -> None:
    lab = json.loads(path.read_text())
    d = review_dir(lab, name)
    sheets = json.loads((d / "sheets.json").read_text())
    lines = [json.loads(x) for x in (d / "decisions.jsonl").read_text().splitlines() if x.strip()]
    got = {str(x["sheet"]) for x in lines}
    missing = [str(s["sheet"]) for s in sheets if str(s["sheet"]) not in got]
    if missing:
        raise SystemExit(f"{d}: no decision for {len(missing)} sheets, first {missing[0]}")
    found: list[dict[str, Any]] = []
    for x in lines:
        for e in x["events"]:
            if e["type"] not in TYPES:
                continue
            found.append(
                {
                    "type": e["type"],
                    "t_from_s": round(float(e["from_s"]), 2),
                    "t_to_s": round(max(float(e["from_s"]), float(e["to_s"])), 2),
                    "group": None if e.get("fighter", "none") == "none" else e["fighter"],
                    **({"pause_reason": e.get("pause_reason", "other")} if e["type"] == "referee_pause" else {}),
                }
            )
    lab["events"] = merge(found)
    lab["events_by"] = by
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / path.name
    if out.resolve() == path.resolve():
        raise SystemExit(f"refusing to overwrite the source labels {path}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(json.dumps({"out": str(out), **{t: sum(1 for e in lab["events"] if e["type"] == t) for t in TYPES}}))


SPOT_BEFORE_S, SPOT_STEP_S, SPOT_ROWS = 1.5, 0.25, 4


def spots_make(path: Path, spots: list[dict[str, Any]], name: str) -> None:
    """One sheet per spot `{"t": seconds, "why": text}`."""
    env = load_env()
    lab = json.loads(path.read_text())
    vid = str(lab["bout_video_id"])
    out = review_dir(lab, name)
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    items: list[Item] = []
    for sp in spots:
        t0 = float(sp["t"]) - SPOT_BEFORE_S
        for r in range(SPOT_ROWS):
            times = [round(t0 + SPOT_STEP_S * (r * PER_ROW + j), 2) for j in range(PER_ROW)]
            items.append(Item(len(items), "overview", -1, -1.0, times[0], times[-1], times))
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, SPOT_ROWS, 400)
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    (out / "spots.json").write_text(
        json.dumps([dict(sp, sheet=str(sh["sheet"])) for sp, sh in zip(spots, sheets, strict=True)])
    )
    print(json.dumps({"out": str(out), "spots": len(spots)}))


def spots_apply(path: Path, label_set: str, name: str, by: str) -> None:
    lab = json.loads(path.read_text())
    d = review_dir(lab, name)
    spots = {str(x["sheet"]): x for x in json.loads((d / "spots.json").read_text())}
    dec = {
        str(x["sheet"]): x
        for x in (json.loads(y) for y in (d / "decisions.jsonl").read_text().splitlines() if y.strip())
    }
    if set(dec) != set(spots):
        raise SystemExit(f"{d}: {len(dec)} decisions for {len(spots)} spots")
    events: list[dict[str, Any]] = list(lab["events"])
    changed = 0
    for sheet, sp in spots.items():
        x = dec[sheet]
        if x.get("unclear"):
            continue
        a, b = float(sp["t"]) - SPOT_BEFORE_S, float(sp["t"]) + SPOT_ROWS * PER_ROW * SPOT_STEP_S - SPOT_BEFORE_S
        old = [
            e
            for e in events
            if e["type"] in ("knockdown", "standing_count") and e["t_from_s"] <= b and e["t_to_s"] >= a
        ]
        for e in old:
            events.remove(e)
        if x["kind"] in ("knockdown", "standing_count"):
            end = max([float(x["to_s"])] + [e["t_to_s"] for e in old])
            group = None if x.get("fighter", "none") == "none" else x["fighter"]
            events.append(
                {"type": x["kind"], "t_from_s": round(float(x["from_s"]), 2), "t_to_s": round(end, 2), "group": group}
            )
        changed += 1
    lab["events"] = merge(events)
    lab["events_checked_by"] = by
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / path.name
    if out.resolve() == path.resolve():
        raise SystemExit(f"refusing to overwrite the source labels {path}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(
        json.dumps(
            {"out": str(out), "spots": len(spots), "decided": changed}
            | {t: sum(1 for e in lab["events"] if e["type"] == t) for t in ("knockdown", "standing_count")}
        )
    )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["make", "apply", "spots-make", "spots-apply"])
    ap.add_argument("--spots", type=Path, help="json list of {t, why} (spots-make)")
    ap.add_argument("--labels", type=Path, required=True)
    ap.add_argument("--name", default="events52", help="review folder suffix r<round>_<name>")
    ap.add_argument("--set", help="label set of the copy (apply)")
    ap.add_argument("--by", default="claude review", help="who decided the events (model)")
    args = ap.parse_args()
    if args.cmd == "make":
        make(args.labels, args.name)
    elif args.cmd == "spots-make":
        spots_make(args.labels, json.loads(Path(args.spots).read_text()), args.name)
    elif args.cmd == "spots-apply":
        spots_apply(args.labels, str(args.set), args.name, args.by)
    else:
        if not args.set:
            raise SystemExit("--set is required for apply")
        apply(args.labels, args.set, args.name, args.by)


if __name__ == "__main__":
    main()
