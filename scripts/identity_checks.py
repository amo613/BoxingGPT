"""Identity check sheets (group checks, Spec 0004a): sampled frames with every
posed person numbered, for a labeller to say who is who.

uv run python scripts/identity_checks.py --run-json <run.json> --n 24 --out <dir>

Writes `<out>/items.json` (per item: frame, time, numbered persons with
detection, pose, track and the group the analysis gave them) and
`<out>/sheet_NNN.jpg` with 4 tiles each. The tiles never show A or B, so the
labeller judges independently of the analysis.
"""

from __future__ import annotations

import argparse
import itertools
import json
from pathlib import Path

import cv2
import numpy as np

TILE_W, TILE_H, HEAD = 800, 450, 28


def stage_dir(run: dict[str, object], name: str, root: Path) -> Path:
    stages = run["stages"]
    assert isinstance(stages, dict)
    return root / "analysis" / str(stages[name]["key"])


def load(run_json: Path) -> dict[str, object]:
    run = json.loads(run_json.read_text())
    root = run_json.parents[2]
    det_dir = stage_dir(run, "detect", root)
    frames = json.loads((det_dir / "frames.json").read_text())
    det = np.load(det_dir / "detect.npz")
    pose = np.load(stage_dir(run, "pose", root) / "pose.npz")
    track = np.load(stage_dir(run, "track", root) / "track.npz")
    fighters = np.load(stage_dir(run, "groups", root) / "fighters.npz")
    return {
        "run": run,
        "frames": frames,
        "start": det["start"],
        "bbox": det["bbox"],
        "pose_det": pose["det"],
        "det_track": track["det_track"],
        "usable": track["usable"],
        "f_track": fighters["track"],
        "live": fighters["live"].astype(bool),
    }


def persons_of(d: dict[str, object]) -> list[list[tuple[int, int]]]:
    """Per frame: (detection, pose) of every person with a pose and a track."""
    start = np.asarray(d["start"])
    pose_det = np.asarray(d["pose_det"])
    det_track = np.asarray(d["det_track"])
    usable = np.asarray(d["usable"])
    n = len(start) - 1
    out: list[list[tuple[int, int]]] = [[] for _ in range(n)]
    det_frame = np.searchsorted(start, np.arange(start[-1]), side="right") - 1
    for p, dd in enumerate(pose_det):
        if det_track[dd] >= 0 and usable[p]:
            out[int(det_frame[dd])].append((int(dd), p))
    return out


def sample(persons: list[list[tuple[int, int]]], t: list[float], live: np.ndarray, n: int, seed: int) -> list[int]:
    rng = np.random.default_rng(seed)
    many = [f for f in range(len(persons)) if live[f] and len(persons[f]) >= 3]
    two = [f for f in range(len(persons)) if live[f] and len(persons[f]) == 2]
    picked: list[int] = []
    for pool, k in ((many, n // 2), (two, n - n // 2)):
        if not pool:
            continue
        k = min(k + max(0, n // 2 - len(many)) * (pool is two), len(pool))
        edges = np.linspace(0, len(pool), k + 1).astype(int)
        for a, b in itertools.pairwise(edges):
            if b > a:
                picked.append(pool[int(rng.integers(a, b))])
    picked = sorted(set(picked))
    keep: list[int] = []
    for f in picked:
        if not keep or t[f] - t[keep[-1]] >= 2.0:
            keep.append(f)
    return keep


def tile(frame: np.ndarray, boxes: list[np.ndarray], head: str) -> np.ndarray:
    xs = [b[0] for b in boxes] + [b[0] + b[2] for b in boxes]
    ys = [b[1] for b in boxes] + [b[1] + b[3] for b in boxes]
    h, w = frame.shape[:2]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    mx, my = 0.15 * (x1 - x0) + 40, 0.15 * (y1 - y0) + 40
    x0, x1, y0, y1 = max(0, x0 - mx), min(w, x1 + mx), max(0, y0 - my), min(h, y1 + my)
    # Widen to 16:9 around the centre.
    cw, ch = x1 - x0, y1 - y0
    if cw / ch < 16 / 9:
        extra = ch * 16 / 9 - cw
        x0, x1 = max(0, x0 - extra / 2), min(w, x1 + extra / 2)
    else:
        extra = cw * 9 / 16 - ch
        y0, y1 = max(0, y0 - extra / 2), min(h, y1 + extra / 2)
    crop = frame[int(y0) : int(y1), int(x0) : int(x1)].copy()
    s = min(TILE_W / crop.shape[1], TILE_H / crop.shape[0])
    crop = cv2.resize(crop, (int(crop.shape[1] * s), int(crop.shape[0] * s)), interpolation=cv2.INTER_AREA)
    canvas = np.zeros((TILE_H + HEAD, TILE_W, 3), np.uint8)
    canvas[HEAD : HEAD + crop.shape[0], : crop.shape[1]] = crop
    placed: list[tuple[int, int]] = []
    for i, b in enumerate(boxes):
        bx, by = (b[0] - x0) * s, (b[1] - y0) * s + HEAD
        bw, bh = b[2] * s, b[3] * s
        cv2.rectangle(canvas, (int(bx), int(by)), (int(bx + bw), int(by + bh)), (0, 230, 255), 2)
        org = (int(bx) + 4, max(HEAD + 26, int(by) + 30))
        while any(abs(org[0] - px) < 30 and abs(org[1] - py) < 30 for px, py in placed):
            org = (org[0], org[1] + 34)
        placed.append(org)
        cv2.putText(canvas, str(i + 1), org, cv2.FONT_HERSHEY_SIMPLEX, 1.0, (0, 0, 0), 6, cv2.LINE_AA)
        cv2.putText(canvas, str(i + 1), org, cv2.FONT_HERSHEY_SIMPLEX, 1.0, (0, 230, 255), 2, cv2.LINE_AA)
    cv2.putText(canvas, head, (6, 20), cv2.FONT_HERSHEY_SIMPLEX, 0.6, (255, 255, 255), 1, cv2.LINE_AA)
    return canvas


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--run-json", type=Path, required=True)
    ap.add_argument("--n", type=int, default=24)
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    d = load(args.run_json)
    frames = d["frames"]
    assert isinstance(frames, dict)
    t: list[float] = frames["t"]
    persons = persons_of(d)
    picked = sample(persons, t, np.asarray(d["live"]), args.n, args.seed)
    bbox = np.asarray(d["bbox"])
    det_track = np.asarray(d["det_track"])
    f_track = np.asarray(d["f_track"])
    run = d["run"]
    assert isinstance(run, dict)
    cap = cv2.VideoCapture(str(run["video"]))
    args.out.mkdir(parents=True, exist_ok=True)
    items: list[dict[str, object]] = []
    tiles: list[np.ndarray] = []
    for k, f in enumerate(picked):
        cap.set(cv2.CAP_PROP_POS_FRAMES, int(frames["index"][f]))
        ok, img = cap.read()
        if not ok:
            continue
        ps = sorted(persons[f], key=lambda dp: float(bbox[dp[0]][0]))
        boxes = [bbox[dd] for dd, _ in ps]
        group = []
        for dd, _ in ps:
            tr = int(det_track[dd])
            group.append("A" if tr == f_track[f][0] else "B" if tr == f_track[f][1] else None)
        items.append(
            {
                "id": k,
                "frame": int(f),
                "t": float(t[f]),
                "persons": [
                    {
                        "n": i + 1,
                        "det": dd,
                        "pose": p,
                        "track": int(det_track[dd]),
                        "bbox": [float(v) for v in bbox[dd]],
                        "group": g,
                    }
                    for i, ((dd, p), g) in enumerate(zip(ps, group, strict=True))
                ],
            }
        )
        tiles.append(tile(img, boxes, f"#{k}  t={t[f]:.1f}s"))
    cap.release()
    sheets = []
    for s in range(0, len(tiles), 4):
        part = tiles[s : s + 4]
        while len(part) < 4:
            part.append(np.zeros_like(tiles[0]))
        sheet = np.vstack([np.hstack(part[:2]), np.hstack(part[2:])])
        name = f"sheet_{s // 4:03d}.jpg"
        cv2.imwrite(str(args.out / name), sheet, [cv2.IMWRITE_JPEG_QUALITY, 88])
        sheets.append({"sheet": name, "items": [it["id"] for it in items[s : s + 4]]})
    meta = {
        "bout_video_id": run["bout_video_id"],
        "groups_key": run["stages"]["groups"]["key"],
        "items": items,
        "sheets": sheets,
    }
    (args.out / "items.json").write_text(json.dumps(meta, indent=1))
    print(args.out, len(items), "items", len(sheets), "sheets")


if __name__ == "__main__":
    main()
