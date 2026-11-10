"""Score the published strike model (ONNX) against label files.

`--dataset` scores every round of one split with its own labels, the same way
training measures the test set (check that this script is right: it must give
the recorded test F1 of the model). `--pair OLD NEW` scores one round against
two labellings of it on the time both reviewed, so only the labels differ.
Rule as in training: model threshold `tau`, same fighter and hand within 0.2 s.

    M=~/BoxingGPT-data/models/strike-spotter/3
    uv run python scripts/score_labels.py --model $M --dataset data/datasets/strike_v4.json
    uv run python scripts/score_labels.py --model $M --pair OLD.json NEW.json [--pair ...]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
import onnxruntime as ort

from boxinggpt_ml.data.strike_dataset import Round, load_round, round_features
from boxinggpt_ml.data.strike_features import window_at
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.eval.strikes import extract, f1, match


def probs_of(sess: ort.InferenceSession, rd: Round, window: int, lookahead: int) -> np.ndarray:
    feat = round_features(rd)
    out = np.zeros((feat.shape[0], 2, 2), np.float32)
    for i in range(feat.shape[0]):
        res = sess.run(["probs"], {"x": window_at(feat, i, window, lookahead)[None]})
        out[i] = np.asarray(res[0])[0]
    return out


def score(probs: np.ndarray, rd: Round, reviewed: np.ndarray, tau: float) -> tuple[int, int, int]:
    """Training rule: peaks inside reviewed live time, labels inside reviewed time."""
    ev = extract(probs, rd.seq.t, tau, reviewed & rd.seq.live[:, None])
    idx = np.clip(np.searchsorted(rd.seq.t, [o[0] for o in rd.onsets]), 0, len(rd.seq.t) - 1)
    true = [o for o, i in zip(rd.onsets, idx, strict=True) if reviewed[i, o[1]]]
    tp, fp, fn, _ = match(ev, true)
    return tp, fp, fn


def line(name: str, tp: int, fp: int, fn: int) -> str:
    return f"{name:<44} labels {tp + fn:>4}  model {tp + fp:>4}  hits {tp:>4}  F1 {f1(tp, fp, fn):.3f}"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", type=Path, required=True)
    ap.add_argument("--dataset", type=Path)
    ap.add_argument("--split", default="test")
    ap.add_argument("--pair", nargs=2, type=Path, action="append", default=[])
    args = ap.parse_args()
    env = load_env()
    meta = json.loads((args.model / "model.json").read_text())
    pre = meta["preprocessing"]
    tau = float(pre["params"]["tau"])
    window = round(float(pre["window_s"]) * float(pre["params"]["rate_hz"]))
    lookahead = round(float(pre["params"]["lookahead_steps"]))
    sess = ort.InferenceSession(str(args.model / "model.onnx"))
    print(f"model {meta['name']} {meta['version']}, tau {tau}")

    if args.dataset is not None:
        ds = json.loads((ROOT / args.dataset).read_text())
        tot = np.zeros(3, int)
        for e in ds["rounds"]:
            if e["split"] != args.split:
                continue
            rd = load_round(ROOT / e["labels"], env.ml_data_root, e["kind"])
            s = score(probs_of(sess, rd, window, lookahead), rd, rd.reviewed, tau)
            tot += s
            print(line(f"{e['video_id'][:8]} r{e['round']} ({e['kind']})", *s))
        print(line(f"all {args.split} rounds", *tot))

    if args.pair:
        tot_old, tot_new = np.zeros(3, int), np.zeros(3, int)
        for old_f, new_f in args.pair:
            old = load_round(old_f, env.ml_data_root, "")
            new = load_round(new_f, env.ml_data_root, "")
            assert np.array_equal(old.seq.t, new.seq.t), f"different round windows: {old_f} {new_f}"
            both = old.reviewed & new.reviewed
            p = probs_of(sess, old, window, lookahead)
            so, sn = score(p, old, both, tau), score(p, new, both, tau)
            tot_old += so
            tot_new += sn
            name = f"{old.video_id[:8]} r{old.round}"
            print(line(f"{name} old  {old_f.parent.parent.name}", *so))
            print(line(f"{name} new  {new_f.parent.parent.name}", *sn))
        print(line("all pairs old", *tot_old))
        print(line("all pairs new", *tot_new))


if __name__ == "__main__":
    main()
