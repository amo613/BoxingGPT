"""`round-events`: clinch, referee break and referee pause per 0.1 s from the keypoints of both fighters
(Spec 0004d AC-3, learned instead of rules; knockdown and standing count stay rules, too few labels).

Input per round: the `strike_features` of both fighters (60 each, the same values the Rust stage computes),
the live flag and the third person between them (`data.third_person`, mostly the referee), taken every 3rd
30 Hz step (10 Hz), shape `[1, T, 127]` with any T. A non-causal
dilated convolution net (receptive field about +-6 s) gives per step the logits of the three events.
Training draws 60 s pieces; augmentation mirrors left and right (exact feature permutation) and swaps the
fighters (the events belong to no fighter). Steps outside the labelled round window are not scored.

Measured on the test rounds of the dataset, per event type: step F1 (10 Hz) and event recall and
precision (a labelled event counts as found when a predicted span overlaps it; a predicted span is
right when it overlaps a labelled one), after smoothing and minimum durations (`spans`).

    uv run python -m boxinggpt_ml.train.round_events --dataset data/datasets/strike_v7.json \
        --labels-set gold_100k [--seeds 7 11 23] [--register]

`--register` logs the run to MLflow, exports the ensemble as ONNX (`round-events`: input `x` [1, T, 127],
output `probs` [1, T, 3] in the order of `EVENTS`) with `golden.npz` and `model.json` (stride, rate and the
post-processing per event as params) and registers it as the next version; publish it with
`scripts/publish_model.py --name round-events --version <n>`.
"""

from __future__ import annotations

import argparse
import json
import tempfile
from dataclasses import dataclass
from pathlib import Path

import mlflow
import numpy as np
import onnx
import torch
from torch import nn

from boxinggpt_ml.data.fighters import load_fighters
from boxinggpt_ml.data.strike_dataset import load_round, round_features
from boxinggpt_ml.data.strike_features import N_FEAT
from boxinggpt_ml.data.third_person import N_THIRD, detect_for, frame_features
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.export.manifest import build_manifest, max_abs_diff, run_cpu, write_golden, write_manifest
from boxinggpt_ml.export.registry import next_version, register
from boxinggpt_ml.tracking import data_version, device, git_info, start_run
from boxinggpt_ml.train.strike_attributes import _mirror_index  # pyright: ignore[reportPrivateUsage]

EVENTS = ["clinch", "referee_break", "referee_pause"]
STRIDE = 3  # 30 Hz steps per model step (10 Hz)
RATE = 10.0
LIVE = 2 * N_FEAT  # column of the live flag, then the third person values
PRESENT, ALONG = LIVE + 1, LIVE + 2
N_IN = 2 * N_FEAT + 1 + N_THIRD
PIECE = 600  # 60 s training pieces
OPSET = 18
# Post-processing per event: probability threshold, minimum span (s), gaps closed (s).
Post = dict[str, tuple[float, float, float]]
POST: Post = {"clinch": (0.5, 1.0, 0.5), "referee_break": (0.5, 0.3, 0.3), "referee_pause": (0.5, 2.0, 1.0)}
# Candidates of `--tune` per event: thresholds, minimum spans, gaps.
GRID = {
    "clinch": ((0.3, 0.4, 0.5, 0.6), (0.5, 1.0, 1.5), (0.3, 0.5, 1.0)),
    "referee_break": ((0.2, 0.3, 0.4, 0.5), (0.1, 0.3, 0.5), (0.2, 0.3, 0.5)),
    "referee_pause": ((0.3, 0.4, 0.5, 0.6), (1.0, 2.0, 3.0), (0.5, 1.0, 2.0)),
}


@dataclass
class EvRound:
    key: str
    kind: str
    t: np.ndarray  # [T] video time of each 10 Hz step
    x: np.ndarray  # [T, N_IN]
    y: np.ndarray  # [T, 3] 0/1
    scored: np.ndarray  # [T] inside the labelled round window
    spans: dict[str, list[tuple[float, float]]]


def load(ds_path: Path, labels_set: str, split: str | None) -> list[EvRound]:
    env = load_env()
    ds = json.loads((ROOT / ds_path).read_text())
    out = []
    for e in ds["rounds"]:
        if split is not None and e["split"] != split:
            continue
        p = ROOT / "data/labels/strikes" / labels_set / Path(e["labels"]).parent.name / Path(e["labels"]).name
        lab = json.loads(p.read_text())
        rd = load_round(p, env.ml_data_root, e["kind"], False)
        feat = round_features(rd)[::STRIDE]
        t = rd.seq.t[::STRIDE]
        live = rd.seq.live[::STRIDE].astype(np.float32)
        third = third_at(env.ml_data_root, rd.video_id, str(lab["analysis_groups_key"]), t)
        x = np.concatenate([feat.reshape(len(t), 2 * N_FEAT), live[:, None], third], axis=1).astype(np.float32)
        y = np.zeros((len(t), len(EVENTS)), np.float32)
        spans: dict[str, list[tuple[float, float]]] = {k: [] for k in EVENTS}
        for ev in lab.get("events", []):
            if ev["type"] in EVENTS:
                a, b = float(ev["t_from_s"]), float(ev["t_to_s"])
                spans[ev["type"]].append((a, b))
                y[(t >= a - 0.05) & (t <= b + 0.05), EVENTS.index(ev["type"])] = 1.0
        scored = (t >= float(lab["t_start_s"])) & (t <= float(lab["t_end_s"]))
        out.append(EvRound(f"{rd.video_id[:8]} r{rd.round}", e["kind"], t, x, y, scored, spans))
    return out


def third_at(ml_data_root: Path, video_id: str, groups_key: str, t: np.ndarray) -> np.ndarray:
    """Third person values at times `t`, each from the last analysis frame at or before it: as written by the
    worker into the fighter file (`third`), for older fighter files computed from their detection file."""
    f = load_fighters(ml_data_root / "runs" / video_id, groups_key)
    frames = np.clip(np.searchsorted(f.t, t, side="right") - 1, 0, len(f.t) - 1)
    z = np.load(ml_data_root / "analysis" / groups_key / "fighters.npz")
    if "third" in z.files:
        return z["third"][frames].astype(np.float32)
    start, det = detect_for(ml_data_root / "analysis", f.frame_index, f.bbox)
    return frame_features(f.bbox, start, det, frames)


def swap_fighters(x: torch.Tensor) -> torch.Tensor:
    """The same input with fighters A and B exchanged (the third person's `along` becomes present - along)."""
    a, b = x[..., :N_FEAT], x[..., N_FEAT : 2 * N_FEAT]
    along = x[..., PRESENT : PRESENT + 1] - x[..., ALONG : ALONG + 1]
    return torch.cat([b, a, x[..., LIVE:ALONG], along, x[..., ALONG + 1 :]], dim=-1)


class Block(nn.Module):
    def __init__(self, ch: int, dilation: int, dropout: float) -> None:
        super().__init__()
        self.conv1 = nn.Conv1d(ch, ch, 3, padding=dilation, dilation=dilation)
        self.conv2 = nn.Conv1d(ch, ch, 3, padding=dilation, dilation=dilation)
        self.norm1 = nn.GroupNorm(8, ch)
        self.norm2 = nn.GroupNorm(8, ch)
        self.drop = nn.Dropout(dropout)
        self.act = nn.GELU()

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        y = self.drop(self.act(self.norm1(self.conv1(x))))
        return self.act(x + self.norm2(self.conv2(y)))


class EventNet(nn.Module):
    """[B, T, N_IN] -> logits [B, T, 3]; any T."""

    def __init__(
        self, channels: int = 64, dilations: tuple[int, ...] = (1, 2, 4, 8, 16, 32), dropout: float = 0.2
    ) -> None:
        super().__init__()
        self.inp = nn.Conv1d(N_IN, channels, 1)
        self.blocks = nn.Sequential(*[Block(channels, d, dropout) for d in dilations])
        self.out = nn.Conv1d(channels, len(EVENTS), 1)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.out(self.blocks(self.inp(x.transpose(1, 2)))).transpose(1, 2)


class Ensemble(nn.Module):
    """Mean probabilities of several nets, both fighter orders (the exported model)."""

    def __init__(self, nets: list[EventNet]) -> None:
        super().__init__()
        self.nets = nn.ModuleList(nets)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        xs = swap_fighters(x)
        ps = [torch.sigmoid(n(v)) for n in self.nets for v in (x, xs)]
        return torch.stack(ps).mean(0)


def _augment(x: np.ndarray, rng: np.random.Generator) -> np.ndarray:
    idx, sign = _mirror_index()
    if rng.random() < 0.5:  # mirror left and right
        sgn = np.array(sign, np.float32)
        x = np.concatenate([x[:, idx] * sgn, x[:, N_FEAT:][:, idx] * sgn, x[:, LIVE:]], axis=1)
    if rng.random() < 0.5:  # swap fighters
        x = swap_fighters(torch.from_numpy(x)).numpy()
    return x + rng.normal(0, 0.02, x.shape).astype(np.float32) * (x != 0)


def train(rounds: list[EvRound], seed: int, steps: int = 4000) -> EventNet:
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    dev = device()
    net = EventNet().to(dev)
    opt = torch.optim.AdamW(net.parameters(), lr=2e-3, weight_decay=1e-2)
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=2e-3, total_steps=steps)
    pos = np.concatenate([r.y[r.scored] for r in rounds]).mean(0)
    pw = torch.tensor(np.clip((1 - pos) / np.maximum(pos, 1e-3), 1.0, 10.0) ** 0.5, dtype=torch.float32, device=dev)
    bce = nn.BCEWithLogitsLoss(reduction="none", pos_weight=pw)
    lengths = np.array([len(r.t) for r in rounds], np.float64)
    net.train()
    for _ in range(steps):
        xs, ys, ms = [], [], []
        for k in rng.choice(len(rounds), 16, p=lengths / lengths.sum()):
            r = rounds[k]
            a = int(rng.integers(0, max(len(r.t) - PIECE, 0) + 1))
            sl = slice(a, a + PIECE)
            x = np.zeros((PIECE, N_IN), np.float32)
            y = np.zeros((PIECE, len(EVENTS)), np.float32)
            m = np.zeros(PIECE, np.float32)
            n = len(r.t[sl])
            x[:n], y[:n], m[:n] = _augment(r.x[sl], rng), r.y[sl], r.scored[sl]
            xs.append(x)
            ys.append(y)
            ms.append(m)
        xb, yb, mb = (torch.from_numpy(np.stack(v)).to(dev) for v in (xs, ys, ms))
        loss = (bce(net(xb), yb).mean(-1) * mb).sum() / mb.sum().clamp_min(1.0)
        opt.zero_grad()
        loss.backward()
        opt.step()
        sched.step()
    return net.eval()


@torch.no_grad()
def predict(ens: Ensemble, r: EvRound) -> np.ndarray:
    dev = next(ens.parameters()).device
    return ens(torch.from_numpy(r.x[None]).to(dev))[0].cpu().numpy()


def spans(prob: np.ndarray, t: np.ndarray, post: tuple[float, float, float]) -> list[tuple[float, float]]:
    """Spans of one event from its probabilities: median over 0.5 s, threshold, close gaps, minimum length."""
    th, min_len, gap = post
    k = 5
    pad = np.pad(prob, (k // 2, k // 2), mode="edge")
    sm = np.median(np.lib.stride_tricks.sliding_window_view(pad, k), axis=1)
    on = sm >= th
    out: list[list[float]] = []
    i = 0
    while i < len(on):
        if on[i]:
            j = i
            while j + 1 < len(on) and on[j + 1]:
                j += 1
            a, b = float(t[i]), float(t[j])
            if out and a - out[-1][1] <= gap:
                out[-1][1] = b
            else:
                out.append([a, b])
            i = j + 1
        else:
            i += 1
    return [(a, b) for a, b in out if b - a >= min_len - 1e-6]


def _overlap(a: tuple[float, float], b: tuple[float, float]) -> bool:
    return min(a[1], b[1]) - max(a[0], b[0]) >= 0.0


def evaluate(
    pred: dict[str, list[list[tuple[float, float]]]], probs: list[np.ndarray], rounds: list[EvRound]
) -> dict[str, float]:
    """Step F1 and event recall / precision per event, over all rounds."""
    out: dict[str, float] = {}
    for k, ev in enumerate(EVENTS):
        tp = fp = fn = 0
        found = n_true = right = n_pred = 0
        for r, p, sp in zip(rounds, probs, pred[ev], strict=True):
            s = r.scored
            on = np.zeros(len(r.t), bool)
            for a, b in sp:
                on |= (r.t >= a) & (r.t <= b)
            tp += int((on & (r.y[:, k] > 0) & s).sum())
            fp += int((on & (r.y[:, k] == 0) & s).sum())
            fn += int((~on & (r.y[:, k] > 0) & s).sum())
            true = [x for x in r.spans[ev] if x[1] >= r.t[s][0] and x[0] <= r.t[s][-1]] if s.any() else []
            pred_in = [x for x in sp if s.any() and x[1] >= r.t[s][0] and x[0] <= r.t[s][-1]]
            n_true += len(true)
            found += sum(any(_overlap(x, y) for y in pred_in) for x in true)
            n_pred += len(pred_in)
            right += sum(any(_overlap(y, x) for x in true) for y in pred_in)
            _ = p
        out[f"{ev}_step_f1"] = 2 * tp / max(2 * tp + fp + fn, 1)
        out[f"{ev}_recall"] = found / max(n_true, 1)
        out[f"{ev}_precision"] = right / max(n_pred, 1)
        out[f"{ev}_true"] = float(n_true)
        out[f"{ev}_pred"] = float(n_pred)
    return out


def run_eval(
    ens: Ensemble, rounds: list[EvRound], post: Post
) -> tuple[dict[str, float], dict[str, list[list[tuple[float, float]]]]]:
    """Measures on `rounds`; probabilities outside the round window are 0 (as in the worker)."""
    probs = [predict(ens, r) * r.scored[:, None] for r in rounds]
    pred = {
        ev: [spans(p[:, k], r.t, post[ev]) for p, r in zip(probs, rounds, strict=True)] for k, ev in enumerate(EVENTS)
    }
    return evaluate(pred, probs, rounds), pred


def tune(rounds: list[EvRound], seed: int, steps: int, folds: int = 4) -> Post:
    """Post-processing per event from out-of-fold probabilities of the training rounds (folds by video):
    the `GRID` candidate with the best event F1 (recall and precision by overlap), then step F1."""
    vid = [r.key.split()[0] for r in rounds]
    order = np.random.default_rng(seed).permutation(sorted(set(vid)))
    fold = {v: i % folds for i, v in enumerate(order)}
    probs: list[np.ndarray] = [np.zeros((len(r.t), len(EVENTS)), np.float32) for r in rounds]
    for k in range(folds):
        ens = Ensemble([train([r for r, v in zip(rounds, vid, strict=True) if fold[v] != k], seed, steps)]).eval()
        for i, r in enumerate(rounds):
            if fold[vid[i]] == k:
                probs[i] = predict(ens, r) * r.scored[:, None]
        print(json.dumps({"tune_fold": k}), flush=True)
    post: Post = {}
    for k, ev in enumerate(EVENTS):
        best: tuple[tuple[float, float], tuple[float, float, float]] | None = None
        for cand in ((th, mn, gap) for th in GRID[ev][0] for mn in GRID[ev][1] for gap in GRID[ev][2]):
            pred = {
                e: [spans(p[:, k], r.t, cand) if e == ev else [] for p, r in zip(probs, rounds, strict=True)]
                for e in EVENTS
            }
            res = evaluate(pred, probs, rounds)
            rec, prec = res[f"{ev}_recall"], res[f"{ev}_precision"]
            score = (2 * rec * prec / max(rec + prec, 1e-9), res[f"{ev}_step_f1"])
            if best is None or score > best[0]:
                best = (score, cand)
        assert best is not None
        post[ev] = best[1]
        print(
            json.dumps(
                {
                    "tuned": ev,
                    "post": best[1],
                    "oof_event_f1": round(best[0][0], 3),
                    "oof_step_f1": round(best[0][1], 3),
                }
            ),
            flush=True,
        )
    return post


def export(ens: Ensemble, rounds: list[EvRound], out: Path) -> None:
    """ONNX with any number of steps plus golden in- and outputs of three real pieces of different length."""
    ens = ens.cpu().eval()
    feeds = [{"x": rounds[len(rounds) * k // 4].x[None, : 300 * (k + 1)].copy()} for k in (1, 2, 3)]
    torch.onnx.export(
        ens,
        (torch.from_numpy(feeds[0]["x"]),),
        str(out / "model.onnx"),
        input_names=["x"],
        output_names=["probs"],
        dynamic_axes={"x": {1: "steps"}, "probs": {1: "steps"}},
        opset_version=OPSET,
        dynamo=False,
    )
    outs = run_cpu(out / "model.onnx", feeds)
    with torch.no_grad():
        for f, o in zip(feeds, outs, strict=True):
            d = max_abs_diff({"probs": ens(torch.from_numpy(f["x"])).numpy()}, o)
            if d > 1e-4:
                raise SystemExit(f"export parity failed: {d:.2e}")
    write_golden(out / "golden.npz", feeds, outs)


def post_params(post: Post) -> dict[str, float]:
    p: dict[str, float] = {"rate_hz": RATE, "stride": float(STRIDE), "width": float(N_IN)}
    for ev, (th, min_s, gap_s) in post.items():
        p |= {f"{ev}_threshold": th, f"{ev}_min_s": min_s, f"{ev}_gap_s": gap_s}
    return p


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, default=Path("data/datasets/strike_v7.json"))
    ap.add_argument("--labels-set", default="gold_100k")
    ap.add_argument("--seeds", type=int, nargs="+", default=[7, 11, 23])
    ap.add_argument("--steps", type=int, default=4000)
    ap.add_argument("--out", type=Path, help="write the predicted test spans here (json)")
    ap.add_argument("--tune", action="store_true", help="choose the post-processing by cross validation on train")
    ap.add_argument("--register", action="store_true", help="log to MLflow, export ONNX and register a version")
    args = ap.parse_args()
    tr = load(args.dataset, args.labels_set, "train")
    te = load(args.dataset, args.labels_set, "test")
    print(json.dumps({"train_rounds": len(tr), "test_rounds": len(te)}), flush=True)
    post = tune(tr, args.seeds[0], args.steps) if args.tune else POST
    if args.register:
        ens, result = register_run(args, tr, te, post)
        _, pred = run_eval(ens, te, post)
    else:
        ens = Ensemble([train(tr, s, args.steps) for s in args.seeds]).eval()
        result, pred = run_eval(ens, te, post)
    print(json.dumps({k: round(v, 3) for k, v in result.items()}), flush=True)
    for kind in ("amateur_fixed", "tv"):
        sub = [r for r in te if r.kind == kind]
        res, _ = run_eval(ens, sub, post)
        print(
            json.dumps({"kind": kind} | {k: round(v, 3) for k, v in res.items() if not k.endswith(("_true", "_pred"))}),
            flush=True,
        )
    if args.out:
        args.out.write_text(json.dumps({r.key: {ev: pred[ev][i] for ev in EVENTS} for i, r in enumerate(te)}))


def register_run(
    args: argparse.Namespace, tr: list[EvRound], te: list[EvRound], post: Post
) -> tuple[Ensemble, dict[str, float]]:
    dvc_files = [ROOT / "data/labels.dvc", ROOT / "data/datasets.dvc"]
    params = {
        "dataset": str(args.dataset),
        "labels_set": args.labels_set,
        "seeds": ",".join(map(str, args.seeds)),
        "steps": args.steps,
        "train_rounds": len(tr),
        "post": json.dumps(post),
    }
    with start_run("round-events", "round-events-v1", params, data_version(dvc_files)) as run:
        ens = Ensemble([train(tr, s, args.steps) for s in args.seeds]).eval()
        result, _ = run_eval(ens, te, post)
        mlflow.log_metrics({f"test_{k}": v for k, v in result.items()})
        version = next_version("round-events")
        commit, dirty = git_info()
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "model"
            d.mkdir()
            export(ens, te, d)
            got_opset = max(
                o.version for o in onnx.load(str(d / "model.onnx")).opset_import if o.domain in ("", "ai.onnx")
            )
            if got_opset != OPSET:
                raise SystemExit(f"exported opset {got_opset}, expected {OPSET}")
            manifest = build_manifest(
                name="round-events",
                version=version,
                onnx_path=d / "model.onnx",
                run_id=run.info.run_id,
                git_commit=commit,
                git_dirty=dirty,
                data_version=data_version(dvc_files),
                opset=OPSET,
                preprocessing={"params": post_params(post)},
            )
            write_manifest(d / "model.json", manifest)
            mlflow.log_artifacts(str(d), artifact_path="model")
            got = register("round-events", run)
            if got != version:
                raise SystemExit(f"registry gave version {got}, expected {version}")
        print(f"registered round-events version {version} (run {run.info.run_id})", flush=True)
    return ens, result


if __name__ == "__main__":
    main()
