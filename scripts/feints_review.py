"""Feints reviewed at the moments that look almost like a punch.

`make` takes the published strike model (ONNX) over a labelled round and keeps its
peaks between `--low` and the model threshold (punch-like movements it did not call a
punch) that have no labelled strike of that fighter within 0.4 s; they are rendered as
candidate rows (8 crops from 0.3 s before to 0.4 s after) into
`review/<video>/r<round>_<name>/`. A reviewer writes `decisions.jsonl` there, one line
per row: `{"id": 3, "kind": "feint", "hand": "left", "slot": 2}` with kind `feint`,
`punch` (a thrown punch the labels miss) or `none`. `apply` writes a copy of the label
file with the decided feints (`feints`) into `--set` and lists the punches found as
`missed_punches` for a later decision; the source label file is never changed.

    uv run python scripts/feints_review.py make --labels <label.json> --model <strike-spotter dir> \
        [--name feints52]
    uv run python scripts/feints_review.py apply --labels <label.json> --set <label set> [--name feints52]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

import numpy as np

from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.review import Item, render, save_items
from boxinggpt_ml.env import ROOT, load_env

OFFSETS = [round(-0.3 + 0.1 * j, 1) for j in range(8)]
HANDS = ("left", "right")
NEAR_S = 0.4


def review_dir(lab: dict[str, Any], name: str) -> Path:
    return load_env().ml_data_root / "review" / str(lab["bout_video_id"]) / f"r{lab['round']}_{name}"


def candidates(label_file: Path, model: Path, low: float) -> list[tuple[float, int, int, float]]:
    """(time, fighter, hand, peak) of model peaks in [low, tau) without a labelled strike nearby."""
    import onnxruntime as ort

    from boxinggpt_ml.data.strike_dataset import load_round, round_features
    from boxinggpt_ml.data.strike_features import window_at
    from boxinggpt_ml.eval.strikes import extract

    meta = json.loads((model / "model.json").read_text())
    pre = meta["preprocessing"]
    tau = float(pre["params"]["tau"])
    window = round(float(pre["window_s"]) * float(pre["params"]["rate_hz"]))
    look = round(float(pre["params"]["lookahead_steps"]))
    sess = ort.InferenceSession(str(model / "model.onnx"), providers=["CPUExecutionProvider"])
    rd = load_round(label_file, load_env().ml_data_root, "")
    feat = round_features(rd)
    probs = np.zeros((feat.shape[0], 2, 2), np.float32)
    for i in range(feat.shape[0]):
        probs[i] = np.asarray(sess.run(["probs"], {"x": window_at(feat, i, window, look)[None]})[0])[0]
    ev = extract(probs, rd.seq.t, low, rd.reviewed & rd.seq.live[:, None])
    labelled = [(t, g) for t, g, _ in rd.onsets]
    return [
        (e.t, e.fighter, e.hand, e.peak)
        for e in ev
        if e.peak < tau and not any(g == e.fighter and abs(t - e.t) <= NEAR_S for t, g in labelled)
    ]


def make(path: Path, model: Path, name: str, low: float) -> None:
    env = load_env()
    lab = json.loads(path.read_text())
    out = review_dir(lab, name)
    if (out / "sheets.json").exists():
        print(json.dumps({"out": str(out), "exists": True}))
        return
    found = candidates(path, model, low)
    vid = str(lab["bout_video_id"])
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    items = [
        Item(
            n,
            "candidate",
            g,
            round(t, 3),
            t + OFFSETS[0],
            t + OFFSETS[-1],
            [round(t + o, 3) for o in OFFSETS],
            [HANDS[h]],
            p,
        )
        for n, (t, g, h, p) in enumerate(sorted(found))
    ]
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, 4, 300) if items else []
    out.mkdir(parents=True, exist_ok=True)
    save_items(out / "items.json", items, {"labels": str(path), "video_id": vid})
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    print(json.dumps({"out": str(out), "candidates": len(items), "sheets": len(sheets)}))


def apply(path: Path, label_set: str, name: str, by: str) -> None:
    lab = json.loads(path.read_text())
    d = review_dir(lab, name)
    items = {it["id"]: it for it in json.loads((d / "items.json").read_text())["items"]}
    dec = [json.loads(x) for x in (d / "decisions.jsonl").read_text().splitlines() if x.strip()] if items else []
    if sorted(int(x["id"]) for x in dec) != sorted(items):
        raise SystemExit(f"{d}: {len(dec)} decisions for {len(items)} rows")
    feints: list[dict[str, Any]] = []
    missed: list[dict[str, Any]] = []
    for x in dec:
        it = items[int(x["id"])]
        if x.get("kind") not in ("feint", "punch"):
            continue
        t = round(float(it["frame_times"][int(x.get("slot", 3))]), 3)
        entry: dict[str, Any] = {
            "t_s": t,
            "group": "AB"[int(it["fighter"])],
            "hand": str(x.get("hand", it["hands"][0])),
        }
        (feints if x["kind"] == "feint" else missed).append(entry)
    lab["feints"] = sorted(feints, key=lambda e: e["t_s"])
    lab["feints_by"] = by
    lab["missed_punches"] = sorted(missed, key=lambda e: e["t_s"])
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / path.name
    if out.resolve() == path.resolve():
        raise SystemExit(f"refusing to overwrite the source labels {path}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(json.dumps({"out": str(out), "rows": len(items), "feints": len(feints), "missed_punches": len(missed)}))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["make", "apply"])
    ap.add_argument("--labels", type=Path, required=True)
    ap.add_argument("--model", type=Path, help="published strike-spotter folder (make)")
    ap.add_argument("--low", type=float, default=0.15, help="lowest model peak that counts as punch-like (make)")
    ap.add_argument("--name", default="feints52", help="review folder suffix r<round>_<name>")
    ap.add_argument("--set", help="label set of the copy (apply)")
    ap.add_argument("--by", default="claude review", help="who decided (apply)")
    args = ap.parse_args()
    if args.cmd == "make":
        if args.model is None:
            raise SystemExit("--model is required for make")
        make(args.labels, args.model.expanduser(), args.name, args.low)
    else:
        if not args.set:
            raise SystemExit("--set is required for apply")
        apply(args.labels, args.set, args.name, args.by)


if __name__ == "__main__":
    main()
