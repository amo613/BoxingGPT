"""Train `strike-spotter` v1: cross validation by video for the threshold τ and
Platt calibration, final training on all training rounds, test on the held
out rounds, ONNX export with parity check, registration in MLflow.

    uv run train-strike-spotter [--config configs/strike_spotter.yaml]
"""

from __future__ import annotations

import argparse
import json
import tempfile
import time
from pathlib import Path
from typing import Any

import mlflow
import numpy as np
import onnxruntime as ort
import torch
import yaml

from boxinggpt_ml.data.strike_dataset import Augment, Round, StrikeSamples, load_round
from boxinggpt_ml.data.strike_features import LOOKAHEAD, N_FEAT, WINDOW, features, window_at
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.eval.strikes import count_errors, extract, f1, match
from boxinggpt_ml.export.manifest import build_manifest, max_abs_diff, run_cpu, write_golden, write_manifest
from boxinggpt_ml.export.registry import next_version, register
from boxinggpt_ml.models.strike_spotter import StrikeSpotter
from boxinggpt_ml.tracking import data_version, device, git_info, start_run


def focal_bce(logits: torch.Tensor, target: torch.Tensor, weight: torch.Tensor, gamma: float) -> torch.Tensor:
    """Focal BCE on soft targets; `weight` [batch, 2] masks fighters outside reviewed time."""
    p = torch.sigmoid(logits)
    bce = torch.nn.functional.binary_cross_entropy_with_logits(logits, target, reduction="none")
    w = weight[:, :, None].expand_as(bce)
    return (bce * (target - p).abs().pow(gamma) * w).sum() / w.sum().clamp(min=1.0)


def train_model(
    rounds: list[Round], cfg: dict[str, Any], steps: int, seed: int, log_prefix: str | None
) -> StrikeSpotter:
    dev = device()
    torch.manual_seed(seed)
    m = cfg["model"]
    model = StrikeSpotter(m["channels"], tuple(m["dilations"]), m["dropout"]).to(dev)
    t = cfg["train"]
    opt = torch.optim.AdamW(model.parameters(), lr=t["lr"], weight_decay=t["weight_decay"])
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=t["lr"], total_steps=steps, pct_start=0.1)
    samples = StrikeSamples(rounds, Augment(), pos_share=t["pos_share"], seed=seed)
    model.train()
    running = 0.0
    for step in range(1, steps + 1):
        x, y, w = samples.batch(t["batch"])
        xb = torch.from_numpy(x).to(dev)
        yb = torch.from_numpy(y).to(dev)
        wb = torch.from_numpy(w).to(dev)
        loss = focal_bce(model.logits(xb), yb, wb, t["focal_gamma"])
        opt.zero_grad()
        loss.backward()
        opt.step()
        sched.step()
        running = 0.98 * running + 0.02 * float(loss.detach()) if step > 1 else float(loss.detach())
        if log_prefix is not None and step % 100 == 0:
            mlflow.log_metric(f"{log_prefix}loss", running, step=step)
            print(f"{log_prefix}step {step}/{steps} loss {running:.5f}", flush=True)
    model.eval()
    return model


@torch.no_grad()
def predict(model: StrikeSpotter, rd: Round) -> np.ndarray:
    """Probabilities [T, 2, 2] for every step of the round's sequence."""
    dev = next(model.parameters()).device
    feat = features(rd.seq.xy, rd.seq.mask)
    n = feat.shape[0]
    out = np.zeros((n, 2, 2), np.float32)
    for a in range(0, n, 1024):
        idx = range(a, min(n, a + 1024))
        x = np.stack([window_at(feat, i) for i in idx])
        out[a : a + len(idx)] = model(torch.from_numpy(x).to(dev)).cpu().numpy()
    return out


def truth(rd: Round) -> list[tuple[float, int, int]]:
    """Labelled starts inside the reviewed time of their fighter."""
    out = []
    for o in rd.onsets:
        i = int(np.clip(np.searchsorted(rd.seq.t, o[0]), 0, len(rd.seq.t) - 1))
        if rd.reviewed[i, o[1]]:
            out.append(o)
    return out


def peaks_with_truth(probs: np.ndarray, rd: Round) -> tuple[np.ndarray, np.ndarray]:
    """All peaks above 0.05 inside reviewed windows with whether they match a label."""
    ev = extract(probs, rd.seq.t, 0.05, rd.reviewed)
    _, _, _, hit = match(ev, truth(rd))
    order = sorted(ev, key=lambda e: -e.peak)
    return np.array([e.peak for e in order]), np.array(hit, bool)


def choose_tau(oof: list[tuple[np.ndarray, Round]]) -> tuple[float, float]:
    best = (0.5, -1.0)
    for tau in np.arange(0.02, 0.91, 0.02):
        tp = fp = fn = 0
        for probs, rd in oof:
            ev = extract(probs, rd.seq.t, float(tau), rd.reviewed)
            a, b, c, _ = match(ev, truth(rd))
            tp, fp, fn = tp + a, fp + b, fn + c
        score = f1(tp, fp, fn)
        if score > best[1]:
            best = (float(tau), score)
    return best


def fit_platt(oof: list[tuple[np.ndarray, Round]], tau: float) -> dict[str, float]:
    xs, ys = [], []
    for probs, rd in oof:
        pk, hit = peaks_with_truth(probs, rd)
        keep = pk > tau
        xs.append(pk[keep])
        ys.append(hit[keep])
    x = np.concatenate(xs) if xs else np.zeros(0)
    y = np.concatenate(ys).astype(np.float64) if ys else np.zeros(0)
    if len(x) < 5 or y.min() == y.max():
        return {"a": 1.0, "b": 0.0}
    z = np.log(np.clip(x, 1e-6, 1 - 1e-6) / np.clip(1 - x, 1e-6, 1))
    a, b = 1.0, 0.0
    for _ in range(500):
        p = 1 / (1 + np.exp(-(a * z + b)))
        ga, gb = np.mean((p - y) * z), np.mean(p - y)
        a, b = a - 0.5 * ga, b - 0.5 * gb
    return {"a": float(a), "b": float(b)}


def evaluate(model: StrikeSpotter, rounds: list[Round], tau: float) -> dict[str, float]:
    tp = fp = fn = 0
    errs: list[float] = []
    per_kind: dict[str, list[float]] = {}
    for rd in rounds:
        probs = predict(model, rd)
        ev = extract(probs, rd.seq.t, tau, rd.reviewed & rd.seq.live[:, None])
        true = truth(rd)
        a, b, c, _ = match(ev, true)
        tp, fp, fn = tp + a, fp + b, fn + c
        e = count_errors(ev, true)
        errs += e
        per_kind.setdefault(rd.kind, []).extend(e)
    out = {
        "event_f1": f1(tp, fp, fn),
        "event_precision": tp / max(tp + fp, 1),
        "event_recall": tp / max(tp + fn, 1),
        "count_error_mean": float(np.mean(errs)) if errs else 1.0,
        "count_error_max": float(np.max(errs)) if errs else 1.0,
        "count_within_25pct": float(np.mean([e <= 0.25 for e in errs])) if errs else 0.0,
    }
    for k, v in per_kind.items():
        out[f"count_error_mean_{k}"] = float(np.mean(v))
    return out


class Exported(torch.nn.Module):
    def __init__(self, m: StrikeSpotter) -> None:
        super().__init__()
        self.m = m

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.m(x)


def export(model: StrikeSpotter, rounds: list[Round], out: Path, cfg: dict[str, Any]) -> list[dict[str, np.ndarray]]:
    model = model.cpu().eval()
    rd = rounds[0]
    feat = features(rd.seq.xy, rd.seq.mask)
    idx = np.flatnonzero(rd.reviewed.any(axis=1))
    picks = [int(idx[len(idx) * k // 4]) for k in (1, 2, 3)] if len(idx) >= 3 else [0, 1, 2]
    feeds = [{"x": window_at(feat, i)[None]} for i in picks]
    torch.onnx.export(
        Exported(model),
        (torch.from_numpy(feeds[0]["x"]),),
        str(out / "model.onnx"),
        input_names=["x"],
        output_names=["probs"],
        opset_version=17,
        dynamo=True,
    )
    outs = run_cpu(out / "model.onnx", feeds)
    with torch.no_grad():
        for f, o in zip(feeds, outs, strict=True):
            ref = {"probs": model(torch.from_numpy(f["x"])).numpy()}
            d = max_abs_diff(ref, o)
            if d > cfg["export"]["tolerance"]:
                raise SystemExit(f"export parity failed: {d:.2e}")
    write_golden(out / "golden.npz", feeds, outs)
    return feeds


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--config", type=Path, default=ROOT / "configs" / "strike_spotter.yaml")
    ap.add_argument("--smoke", action="store_true", help="tiny run in a separate experiment, nothing registered")
    args = ap.parse_args()
    cfg = yaml.safe_load(args.config.read_text())
    env = load_env()
    ds = json.loads((ROOT / cfg["dataset"]).read_text())
    rounds_train = [
        load_round(ROOT / e["labels"], env.ml_data_root, e["kind"]) for e in ds["rounds"] if e["split"] == "train"
    ]
    rounds_test = [
        load_round(ROOT / e["labels"], env.ml_data_root, e["kind"]) for e in ds["rounds"] if e["split"] == "test"
    ]
    dvc_files = [ROOT / p for p in cfg["dvc_files"]]
    dver = data_version(dvc_files) if all(p.exists() for p in dvc_files) else "unversioned"
    if dver == "unversioned" and not args.smoke:
        raise SystemExit(
            "labels and dataset lists must be versioned with DVC first (dvc add data/labels data/datasets)"
        )
    t = cfg["train"]
    params = {
        "rounds_train": len(rounds_train),
        "rounds_test": len(rounds_test),
        "window": WINDOW,
        "lookahead": LOOKAHEAD,
        "features": N_FEAT,
        **{f"model_{k}": v for k, v in cfg["model"].items()},
        **{f"train_{k}": v for k, v in t.items()},
        "labels_train": sum(len(r.onsets) for r in rounds_train),
        "labels_test": sum(len(r.onsets) for r in rounds_test),
    }
    started = time.time()
    experiment = "strike-spotter-smoke" if args.smoke else "strike-spotter"
    with start_run(experiment, "strike-spotter-v1", params, dver) as run:
        videos = sorted({r.video_id for r in rounds_train})
        folds = [videos[k :: t["cv_folds"]] for k in range(t["cv_folds"])]
        oof: list[tuple[np.ndarray, Round]] = []
        for k, held in enumerate(folds):
            tr = [r for r in rounds_train if r.video_id not in held]
            va = [r for r in rounds_train if r.video_id in held]
            print(f"cv fold {k + 1}/{len(folds)}: train {len(tr)} rounds, validate {len(va)}", flush=True)
            m = train_model(tr, cfg, t["cv_steps"], t["seed"] + k, f"cv{k}_")
            oof += [(predict(m, r), r) for r in va]
        tau, cv_f1 = choose_tau(oof)
        platt = fit_platt(oof, tau)
        mlflow.log_metrics({"cv_event_f1": cv_f1, "tau": tau, "platt_a": platt["a"], "platt_b": platt["b"]})
        print(f"cv: tau {tau:.2f}, event F1 {cv_f1:.3f}, platt {platt}", flush=True)
        model = train_model(rounds_train, cfg, t["steps"], t["seed"], "final_")
        metrics = {f"test_{k}": v for k, v in evaluate(model, rounds_test, tau).items()}
        metrics.update({f"train_{k}": v for k, v in evaluate(model, rounds_train, tau).items()})
        mlflow.log_metrics(metrics)
        print(json.dumps(metrics, indent=1), flush=True)
        version = next_version("strike-spotter")
        commit, dirty = git_info()
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "model"
            d.mkdir()
            export(model, rounds_train, d, cfg)
            manifest = build_manifest(
                name="strike-spotter",
                version=version,
                onnx_path=d / "model.onnx",
                run_id=run.info.run_id,
                git_commit=commit,
                git_dirty=dirty,
                data_version=dver,
                preprocessing={
                    "window_s": WINDOW / 30.0,
                    "params": {
                        "tau": tau,
                        "rate_hz": 30.0,
                        "lookahead_steps": float(LOOKAHEAD),
                        "peak_before_s": 0.2,
                        "peak_after_s": 0.25,
                    },
                },
                tolerance=cfg["export"]["tolerance"],
                tolerance_coreml=cfg["export"]["tolerance_coreml"],
                calibration={"kind": "platt", "values": platt},
            )
            write_manifest(d / "model.json", manifest)
            mlflow.log_artifacts(str(d), artifact_path="model")
            if args.smoke:
                print("smoke run: export ok, nothing registered", flush=True)
                return
            got = register("strike-spotter", run)
            if got != version:
                raise SystemExit(f"registry gave version {got}, expected {version}")
        mlflow.log_metric("train_seconds", time.time() - started)
        print(f"registered strike-spotter version {version} (run {run.info.run_id})", flush=True)
        _ = ort  # parity uses onnxruntime through run_cpu


if __name__ == "__main__":
    main()
