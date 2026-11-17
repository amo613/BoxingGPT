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
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import mlflow
import numpy as np
import onnxruntime as ort
import torch
import yaml

from boxinggpt_ml.data.dino import N_DINO
from boxinggpt_ml.data.glove import GLOVE
from boxinggpt_ml.data.motion import N_MOTION
from boxinggpt_ml.data.strike_dataset import Augment, Round, StrikeSamples, load_round, round_features
from boxinggpt_ml.data.strike_features import LOOKAHEAD, WINDOW, window_at
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.eval.strikes import count_errors, extract, f1, match
from boxinggpt_ml.export.manifest import build_manifest, max_abs_diff, run_cpu, write_golden, write_manifest
from boxinggpt_ml.export.registry import next_version, register
from boxinggpt_ml.models.strike_spotter import Ensemble, StrikeSpotter
from boxinggpt_ml.tracking import data_version, device, git_info, start_run

PREFETCH = 3


def focal_bce(logits: torch.Tensor, target: torch.Tensor, weight: torch.Tensor, gamma: float) -> torch.Tensor:
    """Focal BCE on soft targets; `weight` has the shape of the logits (0 outside reviewed time)."""
    p = torch.sigmoid(logits)
    bce = torch.nn.functional.binary_cross_entropy_with_logits(logits, target, reduction="none")
    return (bce * (target - p).abs().pow(gamma) * weight).sum() / weight.sum().clamp(min=1.0)


def build(cfg: dict[str, Any]) -> StrikeSpotter:
    m = cfg["model"]
    return StrikeSpotter(
        m["channels"],
        tuple(m["dilations"]),
        m["dropout"],
        bool(m.get("fuse", False)),
        bool(m.get("feints", False)),
        int(m.get("window", WINDOW)),
        N_DINO if m.get("dino") else N_MOTION if m.get("motion") else 0,
        int(m.get("motion_proj", 24)),
        GLOVE if m.get("glove") else 0,
        int(m.get("glove_proj", 16)),
        bool(m.get("early_fuse", False)),
        bool(m.get("geom", False)),
    )


def window_cfg(cfg: dict[str, Any]) -> tuple[int, int]:
    """Window and lookahead in 30 Hz steps (the student exported for Rust keeps 60 and 15)."""
    m = cfg["model"]
    return int(m.get("window", WINDOW)), int(m.get("lookahead", LOOKAHEAD))


def train_model(rounds: list[Round], cfg: dict[str, Any], steps: int, seed: int, log_prefix: str | None) -> Ensemble:
    """One model per seed of `train.ensemble` (default 1), each with an EMA of its weights."""
    t = cfg["train"]
    members = []
    for k in range(int(t.get("ensemble", 1))):
        prefix = None if log_prefix is None else f"{log_prefix}m{k}_"
        members.append(_train_one(rounds, cfg, steps, seed + 1000 * k, prefix))
    return Ensemble(members, window_cfg(cfg)[1]).eval()


def _train_one(
    rounds: list[Round], cfg: dict[str, Any], steps: int, seed: int, log_prefix: str | None
) -> StrikeSpotter:
    dev = device()
    torch.manual_seed(seed)
    model = build(cfg)
    pre = cfg["model"].get("pretrained")
    if pre:
        # Encoder from self supervised pretraining (pretrain-strike-encoder).
        missing = model.load_state_dict(torch.load(ROOT / pre, weights_only=False)["state"], strict=False)
        if any(k.startswith(("inp.", "blocks.")) for k in missing.missing_keys):
            raise SystemExit(f"pretrained encoder {pre} does not fit the model")
    model = model.to(dev)
    t = cfg["train"]
    ema_decay = float(t.get("ema", 0.0))
    ema = (
        torch.optim.swa_utils.AveragedModel(
            model, multi_avg_fn=torch.optim.swa_utils.get_ema_multi_avg_fn(ema_decay), use_buffers=True
        )
        if ema_decay > 0
        else None
    )
    opt = torch.optim.AdamW(model.parameters(), lr=t["lr"], weight_decay=t["weight_decay"])
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=t["lr"], total_steps=steps, pct_start=0.1)
    feint_weight = float(t.get("feint_weight", 1.0))
    col_w = torch.tensor([1.0, 1.0, feint_weight, feint_weight], device=dev)[: model.n_out]
    model.train()
    running = 0.0
    # Batches are drawn in background threads while the device trains.
    workers = [
        StrikeSamples(rounds, Augment(), t["pos_share"], seed * 7919 + k, *window_cfg(cfg)) for k in range(PREFETCH)
    ]
    pool = ThreadPoolExecutor(PREFETCH)
    pending = [pool.submit(workers[k].batch, t["batch"]) for k in range(PREFETCH)]
    for step in range(1, steps + 1):
        k = step % PREFETCH
        x, y, w = pending[k].result()
        pending[k] = pool.submit(workers[k].batch, t["batch"])
        xb = torch.from_numpy(x).to(dev)
        yb = torch.from_numpy(y[..., : model.n_out]).to(dev)
        wb = torch.from_numpy(w[..., : model.n_out]).to(dev) * col_w
        loss = focal_bce(model.logits_all(xb), yb, wb, t["focal_gamma"])
        opt.zero_grad()
        loss.backward()
        opt.step()
        sched.step()
        if ema is not None:
            ema.update_parameters(model)
        running = 0.98 * running + 0.02 * float(loss.detach()) if step > 1 else float(loss.detach())
        if log_prefix is not None and step % 500 == 0:
            mlflow.log_metric(f"{log_prefix}loss", running, step=step)
            print(f"{log_prefix}step {step}/{steps} loss {running:.5f}", flush=True)
    pool.shutdown(cancel_futures=True)
    out = model if ema is None else ema.module
    assert isinstance(out, StrikeSpotter)
    return out.eval()


@torch.no_grad()
def predict_all(model: Ensemble, rd: Round) -> tuple[np.ndarray, np.ndarray | None]:
    """Strike probabilities [T, 2, 2] (and feint probabilities) for every step of the round."""
    dev = next(model.parameters()).device
    feat = round_features(rd)
    n = feat.shape[0]
    out = np.zeros((n, 2, 2), np.float32)
    fe = np.zeros((n, 2, 2), np.float32) if model.feints else None
    for a in range(0, n, 1024):
        idx = range(a, min(n, a + 1024))
        x = np.stack([window_at(feat, i, model.window, model.lookahead) for i in idx])
        res = model(torch.from_numpy(x).to(dev))
        out[a : a + len(idx)] = res[0].cpu().numpy()
        if fe is not None:
            fe[a : a + len(idx)] = res[1].cpu().numpy()
    return out, fe


def predict(model: Ensemble, rd: Round) -> np.ndarray:
    return predict_all(model, rd)[0]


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


def evaluate(model: Ensemble, rounds: list[Round], tau: float) -> dict[str, float]:
    tp = fp = fn = 0
    ftp = ffp = ffn = 0
    errs: list[float] = []
    per_kind: dict[str, list[float]] = {}
    for rd in rounds:
        probs, fe = predict_all(model, rd)
        if fe is not None and rd.has_feints and rd.feint_onsets is not None:
            fev = extract(fe, rd.seq.t, 0.5, rd.reviewed & rd.seq.live[:, None])
            a, b, c, _ = match(fev, rd.feint_onsets, tol=0.3)
            ftp, ffp, ffn = ftp + a, ffp + b, ffn + c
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
    if ftp + ffn > 0:
        out["feint_f1"] = f1(ftp, ffp, ffn)
    return out


def export(model: Ensemble, rounds: list[Round], out: Path, cfg: dict[str, Any]) -> list[dict[str, np.ndarray]]:
    model = model.cpu().eval()
    rd = rounds[0]
    feat = round_features(rd)
    idx = np.flatnonzero(rd.reviewed.any(axis=1))
    picks = [int(idx[len(idx) * k // 4]) for k in (1, 2, 3)] if len(idx) >= 3 else [0, 1, 2]
    feeds = [{"x": window_at(feat, i)[None]} for i in picks]
    names = ["probs", "feints"] if model.feints else ["probs"]
    torch.onnx.export(
        model,
        (torch.from_numpy(feeds[0]["x"]),),
        str(out / "model.onnx"),
        input_names=["x"],
        output_names=names,
        opset_version=17,
        dynamo=True,
    )
    outs = run_cpu(out / "model.onnx", feeds)
    with torch.no_grad():
        for f, o in zip(feeds, outs, strict=True):
            ref = {k: v.numpy() for k, v in zip(names, model(torch.from_numpy(f["x"])), strict=True)}
            d = max_abs_diff(ref, o)
            if d > cfg["export"]["tolerance"]:
                raise SystemExit(f"export parity failed: {d:.2e}")
    write_golden(out / "golden.npz", feeds, outs)
    return feeds


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--config", type=Path, default=ROOT / "configs" / "strike_spotter.yaml")
    ap.add_argument("--smoke", action="store_true", help="run in a separate experiment, nothing registered")
    ap.add_argument("--save-teacher", type=Path, help="save the final ensemble here (pseudo labels), no export")
    ap.add_argument("--no-cv", action="store_true", help="skip cross validation (tau from the config)")
    args = ap.parse_args()
    cfg = yaml.safe_load(args.config.read_text())
    env = load_env()
    ds = json.loads((ROOT / cfg["dataset"]).read_text())
    mot: bool | str = (
        "glove"
        if cfg["model"].get("glove")
        else "dino"
        if cfg["model"].get("dino")
        else bool(cfg["model"].get("motion", False))
    )
    rounds_train = [
        load_round(ROOT / e["labels"], env.ml_data_root, e["kind"], mot) for e in ds["rounds"] if e["split"] == "train"
    ]
    rounds_test = [
        load_round(ROOT / e["labels"], env.ml_data_root, e["kind"], mot) for e in ds["rounds"] if e["split"] == "test"
    ]
    # Teacher labels (scripts/pseudo_labels.py), never from test videos; train only.
    test_videos = {r.video_id for r in rounds_test}
    rounds_pseudo = [
        load_round(f, env.ml_data_root, "pseudo", mot)
        for d in cfg.get("pseudo", [])
        for f in sorted((ROOT / d).glob("*/*.json"))
        if f.parent.name not in test_videos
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
        "features": build(cfg).n_in,
        **{f"model_{k}": v for k, v in cfg["model"].items()},
        **{f"train_{k}": v for k, v in t.items()},
        "labels_train": sum(len(r.onsets) for r in rounds_train),
        "labels_test": sum(len(r.onsets) for r in rounds_test),
        "rounds_pseudo": len(rounds_pseudo),
        "labels_pseudo": sum(len(r.onsets) for r in rounds_pseudo),
    }
    started = time.time()
    experiment = "strike-spotter-smoke" if args.smoke else "strike-spotter"
    with start_run(experiment, "strike-spotter-v1", params, dver) as run:
        videos = sorted({r.video_id for r in rounds_train})
        folds = [videos[k :: t["cv_folds"]] for k in range(t["cv_folds"])]
        oof: list[tuple[np.ndarray, Round]] = []
        for k, held in enumerate([] if args.no_cv else folds):
            tr = [r for r in rounds_train + rounds_pseudo if r.video_id not in held]
            va = [r for r in rounds_train if r.video_id in held]
            print(f"cv fold {k + 1}/{len(folds)}: train {len(tr)} rounds, validate {len(va)}", flush=True)
            m = train_model(tr, cfg, t["cv_steps"], t["seed"] + k, f"cv{k}_")
            oof += [(predict(m, r), r) for r in va]
        if oof:
            tau, cv_f1 = choose_tau(oof)
            platt = fit_platt(oof, tau)
            mlflow.log_metrics({"cv_event_f1": cv_f1, "tau": tau, "platt_a": platt["a"], "platt_b": platt["b"]})
            print(f"cv: tau {tau:.2f}, event F1 {cv_f1:.3f}, platt {platt}", flush=True)
        else:
            tau, platt = float(t.get("tau", 0.5)), {"a": 1.0, "b": 0.0}
        model = train_model(rounds_train + rounds_pseudo, cfg, t["steps"], t["seed"], "final_")
        metrics = {f"test_{k}": v for k, v in evaluate(model, rounds_test, tau).items()}
        metrics.update({f"train_{k}": v for k, v in evaluate(model, rounds_train, tau).items()})
        mlflow.log_metrics(metrics)
        print(json.dumps(metrics, indent=1), flush=True)
        if args.save_teacher is not None:
            args.save_teacher.parent.mkdir(parents=True, exist_ok=True)
            torch.save(model.cpu(), args.save_teacher)
            print(f"teacher saved to {args.save_teacher}", flush=True)
            return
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
