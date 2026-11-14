"""One F1 table for the punch attributes: the published model on the test rounds, and on rounds
with a second independent labelling the second labeller against the same labels (the ceiling).

Per attribute:
- technique: macro F1 over the five techniques; `straight` folds jab and cross into one class
- target: macro F1 over head and body
- landed: F1 of "landed" (clean or partial) against "not landed" (blocked, parried, missed), on
  punches whose labelled outcome is known; the model as published (landed is its most likely
  outcome) and with the best threshold on its landed probability (an upper bound)
- impact: macro F1 over low, medium, high on punches labelled as landed with a rating

A second labelling is a review folder `r<round>_<name>` of `attributes_review.py make` with
`decisions.jsonl`; its "unclear" or "unknown" counts as no answer (a miss).

    uv run python scripts/f1_report.py --dataset data/datasets/strike_v6.json --attr-set attr_gold_v2 \
        --model ~/BoxingGPT-data/models/strike-attributes/2 --second attr_opus
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

import numpy as np
import onnxruntime as ort

from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.train.strike_attributes import IMPACTS, OUTCOMES, TARGETS, TECHNIQUES, inputs, load

LANDED = {"landed_clean", "landed_partial"}
NOT_LANDED = {"blocked", "parried", "missed"}
STRAIGHT = {"jab": "straight", "cross": "straight"}


def macro_f1(true: list[str], pred: list[str | None], classes: list[str]) -> float | None:
    """Macro F1 over the classes that occur in `true`; a `None` prediction is a miss."""
    f1s = []
    for c in classes:
        tp = sum(t == c and p == c for t, p in zip(true, pred, strict=True))
        fp = sum(t != c and p == c for t, p in zip(true, pred, strict=True))
        fn = sum(t == c and p != c for t, p in zip(true, pred, strict=True))
        if tp + fn > 0:
            f1s.append(2 * tp / max(2 * tp + fp + fn, 1))
    return round(float(np.mean(f1s)), 3) if f1s else None


def binary_f1(true: list[bool], pred: list[bool]) -> float | None:
    tp = sum(t and p for t, p in zip(true, pred, strict=True))
    fp = sum(p and not t for t, p in zip(true, pred, strict=True))
    fn = sum(t and not p for t, p in zip(true, pred, strict=True))
    return round(2 * tp / max(2 * tp + fp + fn, 1), 3) if true else None


def best_f1(true: list[bool], score: list[float]) -> float | None:
    if not true:
        return None
    return max(binary_f1(true, [s >= th for s in score]) or 0.0 for th in sorted(set(score)))


def family(s: dict[str, Any]) -> str | None:
    """Straight, hook, uppercut or overhand of a labelled or predicted strike."""
    f = s.get("technique_family") or s.get("technique")
    return None if f is None else STRAIGHT.get(str(f), str(f))


def compare(dataset: Path, set_a: str, set_b: str) -> dict[str, Any]:
    """F1 of label set `set_b` against `set_a` on the rounds of the dataset that both have."""
    ds = json.loads((ROOT / dataset).read_text())
    gold: list[dict[str, Any]] = []
    pred: list[dict[str, Any]] = []
    rounds = []
    for e in ds["rounds"]:
        lab = Path(e["labels"])
        fa = ROOT / "data/labels/strikes" / set_a / lab.parent.name / lab.name
        fb = ROOT / "data/labels/strikes" / set_b / lab.parent.name / lab.name
        if fa.exists() and fb.exists():
            sa, sb = json.loads(fa.read_text())["strikes"], json.loads(fb.read_text())["strikes"]
            if [x["t_s"] for x in sa] != [x["t_s"] for x in sb]:
                continue  # another strike list: no punch to punch comparison
            gold += sa
            pred += sb
            rounds.append(f"{lab.parent.name[:8]} r{lab.stem}")
    return {"rounds": rounds, "set_a": set_a, "set_b": set_b, **table(gold, pred)}


def table(gold: list[dict[str, Any]], pred: list[dict[str, Any]], score: list[float] | None = None) -> dict[str, Any]:
    """F1 per attribute of `pred` against `gold` (lists of strikes with the same order)."""
    out: dict[str, Any] = {"punches": len(gold)}
    idx = [i for i, g in enumerate(gold) if g.get("technique") in TECHNIQUES]
    t_true: list[str] = [str(gold[i]["technique"]) for i in idx]
    t_pred = [pred[i].get("technique") for i in idx]
    out["technique_f1"] = macro_f1(t_true, t_pred, TECHNIQUES)
    fam = sorted(set(STRAIGHT.get(t, t) for t in TECHNIQUES))
    idx = [i for i, g in enumerate(gold) if family(g) in fam]
    out["technique_family_f1"] = macro_f1([str(family(gold[i])) for i in idx], [family(pred[i]) for i in idx], fam)
    idx = [i for i, g in enumerate(gold) if g.get("target") in TARGETS]
    out["target_f1"] = macro_f1([gold[i]["target"] for i in idx], [pred[i].get("target") for i in idx], TARGETS)
    idx = [i for i, g in enumerate(gold) if g.get("outcome") in LANDED | NOT_LANDED]
    l_true = [gold[i]["outcome"] in LANDED for i in idx]
    out["landed_f1"] = binary_f1(l_true, [pred[i].get("outcome") in LANDED for i in idx])
    if score is not None:
        out["landed_f1_best_threshold"] = best_f1(l_true, [score[i] for i in idx])
    out["landed_labelled"] = len(idx)
    idx = [i for i, g in enumerate(gold) if g.get("outcome") in LANDED and g.get("impact_rating") in IMPACTS]
    out["impact_f1"] = macro_f1(
        [gold[i]["impact_rating"] for i in idx], [pred[i].get("impact_rating") for i in idx], IMPACTS
    )
    out["impact_rated"] = len(idx)
    return out


def second(lab_file: Path, name: str) -> list[dict[str, Any]] | None:
    """Strikes of a second labelling in the order of the label file, or None without it."""
    lab = json.loads(lab_file.read_text())
    d = load_env().ml_data_root / "review" / str(lab["bout_video_id"]) / f"r{lab['round']}_{name}"
    f = d / "decisions.jsonl"
    if not f.exists():
        return None
    dec = {int(x["id"]): x for x in (json.loads(y) for y in f.read_text().splitlines() if y.strip())}
    out = []
    for n in range(len(lab["strikes"])):
        x = dec.get(n, {})
        out.append(
            {
                "technique": x.get("technique") if x.get("technique") in TECHNIQUES else None,
                "target": x.get("target") if x.get("target") in TARGETS else None,
                "outcome": x.get("outcome"),
                "impact_rating": x.get("impact") if x.get("impact") in IMPACTS else None,
            }
        )
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, default=Path("data/datasets/strike_v6.json"))
    ap.add_argument("--attr-set", default="attr_gold_v2")
    ap.add_argument("--model", type=Path, help="published strike-attributes folder")
    ap.add_argument("--second", default="attr_opus", help="review folder name of the second labelling")
    ap.add_argument("--compare", nargs=2, metavar=("SET_A", "SET_B"), help="only compare two label sets")
    args = ap.parse_args()
    if args.compare:
        print(json.dumps(compare(args.dataset, *args.compare), indent=1))
        return
    if args.model is None:
        raise SystemExit("--model is required unless --compare is given")
    sess = ort.InferenceSession(str(args.model.expanduser() / "model.onnx"), providers=["CPUExecutionProvider"])
    rounds, punches = load(args.dataset, args.attr_set, "test")
    by_file: dict[str, list[tuple[int, dict[str, Any], float]]] = {}
    for p in punches:
        x, _ = inputs(rounds, [p], None)
        tech, targ, outc, imp = (
            np.asarray(v) for v in sess.run(["technique", "target", "outcome", "impact"], {"x": x})
        )
        pred = {
            "technique": TECHNIQUES[int(tech[0].argmax())],
            "target": TARGETS[int(targ[0].argmax())],
            "outcome": OUTCOMES[int(outc[0].argmax())],
            "impact_rating": IMPACTS[int(imp[0].argmax())],
        }
        by_file.setdefault(p.src, []).append((p.idx, pred, float(outc[0][0] + outc[0][1])))
    gold_all: list[dict[str, Any]] = []
    pred_all: list[dict[str, Any]] = []
    score_all: list[float] = []
    fair: dict[str, dict[str, Any]] = {}
    for src, rows in sorted(by_file.items()):
        strikes = json.loads(Path(src).read_text())["strikes"]
        g = [strikes[i] for i, _, _ in rows]
        gold_all += g
        pred_all += [r for _, r, _ in rows]
        score_all += [s for _, _, s in rows]
        sec = second(Path(src), args.second)
        if sec is not None:
            s2 = [sec[i] for i, _, _ in rows]
            name = f"{Path(src).parent.name[:8]} r{Path(src).stem}"
            fair[name] = {
                "model": table(g, [r for _, r, _ in rows], [s for _, _, s in rows]),
                "second_labeller": table(g, s2),
                "model_vs_second": table(s2, [r for _, r, _ in rows]),
            }
    print(json.dumps({"test_rounds": len(by_file), "model": table(gold_all, pred_all, score_all)}, indent=1))
    if fair:
        golds: list[dict[str, Any]] = []
        preds: list[dict[str, Any]] = []
        seconds: list[dict[str, Any]] = []
        scores: list[float] = []
        for src, rows in sorted(by_file.items()):
            sec = second(Path(src), args.second)
            if sec is None:
                continue
            strikes = json.loads(Path(src).read_text())["strikes"]
            golds += [strikes[i] for i, _, _ in rows]
            preds += [r for _, r, _ in rows]
            seconds += [sec[i] for i, _, _ in rows]
            scores += [s for _, _, s in rows]
        print(
            json.dumps(
                {
                    "fair_rounds": sorted(fair),
                    "model": table(golds, preds, scores),
                    "second_labeller": table(golds, seconds),
                },
                indent=1,
            )
        )


if __name__ == "__main__":
    main()
