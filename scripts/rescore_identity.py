"""Write `items_<tag>.json` next to the identity checks with the groups of another
run (same video; persons matched by original frame and box overlap), for
`group_checks_eval.py --items-name`.

uv run python scripts/rescore_identity.py --runs-dir ~/BoxingGPT-data/runs_eval --tag eval
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np

from boxinggpt_ml.env import load_env


def iou(a: list[float] | np.ndarray, b: list[float] | np.ndarray) -> float:
    """Overlap of two boxes (x, y, w, h)."""
    x0, y0 = max(a[0], b[0]), max(a[1], b[1])
    x1, y1 = min(a[0] + a[2], b[0] + b[2]), min(a[1] + a[3], b[1] + b[3])
    inter = max(0.0, x1 - x0) * max(0.0, y1 - y0)
    return float(inter / max(a[2] * a[3] + b[2] * b[3] - inter, 1e-9))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs-dir", type=Path, required=True)
    ap.add_argument("--tag", required=True)
    args = ap.parse_args()
    env = load_env()
    root = env.ml_data_root
    for d in sorted((root / "review").glob("*/identity")):
        vid = d.parent.name
        run_json = args.runs_dir / vid / "run.json"
        if not run_json.exists():
            continue
        run = json.loads(run_json.read_text())
        old = json.loads((root / "runs_window_backup" / vid / "run.json").read_text())
        st = run["stages"]
        a = root / "analysis"
        # Same original frame and the best overlapping box (detections of another
        # window are numbered differently).
        old_index = json.loads((a / old["stages"]["detect"]["key"] / "frames.json").read_text())["index"]
        new_frames = json.loads((a / st["detect"]["key"] / "frames.json").read_text())["index"]
        pos = {int(i): k for k, i in enumerate(new_frames)}
        det = np.load(a / st["detect"]["key"] / "detect.npz")
        start, bbox = det["start"], det["bbox"]
        det_track = np.load(a / st["track"]["key"] / "track.npz")["det_track"]
        f_track = np.load(a / st["groups"]["key"] / "fighters.npz")["track"]
        meta = json.loads((d / "items.json").read_text())
        for it in meta["items"]:
            f = pos.get(int(old_index[it["frame"]]))
            for p in it["persons"]:
                p["group"] = None
                if f is None:
                    continue
                cand = bbox[start[f] : start[f + 1]]
                if not len(cand):
                    continue
                k = int(np.argmax([iou(p["bbox"], c) for c in cand]))
                if iou(p["bbox"], cand[k]) < 0.7:
                    continue
                tr = int(det_track[start[f] + k])
                if tr >= 0 and tr == f_track[f][0]:
                    p["group"] = "A"
                elif tr >= 0 and tr == f_track[f][1]:
                    p["group"] = "B"
        (d / f"items_{args.tag}.json").write_text(json.dumps(meta, indent=1))
        print(f"{vid[:8]}: rescored")


if __name__ == "__main__":
    main()
