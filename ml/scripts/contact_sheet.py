"""Contact sheet of video frames with time stamps (for round boundaries, gongs and checks).

uv run python scripts/contact_sheet.py --video-id <id> --from 88 --to 112 --step 2 --out sheet.jpg
"""

from __future__ import annotations

import argparse
from pathlib import Path

import cv2
import numpy as np

from boxinggpt_ml.env import load_env


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--video-id", required=True)
    ap.add_argument("--from", dest="t0", type=float, required=True)
    ap.add_argument("--to", dest="t1", type=float, required=True)
    ap.add_argument("--step", type=float, default=2.0)
    ap.add_argument("--cols", type=int, default=6)
    ap.add_argument("--width", type=int, default=320)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    env = load_env()
    cap = cv2.VideoCapture(str(env.ml_data_root / "videos" / args.video_id / "source.mp4"))
    tiles = []
    t = args.t0
    while t <= args.t1 + 1e-6:
        cap.set(cv2.CAP_PROP_POS_MSEC, t * 1000)
        ok, frame = cap.read()
        if ok:
            h = int(frame.shape[0] * args.width / frame.shape[1])
            tile = cv2.resize(frame, (args.width, h), interpolation=cv2.INTER_AREA)
            cv2.putText(tile, f"{t:.1f}", (6, 24), cv2.FONT_HERSHEY_SIMPLEX, 0.7, (0, 0, 0), 4)
            cv2.putText(tile, f"{t:.1f}", (6, 24), cv2.FONT_HERSHEY_SIMPLEX, 0.7, (0, 255, 255), 2)
            tiles.append(tile)
        t += args.step
    cap.release()
    if not tiles:
        raise SystemExit("no frames")
    h, w = tiles[0].shape[:2]
    while len(tiles) % args.cols:
        tiles.append(np.zeros((h, w, 3), np.uint8))
    rows = [np.hstack(tiles[i : i + args.cols]) for i in range(0, len(tiles), args.cols)]
    cv2.imwrite(str(args.out), np.vstack(rows), [cv2.IMWRITE_JPEG_QUALITY, 85])
    print(args.out)


if __name__ == "__main__":
    main()
