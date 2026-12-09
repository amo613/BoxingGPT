"""Self supervised pretraining of the `strike-spotter` encoder on unlabelled
pose sequences (masked motion prediction, in the spirit of MAMP).

Windows of whole analysed videos (both fighters, 30 Hz) are augmented like the
strike training; spans of steps are masked (their features set to zero) and the
causal encoder must predict, at every masked step, that step's keypoint
features (points relative to the body and wrist speeds) from the steps before.
The encoder weights (`inp` and `blocks`) initialise `train-strike-spotter`
through `model.pretrained` in its config.

    uv run pretrain-strike-encoder --config configs/pretrain.yaml --out <encoder.pt>
"""

from __future__ import annotations

import argparse
import json
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import mlflow
import numpy as np
import torch
import yaml

from boxinggpt_ml.data.fighters import groups_key, load_fighters, resample_30hz
from boxinggpt_ml.data.strike_dataset import Augment, Round, StrikeSamples
from boxinggpt_ml.data.strike_features import N_FEAT
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.models.strike_spotter import StrikeSpotter
from boxinggpt_ml.tracking import device, start_run

TARGET = list(range(34)) + list(range(51, 55))  # coordinates and wrist speeds


def video_rounds(vids: list[str], root: Path) -> list[Round]:
    """Every analysed video as one unlabelled 'round' (live steps with both fighters)."""
    out = []
    for vid in vids:
        run_dir = root / "runs" / vid
        if not (run_dir / "run.json").exists():
            continue
        f = load_fighters(run_dir, groups_key(run_dir))
        seq = resample_30hz(f, float(f.t[0]), float(f.t[-1]))
        both = seq.present.all(axis=1) & seq.live
        n = len(seq.t)
        out.append(
            Round(vid, "unlabelled", 0, seq, np.zeros((n, 2, 4), np.float32), [], np.repeat(both[:, None], 2, 1), 0, 0)
        )
    return out


def masked_batch(x: np.ndarray, rng: np.random.Generator, share: float, span: tuple[int, int]) -> np.ndarray:
    """Step mask [B, T] with spans covering about `share` of the steps."""
    b, t_len = x.shape[:2]
    mask = np.zeros((b, t_len), bool)
    for i in range(b):
        while mask[i].mean() < share:
            ln = int(rng.integers(span[0], span[1] + 1))
            s = int(rng.integers(0, max(1, t_len - ln)))
            mask[i, s : s + ln] = True
    return mask


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--config", type=Path, default=ROOT / "configs" / "pretrain.yaml")
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    cfg: dict[str, Any] = yaml.safe_load(args.config.read_text())
    env = load_env()
    test_videos = set(cfg.get("exclude_videos", []))
    vids = sorted(p.name for p in (env.ml_data_root / "runs").iterdir() if p.is_dir() and p.name not in test_videos)
    rounds = video_rounds(vids, env.ml_data_root)
    m, t = cfg["model"], cfg["train"]
    dev = device()
    torch.manual_seed(int(t["seed"]))
    model = StrikeSpotter(m["channels"], tuple(m["dilations"]), m["dropout"]).to(dev)
    decoder = torch.nn.Conv1d(m["channels"], len(TARGET), 1).to(dev)
    params = list(model.inp.parameters()) + list(model.blocks.parameters()) + list(decoder.parameters())
    opt = torch.optim.AdamW(params, lr=t["lr"], weight_decay=t["weight_decay"])
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=t["lr"], total_steps=t["steps"], pct_start=0.05)
    samplers = [StrikeSamples(rounds, Augment(), 0.0, int(t["seed"]) * 31 + k) for k in range(3)]
    pool = ThreadPoolExecutor(3)
    pending = [pool.submit(s.batch, t["batch"]) for s in samplers]
    rng = np.random.default_rng(int(t["seed"]))
    tgt_idx = torch.tensor(TARGET, device=dev)
    started = time.time()
    with start_run("strike-encoder-pretrain", "masked-motion", {"videos": len(rounds), **t, **m}, "unversioned"):
        running = 0.0
        for step in range(1, int(t["steps"]) + 1):
            k = step % 3
            x, _, w = pending[k].result()
            pending[k] = pool.submit(samplers[k].batch, t["batch"])
            mask = masked_batch(x, rng, float(t["mask_share"]), tuple(t["mask_span"]))
            xb = torch.from_numpy(x).to(dev)  # [B, T, 2, F]
            mb = torch.from_numpy(mask).to(dev)
            inp = xb.masked_fill(mb[:, :, None, None], 0.0)
            b = xb.shape[0]
            z = inp.permute(0, 2, 3, 1).reshape(b * 2, N_FEAT, -1)
            pred = decoder(model.blocks(model.inp(z)))  # [B*2, |TARGET|, T]
            true = xb.permute(0, 2, 3, 1).reshape(b * 2, N_FEAT, -1)[:, tgt_idx]
            present = true.abs().sum(1, keepdim=True) > 0
            sel = mb.repeat_interleave(2, 0)[:, None, :] & present
            fighter_w = torch.from_numpy(w[:, :, 0]).to(dev).reshape(b * 2, 1, 1)
            err = (pred - true).pow(2) * sel * (fighter_w > 0)
            loss = err.sum() / (sel * (fighter_w > 0)).sum().clamp(min=1) / len(TARGET)
            opt.zero_grad()
            loss.backward()
            opt.step()
            sched.step()
            running = 0.98 * running + 0.02 * float(loss.detach()) if step > 1 else float(loss.detach())
            if step % 500 == 0:
                mlflow.log_metric("loss", running, step=step)
                print(f"step {step}/{t['steps']} loss {running:.4f}", flush=True)
        pool.shutdown(cancel_futures=True)
        args.out.parent.mkdir(parents=True, exist_ok=True)
        state = {k: v.cpu() for k, v in model.state_dict().items() if k.startswith(("inp.", "blocks."))}
        torch.save({"state": state, "model": m, "videos": [r.video_id for r in rounds]}, args.out)
        mlflow.log_metric("seconds", time.time() - started)
        print(json.dumps({"saved": str(args.out), "videos": len(rounds), "loss": running}))


if __name__ == "__main__":
    main()
