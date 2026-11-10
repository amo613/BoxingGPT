"""Build review sheets for one round of a start video.

Example:
    uv run python scripts/strike_candidates.py --video-id <id> --t-start 63.2 --t-end 243.1 --round 1 [--mode full]
"""

from __future__ import annotations

import argparse
import json

from boxinggpt_ml.data.fighters import groups_key, load_fighters, resample_30hz
from boxinggpt_ml.data.review import make_items, render, save_items
from boxinggpt_ml.env import load_env


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--video-id", required=True)
    ap.add_argument("--t-start", type=float, required=True)
    ap.add_argument("--t-end", type=float, required=True)
    ap.add_argument("--round", type=int, required=True)
    ap.add_argument("--mode", choices=["candidates", "full"], default="candidates")
    ap.add_argument("--threshold", type=float, default=1.5, help="extension speed in torso lengths per second")
    ap.add_argument("--random-share", type=float, default=0.1)
    ap.add_argument("--suffix", default="", help="appended to the review folder (a second independent labelling)")
    ap.add_argument("--groups-key", help="A and B of this groups cache entry (the key of an earlier label file)")
    args = ap.parse_args()
    env = load_env()
    run_dir = env.ml_data_root / "runs" / args.video_id
    video = env.ml_data_root / "videos" / args.video_id / "source.mp4"
    f = load_fighters(run_dir, args.groups_key)
    seq = resample_30hz(f, args.t_start, args.t_end)
    items, _ = make_items(seq, args.threshold, args.random_share, args.mode)
    out = env.ml_data_root / "review" / args.video_id / f"r{args.round}_{args.mode}{args.suffix}"
    rows, px = (5, 200) if args.mode == "full" else (4, 190)
    sheets = render(video, f, items, out, rows, px)
    meta = {
        "video_id": args.video_id,
        "round": args.round,
        "t_start": args.t_start,
        "t_end": args.t_end,
        "mode": args.mode,
        "threshold": args.threshold,
        "random_share": args.random_share,
        "groups_key": args.groups_key or groups_key(run_dir),
        # Guide 2 also marks feints (docs/review_guide.md).
        "guide": 2,
    }
    save_items(out / "items.json", items, meta)
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    kinds = {k: sum(1 for it in items if it.kind == k) for k in ("candidate", "random", "full")}
    print(json.dumps({"out": str(out), "sheets": len(sheets), **kinds}))


if __name__ == "__main__":
    main()
