"""Copy label files onto the fighters of a new analysis (other pose model, other groups).

A and B of a new run may differ from the run the labels were made on, also within a
round (a swap in one run only). Per 30 Hz step the old fighter boxes are matched to the
new ones (box overlap above 0.5); each strike, feint and reviewed second goes to the new
fighter that matched its old one at that time, else to the round's majority mapping.
Attribute fields stay with their strike. The source label files are never changed.

    uv run python scripts/remap_labels.py --dataset data/datasets/strike_v5.json \
        --runs ~/BoxingGPT-data/runs_eval/pose_l --set pose_l --out-dataset data/datasets/strike_v6.json \
        [--attr-set attr_v1 --out-attr-set attr_pose_l]

`--runs` holds one run folder per round, named `<video>_r<round>` (worker `--out`).
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

import numpy as np

from boxinggpt_ml.data.fighters import RATE_HZ, Fighters, load_fighters
from boxinggpt_ml.env import ROOT, load_env


def iou(a: np.ndarray, b: np.ndarray) -> float:
    """Overlap of two boxes given as x, y, width, height."""
    w = max(0.0, min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]))
    h = max(0.0, min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1]))
    return float(w * h / max(a[2] * a[3] + b[2] * b[3] - w * h, 1e-9))


def step_map(old: Fighters, new: Fighters, t: np.ndarray) -> np.ndarray:
    """Per time step and old fighter: the new fighter (0, 1) or -1 when no box matches."""
    out = np.full((len(t), 2), -1, int)
    for k, tk in enumerate(t):
        i, j = int(np.searchsorted(old.t, tk)), int(np.searchsorted(new.t, tk))
        if i >= len(old.t) or j >= len(new.t) or abs(old.t[i] - tk) > 0.05 or abs(new.t[j] - tk) > 0.05:
            continue
        for g in range(2):
            if np.isnan(old.kpt[i, g, 0, 0]):
                continue
            best = [iou(old.bbox[i, g], new.bbox[j, h]) if not np.isnan(new.kpt[j, h, 0, 0]) else 0.0 for h in range(2)]
            if max(best) > 0.5:
                out[k, g] = int(np.argmax(best))
    return out


def remap(
    lab: dict[str, Any], new_key: str, runs_root: Path, extra: list[dict[str, Any]]
) -> tuple[dict[str, Any], list[dict[str, Any]], dict[str, int]]:
    """The label `lab` (and attribute copies `extra` of it) on the groups `new_key`."""
    vid = lab["bout_video_id"]
    old = load_fighters(runs_root / vid, lab["analysis_groups_key"])
    new = load_fighters(runs_root / vid, new_key)
    t0, t1 = float(lab["t_start_s"]), float(lab["t_end_s"])
    t = np.arange(t0, t1, 1.0 / RATE_HZ)
    m = step_map(old, new, t)
    same = int((m[:, 0] == 0).sum() + (m[:, 1] == 1).sum())
    swap = int((m[:, 0] == 1).sum() + (m[:, 1] == 0).sum())
    major = [1, 0] if swap > same else [0, 1]

    def group_at(ts: float, g: str) -> str:
        gi = 0 if g == "A" else 1
        k = min(int(np.searchsorted(t, ts)), len(t) - 1)
        h = m[k, gi] if m[k, gi] >= 0 else major[gi]
        return "AB"[h]

    def move(d: dict[str, Any]) -> dict[str, Any]:
        out = json.loads(json.dumps(d))
        out["analysis_groups_key"] = new_key
        for key in ("strikes", "feints"):
            for s in out.get(key, []):
                s["group"] = group_at(float(s["t_s"]), s["group"])
        by_old = d.get("reviewed_windows_by_group") or {"A": d["reviewed_windows"], "B": d["reviewed_windows"]}
        rev = np.zeros((len(t), 2), bool)
        for gi, g in enumerate("AB"):
            seen = np.zeros(len(t), bool)
            for a, b in by_old[g]:
                seen |= (t >= a) & (t <= b)
            to = np.where(m[:, gi] >= 0, m[:, gi], major[gi])
            for h in range(2):
                rev[:, h] |= seen & (to == h)
        out["reviewed_windows_by_group"] = {g: windows(t, rev[:, h]) for h, g in enumerate("AB")}
        out["remapped_from"] = d["analysis_groups_key"]
        return out

    return move(lab), [move(x) for x in extra], {"same": same, "swap": swap}


def windows(t: np.ndarray, on: np.ndarray) -> list[list[float]]:
    """Time windows where `on` holds."""
    out: list[list[float]] = []
    start = None
    for k, v in enumerate(on):
        if v and start is None:
            start = float(t[k])
        if not v and start is not None:
            out.append([round(start, 3), round(float(t[k - 1]), 3)])
            start = None
    if start is not None:
        out.append([round(start, 3), round(float(t[-1]), 3)])
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dataset", type=Path, required=True)
    ap.add_argument("--runs", type=Path, required=True, help="folder with one run per round: <video>_r<round>")
    ap.add_argument("--set", required=True, help="label set for the copies")
    ap.add_argument("--out-dataset", type=Path, required=True)
    ap.add_argument("--attr-set", default=None, help="attribute set to carry along (copies into --out-attr-set)")
    ap.add_argument("--out-attr-set", default=None)
    args = ap.parse_args()
    env = load_env()
    runs_root = env.ml_data_root / "runs"
    labels_root = ROOT / "data/labels/strikes"
    ds = json.loads((ROOT / args.dataset).read_text())
    rounds = []
    for e in ds["rounds"]:
        src = ROOT / e["labels"]
        lab = json.loads(src.read_text())
        run = args.runs.expanduser() / f"{e['video_id']}_r{e['round']}" / "run.json"
        if not run.exists():
            raise SystemExit(f"no run for {e['video_id']} round {e['round']}: {run}")
        new_key = json.loads(run.read_text())["stages"]["groups"]["key"]
        extra = []
        attr = labels_root / str(args.attr_set) / e["video_id"] / src.name if args.attr_set else None
        if attr is not None and attr.exists():
            extra.append(json.loads(attr.read_text()))
        out, out_extra, stat = remap(lab, new_key, runs_root, extra)
        dst = labels_root / args.set / e["video_id"] / src.name
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(json.dumps(out, indent=1) + "\n")
        if out_extra and args.out_attr_set:
            a_dst = labels_root / args.out_attr_set / e["video_id"] / src.name
            a_dst.parent.mkdir(parents=True, exist_ok=True)
            a_dst.write_text(json.dumps(out_extra[0], indent=1) + "\n")
        rounds.append(dict(e, labels=str(dst.relative_to(ROOT))))
        print(json.dumps({"round": f"{e['video_id'][:8]} r{e['round']}", **stat}), flush=True)
    name = Path(args.out_dataset).stem
    (ROOT / args.out_dataset).write_text(json.dumps({"name": name, "rounds": rounds}, indent=1) + "\n")
    print(f"{name}: {len(rounds)} rounds in set {args.set}")


if __name__ == "__main__":
    main()
