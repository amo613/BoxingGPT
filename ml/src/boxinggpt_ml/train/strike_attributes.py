"""Technique, target and outcome per labelled punch (first slice of strike-spotter version 2
heads and `strike-outcome`, Spec 0004c), from keypoints and, with `--image dino`, the
DINOv2 image features of both fighters (`boxinggpt_ml.data.dino`).

Each punch is a window from 0.3 s before to 0.6 s after its start (the window of
`strike-outcome`) with the 60 keypoint features of the striker and of the opponent
per 30 Hz step and the striking hand. A small dilated convolution net with three
heads learns technique (5 classes), target (2) and outcome (6) from the attribute
labels (`scripts/attributes_review.py`, set `attr_v1`); unclear values are left out of
their head, and so are outcomes and impact decided by Fable 5.1 (it calls about nine
times as many punches landed as Opus on the same round). A fourth head learns the impact
of landed punches (low, medium, high). `--oof FILE` writes out-of-fold predictions for
every punch of the dataset (5 folds by video), used to pick attribute disputes. Augmentation is the one of the strike
model (mirror swaps the hand).

Measured on the test rounds of the dataset against the Spec targets: technique macro
F1 >= 0.75, target right >= 85 %, landed or not (clean or partial against blocked,
parried, missed) area under the curve >= 0.80; with the majority class as baseline.

    uv run python -m boxinggpt_ml.train.strike_attributes --dataset data/datasets/strike_v4.json \
        [--seeds 7 11 23] [--image dino] [--eval-set attr_v1 attr_gold_v2] [--register]

`--register` logs the run to MLflow, exports the ensemble as ONNX (`strike-attributes`: input `x`
[1, 28, 122] = striker and opponent features plus the one hot hand per 30 Hz step from 0.3 s before
to 0.6 s after the start; outputs the class probabilities `technique`, `target`, `outcome`,
`impact`) with `golden.npz` and `model.json`, and registers it as the next version; publish it with
`scripts/publish_model.py --name strike-attributes --version <n>`.
"""

from __future__ import annotations

import argparse
import json
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import mlflow
import numpy as np
import onnx
import torch
from torch import nn

from boxinggpt_ml.data.dino import N_DINO
from boxinggpt_ml.data.fighters import L_ELBOW, L_SHOULDER, L_WRIST, MIRROR
from boxinggpt_ml.data.strike_dataset import Augment, Round, _augment_batch, load_round  # pyright: ignore[reportPrivateUsage]
from boxinggpt_ml.data.strike_features import N_FEAT, features
from boxinggpt_ml.env import ROOT, load_env
from boxinggpt_ml.export.manifest import build_manifest, max_abs_diff, run_cpu, write_golden, write_manifest
from boxinggpt_ml.export.registry import next_version, register
from boxinggpt_ml.models.strike_spotter import arm_geometry
from boxinggpt_ml.tracking import data_version, device, git_info, start_run

TECHNIQUES = ["jab", "cross", "hook", "uppercut", "overhand"]
TARGETS = ["head", "body"]
OUTCOMES = ["landed_clean", "landed_partial", "blocked", "parried", "missed", "unknown"]
IMPACTS = ["low", "medium", "high"]


@dataclass
class Window:
    """Steps before and after the start at 30 Hz (default 0.3 s before, 0.6 s after)."""

    before: int = 9
    after: int = 18

    @property
    def steps(self) -> int:
        return self.before + self.after + 1


WIN = Window()  # the window of this run (`set_window`), exported in `model.json`
N_IN = 2 * N_FEAT + 2
N_IMAGE = 2 * (N_DINO + 1)  # image features and their flag, striker then opponent


@dataclass
class Punch:
    rd: int  # index of the round
    step: int  # 30 Hz step of the start
    fighter: int
    hand: int
    technique: int  # -1 when unclear
    target: int
    outcome: int
    impact: int  # landed punches only
    src: str = ""  # attribute file
    idx: int = -1  # index of the strike in it


def load(ds_path: Path, attr_set: str, split: str | None, image: bool = False) -> tuple[list[Round], list[Punch]]:
    env = load_env()
    ds = json.loads((ROOT / ds_path).read_text())
    rounds: list[Round] = []
    punches: list[Punch] = []
    for e in ds["rounds"]:
        if split is not None and e["split"] != split:
            continue
        lab_path = Path(e["labels"])
        attr = ROOT / "data/labels/strikes" / attr_set / lab_path.parent.name / lab_path.name
        if not attr.exists():
            continue
        lab = json.loads(attr.read_text())
        rd = load_round(attr, env.ml_data_root, e["kind"], "dino" if image else False)
        k = len(rounds)
        rounds.append(rd)
        for n, s in enumerate(lab["strikes"]):
            if "outcome" not in s or (s.get("outcome") is None and s.get("technique") is None):
                continue
            fable = "fable-5-1" in str(s.get("attr_from") or lab.get("attributes_by", ""))
            landed = s.get("outcome") in ("landed_clean", "landed_partial")
            i = int(np.clip(np.searchsorted(rd.seq.t, float(s["t_s"])), WIN.before, len(rd.seq.t) - WIN.after - 1))
            punches.append(
                Punch(
                    k,
                    i,
                    0 if s["group"] == "A" else 1,
                    0 if s["hand"] == "left" else 1,
                    TECHNIQUES.index(s["technique"]) if s.get("technique") in TECHNIQUES else -1,
                    TARGETS.index(s["target"]) if s.get("target") in TARGETS else -1,
                    OUTCOMES.index(s["outcome"]) if s.get("outcome") in OUTCOMES and not fable else -1,
                    IMPACTS.index(s["impact_rating"])
                    if landed and s.get("impact_rating") in IMPACTS and not fable
                    else -1,
                    str(attr),
                    n,
                )
            )
    return rounds, punches


def lead_flags(rounds: list[Round], punches: list[Punch]) -> np.ndarray:
    """[B, 2] per punch: the punching hand is the lead hand (orthodox: left), the stance at the start is known.
    Both stay the same when a punch is mirrored (hand and stance swap together)."""
    out = np.zeros((len(punches), 2), np.float32)
    for b, p in enumerate(punches):
        st = int(rounds[p.rd].seq.stance[p.step, p.fighter])
        if st >= 0:
            out[b] = (float(p.hand == (0 if st == 0 else 1)), 1.0)
    return out


def inputs(
    rounds: list[Round], punches: list[Punch], rng: np.random.Generator | None, lead: bool = False
) -> tuple[np.ndarray, np.ndarray]:
    """Model input [B, WIN.steps, N_IN (+2 with `lead`)] and the striking (fighter, hand) after augmentation."""
    xy = np.stack([rounds[p.rd].seq.xy[p.step - WIN.before : p.step + WIN.after + 1] for p in punches])
    mask = np.stack([rounds[p.rd].seq.mask[p.step - WIN.before : p.step + WIN.after + 1] for p in punches])
    tgt = np.zeros((len(punches), 2, 4), np.float32)
    for b, p in enumerate(punches):
        tgt[b, p.fighter, p.hand] = 1.0
    mot = None
    first = rounds[punches[0].rd]
    if first.motion is not None:
        mot = (
            np.stack([_window(rounds[p.rd].motion, p) for p in punches]),
            np.stack([_window(rounds[p.rd].motion_ok, p) for p in punches]),
        )
    if rng is not None:
        xy, mask, tgt, mot = _augment_batch(xy, mask, tgt, rng, Augment(), WIN.before, mot, first.image)
    b_n = len(punches)
    feat = features(xy.reshape(b_n * WIN.steps, 2, 17, 2), mask.reshape(b_n * WIN.steps, 2, 17)).reshape(
        b_n, WIN.steps, 2, N_FEAT
    )
    fighter = tgt[:, :, :2].max(axis=2).argmax(axis=1)
    hand = tgt[np.arange(b_n), fighter, :2].argmax(axis=1)
    own = feat[np.arange(b_n), :, fighter]
    opp = feat[np.arange(b_n), :, 1 - fighter]
    onehot = np.zeros((b_n, WIN.steps, 2), np.float32)
    onehot[np.arange(b_n), :, hand] = 1.0
    parts = [own, opp, onehot]
    if lead:
        parts.append(np.repeat(lead_flags(rounds, punches)[:, None, :], WIN.steps, axis=1))
    if mot is not None:
        img = mot[0] * mot[1][..., None]
        for g in (fighter, 1 - fighter):
            parts += [img[np.arange(b_n), :, g], mot[1][np.arange(b_n), :, g, None].astype(np.float32)]
    return np.concatenate(parts, axis=2).astype(np.float32), hand


def _window(a: np.ndarray | None, p: Punch) -> np.ndarray:
    assert a is not None
    return a[p.step - WIN.before : p.step + WIN.after + 1]


@dataclass
class NetConfig:
    """Shape and training of the attribute net. The defaults are the published version 2.

    `readout` "pool" takes the mean and maximum over the window (where in the punch something
    happens is lost); "flat" keeps every step (the path of the arm and the moment of contact).
    `ignore_unknown` leaves outcome "unknown" out of the outcome loss (it says nothing about
    the punch); the head keeps its six classes so the exported outputs do not change."""

    channels: int = 64
    dilations: tuple[int, ...] = (1, 2, 4)
    readout: str = "pool"
    ignore_unknown: bool = False
    mirror: bool = False  # mirror right-hand punches inside the net, so the punching arm is always the left one
    geom: bool = False  # add arm geometry of the punching arm (needs mirror): elbow and forearm angle, height, reach
    balanced: bool = False  # weight technique classes by 1 / sqrt(frequency) in the loss (rare uppercuts and overhands)
    lead: bool = (
        False  # add whether the punching hand is the lead hand (from the stance) and whether the stance is known
    )


def _mirror_index() -> tuple[list[int], list[float]]:
    """Index and sign that mirror one fighter's 60 features left to right (`strike_features` layout)."""
    idx, sign = list(range(N_FEAT)), [1.0] * N_FEAT
    for j, m in enumerate(MIRROR):
        idx[2 * j], idx[2 * j + 1] = 2 * m, 2 * m + 1
        sign[2 * j] = -1.0
        idx[34 + j] = 34 + m
    idx[51:55] = [53, 54, 51, 52]  # wrist speeds: left and right swap, vx changes sign
    sign[51], sign[53] = -1.0, -1.0
    sign[55] = -1.0  # vector to the opponent's hip: x changes sign
    idx[57:59] = [58, 57]  # wrist to opponent head distances swap
    return idx, sign


def _arm_geometry(own: torch.Tensor) -> torch.Tensor:
    """[B, T, 5] arm geometry of the left (after `mirror` the punching) arm, see `arm_geometry`."""
    return arm_geometry(own, L_SHOULDER, L_ELBOW, L_WRIST)


def set_window(before: int, after: int) -> None:
    """Steps before and after the start (30 Hz); call before `load`. Exported in `model.json`."""
    WIN.before, WIN.after = before, after


class AttributeNet(nn.Module):
    def __init__(
        self, n_in: int = N_IN, channels: int = 64, dropout: float = 0.2, cfg: NetConfig | None = None
    ) -> None:
        super().__init__()
        cfg = cfg or NetConfig(channels=channels)
        channels = cfg.channels
        self.readout = cfg.readout
        self.mirror = cfg.mirror
        self.geom = cfg.geom
        self.lead = cfg.lead
        if cfg.mirror:
            idx, sign = _mirror_index()
            full_idx = idx + [N_FEAT + i for i in idx] + [2 * N_FEAT + 1, 2 * N_FEAT]
            full_sign = sign + sign + [1.0, 1.0]
            self.register_buffer("mirror_idx", torch.tensor(full_idx, dtype=torch.long))
            self.register_buffer("mirror_sign", torch.tensor(full_sign, dtype=torch.float32))
        layers: list[nn.Module] = [nn.Conv1d(n_in + (5 if cfg.geom else 0), channels, 1)]
        for d in cfg.dilations:
            layers += [nn.Conv1d(channels, channels, 3, padding=d, dilation=d), nn.GELU(), nn.Dropout(dropout)]
        self.body = nn.Sequential(*layers)
        width = channels * WIN.steps if cfg.readout == "flat" else 2 * channels
        self.mix = nn.Sequential(nn.Linear(width, channels), nn.GELU(), nn.Dropout(dropout))
        self.technique = nn.Linear(channels, len(TECHNIQUES))
        self.target = nn.Linear(channels, len(TARGETS))
        self.outcome = nn.Linear(channels, len(OUTCOMES))
        self.impact = nn.Linear(channels, len(IMPACTS))

    def forward(self, x: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
        if self.mirror:
            n = 2 * N_FEAT + 2
            right = x[:, :1, 2 * N_FEAT + 1 : 2 * N_FEAT + 2] > 0.5  # [B, 1, 1]
            head = x[..., :n]
            idx, sign = cast(torch.Tensor, self.mirror_idx), cast(torch.Tensor, self.mirror_sign)
            flipped = head[..., idx] * sign
            x = torch.cat([torch.where(right, flipped, head), x[..., n:]], dim=-1)
        if self.geom:
            x = torch.cat([x, _arm_geometry(x[..., :N_FEAT])], dim=-1)
        h = self.body(x.transpose(1, 2))
        if self.readout == "flat":
            h = self.mix(h.flatten(1))
        else:
            h = self.mix(torch.cat([h.mean(dim=2), h.amax(dim=2)], dim=1))
        return self.technique(h), self.target(h), self.outcome(h), self.impact(h)


class Ensemble(nn.Module):
    """Mean class probabilities of several attribute nets (the exported model)."""

    def __init__(self, models: list[AttributeNet]) -> None:
        super().__init__()
        self.models = nn.ModuleList(models)

    def forward(self, x: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
        outs = [[torch.softmax(h, dim=1) for h in m(x)] for m in self.models]
        n = float(len(outs))
        return (
            sum(o[0] for o in outs) / n,
            sum(o[1] for o in outs) / n,
            sum(o[2] for o in outs) / n,
            sum(o[3] for o in outs) / n,
        )  # pyright: ignore[reportReturnType]


HEADS = ["technique", "target", "outcome", "impact"]
OPSET = 18  # the exporter cannot convert this net down to 17


def export(models: list[AttributeNet], rounds: list[Round], punches: list[Punch], out: Path) -> None:
    """ONNX of the ensemble plus golden in- and outputs of three real punches (parity checked)."""
    ens = Ensemble([m.cpu().eval() for m in models]).eval()
    picks = [punches[len(punches) * k // 4] for k in (1, 2, 3)]
    feeds = [{"x": inputs(rounds, [p], None, models[0].lead)[0]} for p in picks]
    torch.onnx.export(
        ens,
        (torch.from_numpy(feeds[0]["x"]),),
        str(out / "model.onnx"),
        input_names=["x"],
        output_names=HEADS,
        opset_version=OPSET,
        dynamo=True,
    )
    outs = run_cpu(out / "model.onnx", feeds)
    with torch.no_grad():
        for f, o in zip(feeds, outs, strict=True):
            ref = {k: v.numpy() for k, v in zip(HEADS, ens(torch.from_numpy(f["x"])), strict=True)}
            d = max_abs_diff(ref, o)
            if d > 1e-4:
                raise SystemExit(f"export parity failed: {d:.2e}")
    write_golden(out / "golden.npz", feeds, outs)


def labels(punches: list[Punch]) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    return (
        torch.tensor([p.technique for p in punches]),
        torch.tensor([p.target for p in punches]),
        torch.tensor([p.outcome for p in punches]),
        torch.tensor([p.impact for p in punches]),
    )


def train(
    rounds: list[Round],
    punches: list[Punch],
    seed: int,
    steps: int = 3000,
    image: bool = False,
    cfg: NetConfig | None = None,
) -> AttributeNet:
    cfg = cfg or NetConfig()
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    dev = device()
    model = AttributeNet(N_IN + (N_IMAGE if image else 0) + (2 if cfg.lead else 0), cfg=cfg).to(dev)
    opt = torch.optim.AdamW(model.parameters(), lr=2e-3, weight_decay=1e-2)
    sched = torch.optim.lr_scheduler.OneCycleLR(opt, max_lr=2e-3, total_steps=steps)
    ce = nn.CrossEntropyLoss(ignore_index=-1)
    ce_t = ce
    if cfg.balanced:

        def weights(vals: list[int], n: int) -> torch.Tensor:
            cnt = np.bincount([v for v in vals if v >= 0], minlength=n).astype(np.float64)
            w = 1.0 / np.sqrt(np.maximum(cnt, 1.0))
            return torch.tensor(w / (w * cnt).sum() * cnt.sum(), dtype=torch.float32, device=dev)

        ce_t = nn.CrossEntropyLoss(weights([p.technique for p in punches], len(TECHNIQUES)), ignore_index=-1)
    unknown = OUTCOMES.index("unknown")
    model.train()
    for _ in range(steps):
        batch = [punches[j] for j in rng.integers(0, len(punches), 128)]
        x, _ = inputs(rounds, batch, rng, cfg.lead)
        t, g, o, i = (v.to(dev) for v in labels(batch))
        if cfg.ignore_unknown:
            o = torch.where(o == unknown, torch.full_like(o, -1), o)
        lt, lg, lo, li = model(torch.from_numpy(x).to(dev))
        loss = ce_t(lt, t) + ce(lg, g) + ce(lo, o) + (ce(li, i) if bool((i >= 0).any()) else 0.0)
        opt.zero_grad()
        loss.backward()
        opt.step()
        sched.step()
    return model.eval()


@torch.no_grad()
def predict(models: list[AttributeNet], rounds: list[Round], punches: list[Punch]) -> list[np.ndarray]:
    x, _ = inputs(rounds, punches, None, models[0].lead)
    dev = next(models[0].parameters()).device
    outs = [[torch.softmax(h, dim=1).cpu().numpy() for h in m(torch.from_numpy(x).to(dev))] for m in models]
    return [np.mean([o[k] for o in outs], axis=0) for k in range(4)]


def macro_f1(true: np.ndarray, pred: np.ndarray, n: int) -> float:
    f1s = []
    for c in range(n):
        tp = int(((pred == c) & (true == c)).sum())
        fp = int(((pred == c) & (true != c)).sum())
        fn = int(((pred != c) & (true == c)).sum())
        if tp + fn > 0:
            f1s.append(2 * tp / max(2 * tp + fp + fn, 1))
    return float(np.mean(f1s)) if f1s else 0.0


def auc(score: np.ndarray, pos: np.ndarray) -> float:
    """Area under the ROC curve (rank form)."""
    order = np.argsort(score)
    ranks = np.empty(len(score))
    ranks[order] = np.arange(1, len(score) + 1)
    n_pos, n_neg = int(pos.sum()), int((~pos).sum())
    if n_pos == 0 or n_neg == 0:
        return float("nan")
    return float((ranks[pos].sum() - n_pos * (n_pos + 1) / 2) / (n_pos * n_neg))


def spearman(a: np.ndarray, b: np.ndarray) -> float:
    """Rank correlation (average ranks for ties)."""

    def ranks(v: np.ndarray) -> np.ndarray:
        order = np.argsort(v, kind="stable")
        r = np.empty(len(v))
        r[order] = np.arange(len(v), dtype=float)
        for x in np.unique(v):
            r[v == x] = r[v == x].mean()
        return r

    ra, rb = ranks(a), ranks(b)
    if ra.std() == 0 or rb.std() == 0:
        return float("nan")
    return float(np.corrcoef(ra, rb)[0, 1])


def evaluate(probs: list[np.ndarray], punches: list[Punch]) -> dict[str, float]:
    t, g, o = (np.array(v) for v in zip(*[(p.technique, p.target, p.outcome) for p in punches], strict=True))
    out: dict[str, float] = {}
    m = t >= 0
    out["technique_macro_f1"] = macro_f1(t[m], probs[0][m].argmax(1), len(TECHNIQUES))
    major = np.bincount(t[m], minlength=len(TECHNIQUES)).argmax()
    out["technique_macro_f1_majority"] = macro_f1(t[m], np.full(m.sum(), major), len(TECHNIQUES))
    out["technique_accuracy"] = float((probs[0][m].argmax(1) == t[m]).mean())
    m = g >= 0
    out["target_accuracy"] = float((probs[1][m].argmax(1) == g[m]).mean())
    out["target_accuracy_majority"] = float(max(np.mean(g[m] == 0), np.mean(g[m] == 1)))
    m = (o >= 0) & (o != OUTCOMES.index("unknown"))
    landed = (o[m] == 0) | (o[m] == 1)
    out["landed_auc"] = auc(probs[2][m][:, 0] + probs[2][m][:, 1], landed)
    out["landed_share"] = float(landed.mean())
    out["outcome_accuracy"] = float((probs[2][o >= 0].argmax(1) == o[o >= 0]).mean())
    imp = np.array([p.impact for p in punches])
    m = imp >= 0
    if m.any():
        out["impact_accuracy"] = float((probs[3][m].argmax(1) == imp[m]).mean())
        out["impact_accuracy_majority"] = float(np.bincount(imp[m], minlength=len(IMPACTS)).max() / m.sum())
        expected = probs[3][m] @ np.arange(len(IMPACTS))
        out["impact_spearman"] = spearman(expected, imp[m].astype(float))
        out["impact_rated"] = float(m.sum())
    out["punches"] = float(len(punches))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, default=Path("data/datasets/strike_v4.json"))
    ap.add_argument("--attr-set", default="attr_v1")
    ap.add_argument("--seeds", type=int, nargs="+", default=[7, 11, 23])
    ap.add_argument("--steps", type=int, default=3000)
    ap.add_argument("--image", choices=["none", "dino"], default="none", help="add the DINOv2 image features")
    ap.add_argument("--oof", type=Path, help="write out-of-fold predictions of every punch here (5 folds by video)")
    ap.add_argument(
        "--eval-set",
        nargs="+",
        help="attribute sets whose test labels are measured (default: --attr-set), to compare on the same labels",
    )
    ap.add_argument("--register", action="store_true", help="log to MLflow, export ONNX and register a version")
    ap.add_argument(
        "--models-from",
        type=Path,
        help="with --register: the trained weights of each seed (seed_<n>.pt, e.g. from Modal)",
    )
    ap.add_argument("--before", type=int, default=WIN.before, help="window steps before the start (30 Hz)")
    ap.add_argument("--after", type=int, default=WIN.after, help="window steps after the start (30 Hz)")
    ap.add_argument("--channels", type=int, default=64)
    ap.add_argument("--dilations", type=int, nargs="+", default=[1, 2, 4])
    ap.add_argument("--readout", choices=["pool", "flat"], default="pool")
    ap.add_argument("--ignore-unknown", action="store_true", help="leave outcome unknown out of the outcome loss")
    ap.add_argument("--mirror", action="store_true", help="mirror right-hand punches inside the net")
    ap.add_argument(
        "--geom", action="store_true", help="arm geometry of the punching arm as extra inputs (with --mirror)"
    )
    ap.add_argument("--balanced", action="store_true", help="class weights for technique")
    ap.add_argument("--lead", action="store_true", help="whether the punching hand leads (from the stance) as input")
    args = ap.parse_args()
    image = args.image == "dino"
    set_window(args.before, args.after)
    cfg = NetConfig(
        args.channels,
        tuple(args.dilations),
        args.readout,
        args.ignore_unknown,
        args.mirror,
        args.geom,
        args.balanced,
        args.lead,
    )
    if args.oof is not None:
        oof(args.dataset, args.attr_set, args.oof, args.seeds[0], args.steps, image)
        return
    tr_rounds, tr = load(args.dataset, args.attr_set, "train", image)
    print(json.dumps({"train_rounds": len(tr_rounds), "train_punches": len(tr)}), flush=True)
    if not args.register:
        models = [train(tr_rounds, tr, s, args.steps, image, cfg) for s in args.seeds]
        for eval_set in args.eval_set or [args.attr_set]:
            te_rounds, te = load(args.dataset, eval_set, "test", image)
            result = {k: round(v, 3) for k, v in evaluate(predict(models, te_rounds, te), te).items()}
            print(json.dumps({"eval_set": eval_set, "test_rounds": len(te_rounds)} | result), flush=True)
        return
    if image:
        raise SystemExit("--register exports the keypoint model only (no --image)")
    dvc_files = [ROOT / "data/labels.dvc", ROOT / "data/datasets.dvc"]
    params = {
        "dataset": str(args.dataset),
        "attr_set": args.attr_set,
        "seeds": ",".join(map(str, args.seeds)),
        "steps": args.steps,
        "train_rounds": len(tr_rounds),
        "train_punches": len(tr),
        "before": WIN.before,
        "after": WIN.after,
        "net": json.dumps(cfg.__dict__),
    }
    with start_run("strike-attributes", "strike-attributes-v1", params, data_version(dvc_files)) as run:
        if args.models_from is not None:
            models = [load_weights(args.models_from / f"seed_{s}.pt", image, cfg) for s in args.seeds]
            mlflow.log_param("trained_on", "modal")
        else:
            models = [train(tr_rounds, tr, s, args.steps, image, cfg) for s in args.seeds]
        te_rounds, te = load(args.dataset, args.attr_set, "test", image)
        result = evaluate(predict(models, te_rounds, te), te)
        mlflow.log_metrics({f"test_{k}": v for k, v in result.items() if np.isfinite(v)})
        print(json.dumps({"eval_set": args.attr_set} | {k: round(v, 3) for k, v in result.items()}), flush=True)
        version = next_version("strike-attributes")
        commit, dirty = git_info()
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "model"
            d.mkdir()
            export(models, te_rounds, te, d)
            got_opset = max(
                o.version for o in onnx.load(str(d / "model.onnx")).opset_import if o.domain in ("", "ai.onnx")
            )
            if got_opset != OPSET:
                raise SystemExit(f"exported opset {got_opset}, expected {OPSET}")
            manifest = build_manifest(
                name="strike-attributes",
                version=version,
                onnx_path=d / "model.onnx",
                run_id=run.info.run_id,
                git_commit=commit,
                git_dirty=dirty,
                data_version=data_version(dvc_files),
                opset=OPSET,
                preprocessing={
                    "window_s": WIN.steps / 30.0,
                    "params": {
                        "rate_hz": 30.0,
                        "before_steps": float(WIN.before),
                        "after_steps": float(WIN.after),
                        "lead": float(cfg.lead),
                    },
                },
            )
            write_manifest(d / "model.json", manifest)
            mlflow.log_artifacts(str(d), artifact_path="model")
            got = register("strike-attributes", run)
            if got != version:
                raise SystemExit(f"registry gave version {got}, expected {version}")
        print(f"registered strike-attributes version {version} (run {run.info.run_id})", flush=True)


def load_weights(path: Path, image: bool, cfg: NetConfig) -> AttributeNet:
    """A net trained elsewhere (state dict of `train`), for registering it here."""
    model = AttributeNet(N_IN + (N_IMAGE if image else 0) + (2 if cfg.lead else 0), cfg=cfg)
    model.load_state_dict(torch.load(path, map_location="cpu"))
    return model.to(device()).eval()


def oof(ds_path: Path, attr_set: str, out: Path, seed: int, steps: int, image: bool) -> None:
    """Out-of-fold class probabilities for every punch: 5 folds by video, one model per fold."""
    rounds, punches = load(ds_path, attr_set, None, image)
    videos = sorted({rounds[p.rd].video_id for p in punches})
    fold = {v: k % 5 for k, v in enumerate(np.random.default_rng(seed).permutation(videos))}
    result: dict[str, dict[str, dict[str, list[float]]]] = {}
    for k in range(5):
        tr = [p for p in punches if fold[rounds[p.rd].video_id] != k]
        te = [p for p in punches if fold[rounds[p.rd].video_id] == k]
        probs = predict([train(rounds, tr, seed, steps, image)], rounds, te)
        print(json.dumps({"fold": k, "train": len(tr), "test": len(te)}), flush=True)
        for j, p in enumerate(te):
            result.setdefault(p.src, {})[str(p.idx)] = {
                name: [round(float(x), 4) for x in probs[h][j]]
                for h, name in enumerate(("technique", "target", "outcome", "impact"))
            }
    out.write_text(json.dumps(result))
    print(json.dumps({"oof": str(out), "punches": len(punches)}), flush=True)


if __name__ == "__main__":
    main()
