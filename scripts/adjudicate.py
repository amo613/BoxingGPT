"""Label cleaning: a third, close look at disputed strikes only.

`make` collects the disputes of one labelled round, either between two
independent labellings (`--other`) or between the labels and a teacher model
(`--teacher`: confident detections without a label, labels the teacher finds
very unlikely), and renders them as dispute rows (12 crops 0.05 s apart, the
yellow crop is the moment in question, crops twice as large as full rows).
`apply` turns the decisions into a cleaned label file in the set `clean`.

    uv run python scripts/adjudicate.py make --labels <label.json> [--other <label.json>] [--teacher <file.pt>]
    uv run python scripts/adjudicate.py apply --review-dir <dir>
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np

from boxinggpt_ml.data.fighters import load_fighters, resample_30hz
from boxinggpt_ml.data.review import Item, render, save_items
from boxinggpt_ml.env import ROOT, load_env

HANDS = ("left", "right")
TOL = 0.25


def strikes(lab: dict[str, object]) -> list[tuple[float, int, int]]:
    items = lab["strikes"]
    assert isinstance(items, list)
    return [(float(s["t_s"]), 0 if s["group"] == "A" else 1, 0 if s["hand"] == "left" else 1) for s in items]


def reviewed(lab: dict[str, object], t: float, g: int) -> bool:
    by: dict[str, list[list[float]]] = lab.get("reviewed_windows_by_group") or {  # type: ignore[assignment]
        "A": lab["reviewed_windows"],
        "B": lab["reviewed_windows"],
    }
    windows = by["AB"[g]]
    return any(a <= t <= b for a, b in windows)


def disputes_two(a: dict[str, object], b: dict[str, object]) -> list[dict[str, object]]:
    """Strikes only one labelling has, and matched strikes with different hands."""
    ea, eb = strikes(a), strikes(b)
    used_b: set[int] = set()
    out: list[dict[str, object]] = []
    for t, g, h in ea:
        if not reviewed(b, t, g):
            continue
        best = min(
            (j for j, (tb, gb, _) in enumerate(eb) if j not in used_b and gb == g and abs(tb - t) <= TOL),
            key=lambda j: abs(eb[j][0] - t),
            default=None,
        )
        if best is None:
            out.append({"t": t, "g": g, "hands": [HANDS[h]], "why": "only_first"})
        else:
            used_b.add(best)
            if eb[best][2] != h:
                out.append({"t": (t + eb[best][0]) / 2, "g": g, "hands": list(HANDS), "why": "hand"})
    for j, (t, g, h) in enumerate(eb):
        if j not in used_b and reviewed(a, t, g):
            out.append({"t": t, "g": g, "hands": [HANDS[h]], "why": "only_second"})
    return out


def disputes_teacher(lab: dict[str, object], teacher: Path, ml_root: Path) -> list[dict[str, object]]:
    """Confident teacher detections without a label, and labels the teacher finds very unlikely."""
    import torch

    from boxinggpt_ml.data.strike_dataset import PAD_S, Round
    from boxinggpt_ml.eval.strikes import extract
    from boxinggpt_ml.train.strike_spotter import predict_all

    model = torch.load(teacher, weights_only=False).cpu().eval()
    f = load_fighters(ml_root / "runs" / str(lab["bout_video_id"]), str(lab["analysis_groups_key"]))
    t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])  # type: ignore[arg-type]
    seq = resample_30hz(f, t0 - PAD_S, t1 + PAD_S)
    rev = np.stack([[reviewed(lab, float(t), g) for g in range(2)] for t in seq.t])
    rd = Round("", "", 0, seq, np.zeros((len(seq.t), 2, 4), np.float32), [], rev, t0, t1)
    probs, _ = predict_all(model, rd)
    ev = extract(probs, seq.t, 0.6, rev)
    labelled = strikes(lab)
    out: list[dict[str, object]] = []
    for e in ev:
        if not any(g == e.fighter and abs(t - e.t) <= 0.3 for t, g, _ in labelled):
            out.append({"t": e.t, "g": e.fighter, "hands": [HANDS[e.hand]], "why": "teacher_only"})
    for t, g, h in labelled:
        i = int(np.clip(np.searchsorted(seq.t, t), 0, len(seq.t) - 1))
        a, b = max(0, i - 6), min(len(seq.t), i + 7)
        if probs[a:b, g].max() < 0.05:
            out.append({"t": t, "g": g, "hands": [HANDS[h]], "why": "label_unlikely"})
    return out


def make(args: argparse.Namespace) -> None:
    env = load_env()
    lab = json.loads(args.labels.read_text())
    if args.other is not None:
        found = disputes_two(lab, json.loads(args.other.read_text()))
    else:
        found = disputes_teacher(lab, args.teacher, env.ml_data_root)
    vid = str(lab["bout_video_id"])
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    items = []
    for k, d in enumerate(sorted(found, key=lambda d: float(d["t"]))):  # type: ignore[arg-type]
        t = round(float(d["t"]), 3)  # type: ignore[arg-type]
        times = [round(t + 0.05 * j, 3) for j in range(-5, 7)]
        items.append(Item(k, "dispute", int(d["g"]), t, times[0], times[-1], times, list(d["hands"])))  # type: ignore[arg-type]
    out = env.ml_data_root / "review" / vid / f"r{lab['round']}_adjudicate"
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, 4, 200)
    why = [d["why"] for d in sorted(found, key=lambda d: float(d["t"]))]  # type: ignore[arg-type]
    save_items(out / "items.json", items, {"labels": str(args.labels), "video_id": vid, "why": why})
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    print(json.dumps({"out": str(out), "disputes": len(items), "sheets": len(sheets)}))


def apply(args: argparse.Namespace) -> None:
    meta_items = json.loads((args.review_dir / "items.json").read_text())
    meta, items = meta_items["meta"], {it["id"]: it for it in meta_items["items"]}
    src = Path(str(meta["labels"]))
    lab = json.loads(src.read_text())
    decisions = [json.loads(x) for x in (args.review_dir / "decisions.jsonl").read_text().splitlines() if x.strip()]
    keep = list(lab["strikes"])
    feints = list(lab.get("feints", []))
    why = list(meta.get("why", []))
    added = removed = changed = 0
    for d in decisions:
        it = items[d["id"]]
        g, tc = "AB"[it["fighter"]], float(it["t_center"])
        asked = list(it["hands"])

        def closest(hands: list[str], g: str = g, tc: float = tc) -> dict[str, object] | None:
            near = [s for s in keep if s["group"] == g and s["hand"] in hands and abs(float(s["t_s"]) - tc) <= TOL]
            return min(near, key=lambda s: abs(float(s["t_s"]) - tc), default=None)

        if d.get("punch"):
            t = round(float(it["frame_times"][int(d.get("slot", 5))]), 3)
            hand = str(d.get("hand", asked[0]))
            # A hand dispute changes the one disputed punch; otherwise the punch
            # of the decided hand is moved onto the decided onset or added.
            target = closest(list(HANDS)) if why and why[d["id"]] == "hand" else closest([hand])
            if target is None:
                keep.append(
                    {
                        "t_s": t,
                        "group": g,
                        "hand": hand,
                        "limb": None,
                        "technique": None,
                        "target": None,
                        "outcome": None,
                        "impact_rating": None,
                    }
                )
                added += 1
            else:
                if target["hand"] != hand:
                    target["hand"], target["limb"] = hand, None
                target["t_s"] = t
                changed += 1
        else:
            target = closest(asked)
            if target is not None:
                keep.remove(target)
                removed += 1
            if d.get("feint") and "feints" in lab:
                feints.append({"t_s": round(tc, 3), "group": g, "hand": d.get("hand", asked[0])})
    lab["strikes"] = sorted(keep, key=lambda s: float(s["t_s"]))
    if "feints" in lab:
        lab["feints"] = sorted(feints, key=lambda s: float(s["t_s"]))
    lab["labeled_by"] = f"{lab.get('labeled_by', 'claude')}+adjudication"
    lab["cleaned"] = {"disputes": len(decisions), "added": added, "removed": removed, "changed": changed}
    out = ROOT / "data/labels/strikes/clean" / src.parent.name / src.name
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(json.dumps({"out": str(out), **lab["cleaned"], "strikes": len(lab["strikes"])}))


def main() -> None:
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("make")
    m.add_argument("--labels", type=Path, required=True)
    g = m.add_mutually_exclusive_group(required=True)
    g.add_argument("--other", type=Path)
    g.add_argument("--teacher", type=Path)
    a = sub.add_parser("apply")
    a.add_argument("--review-dir", type=Path, required=True)
    args = ap.parse_args()
    make(args) if args.cmd == "make" else apply(args)


if __name__ == "__main__":
    main()
