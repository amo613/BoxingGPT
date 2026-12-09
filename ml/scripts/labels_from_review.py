"""Turn review decisions into a `strike_labels_v1` file.

Decisions (`decisions.jsonl` next to `items.json`), one object per line:
  candidate/random items: {"id": 12, "hands": ["left"]}       (empty list: no strike)
  full items:             {"id": 5, "strikes": [{"hand": "right", "slot": 3}]}   (fighter of the row)
                          a mark with "kind": "feint" is a feint (review guide 2), not a strike

Onsets are refined from the pose: the arm extension speed is traced back from
its peak to a quarter of the peak (at most 0.3 s), which is the start of the
extension. `limb` follows the running stance of the fighter.

    uv run python scripts/labels_from_review.py --review-dir <dir> [--gongs 63.0 243.4]
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np

from boxinggpt_ml.data.fighters import RATE_HZ, groups_key, load_fighters, resample_30hz
from boxinggpt_ml.data.review import extension_speed
from boxinggpt_ml.env import ROOT, load_env


def refine(
    es: np.ndarray, t: np.ndarray, g: int, h: int, t_from: float, t_to: float, fallback: float, floor: float
) -> float:
    """Start of the arm extension near `fallback`, never earlier than `floor`."""
    a = int(np.clip(np.searchsorted(t, t_from), 0, len(t) - 1))
    b = int(np.clip(np.searchsorted(t, t_to), a + 1, len(t)))
    sig = es[:, g, h]
    i = a + int(np.argmax(sig[a:b]))
    peak = sig[i]
    if peak <= 0.2:
        return fallback
    j = i
    limit = max(0, i - int(0.3 * RATE_HZ), int(np.searchsorted(t, floor)))
    while j > limit and sig[j - 1] > 0.25 * peak:
        j -= 1
    return float(t[j])


def merge_windows(ws: list[tuple[float, float]]) -> list[list[float]]:
    out: list[list[float]] = []
    for a, b in sorted(ws):
        if out and a <= out[-1][1]:
            out[-1][1] = max(out[-1][1], b)
        else:
            out.append([a, b])
    return [[round(a, 3), round(b, 3)] for a, b in out]


def intersect(a: list[list[float]], b: list[list[float]]) -> list[list[float]]:
    out: list[list[float]] = []
    for x0, x1 in a:
        for y0, y1 in b:
            lo, hi = max(x0, y0), min(x1, y1)
            if hi - lo > 0.05:
                out.append([round(lo, 3), round(hi, 3)])
    return sorted(out)


def subtract(windows: list[list[float]], holes: list[list[float]]) -> list[list[float]]:
    out = windows
    for ha, hb in holes:
        nxt: list[list[float]] = []
        for a, b in out:
            if hb <= a or ha >= b:
                nxt.append([a, b])
                continue
            if ha > a:
                nxt.append([a, ha])
            if hb < b:
                nxt.append([hb, b])
        out = nxt
    return [[round(a, 3), round(b, 3)] for a, b in out if b - a > 0.05]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--review-dir", type=Path, required=True)
    ap.add_argument("--gongs", type=float, nargs="*", default=[])
    ap.add_argument("--labeled-by", default="claude")
    ap.add_argument("--set", default="seed_v1", help="label set folder under data/labels/strikes")
    args = ap.parse_args()
    env = load_env()
    meta_items = json.loads((args.review_dir / "items.json").read_text())
    meta, items = meta_items["meta"], {it["id"]: it for it in meta_items["items"]}
    decisions = [
        json.loads(line) for line in (args.review_dir / "decisions.jsonl").read_text().splitlines() if line.strip()
    ]
    vid = meta["video_id"]
    run_dir = env.ml_data_root / "runs" / vid
    # The sheets showed A and B of this analysis; the labels keep referring to it
    # (older review folders lack the key: keep the one of an existing label file).
    out = ROOT / "data" / "labels" / "strikes" / args.set / vid / f"{meta['round']}.json"
    previous = json.loads(out.read_text()).get("analysis_groups_key") if out.exists() else None
    gkey = str(meta.get("groups_key") or previous or groups_key(run_dir))
    f = load_fighters(run_dir, gkey)
    seq = resample_30hz(f, meta["t_start"] - 0.5, meta["t_end"] + 0.5)
    es = extension_speed(seq)
    strikes: list[dict[str, object]] = []
    feints: list[dict[str, object]] = []
    for d in decisions:
        it = items[d["id"]]
        if it["kind"] == "full":
            for s in d.get("strikes", []):
                g = int(it["fighter"]) if "fighter" not in s else (0 if s["fighter"] == "A" else 1)
                h = 0 if s["hand"] == "left" else 1
                ts = it["t_from"] + 0.1 * int(s["slot"])
                if s.get("kind") == "feint":
                    feints.append({"t_s": round(ts, 3), "group": "AB"[g], "hand": ("left", "right")[h]})
                    continue
                t_s = refine(es, seq.t, g, h, ts - 0.1, ts + 0.35, ts, ts - 0.15)
                t_s = min(max(t_s, ts - 0.1), ts + 0.1)
                strikes.append({"t": t_s, "g": g, "h": h, "row": d["id"]})
        else:
            g = int(it["fighter"])
            for hand in d.get("hands", []):
                h = 0 if hand == "left" else 1
                tc = float(it["t_center"])
                t_s = refine(es, seq.t, g, h, tc - 0.15, tc + 0.15, tc - 0.1, tc - 0.4)
                strikes.append({"t": t_s, "g": g, "h": h, "row": d["id"]})
    strikes.sort(key=lambda s: s["t"])  # type: ignore[arg-type,return-value]
    kept: list[dict[str, object]] = []
    for s in strikes:
        # The same punch marked in two rows (at a second boundary) counts once;
        # two marks in one row are always two punches.
        if any(
            k["g"] == s["g"] and k["h"] == s["h"] and k["row"] != s["row"] and abs(float(k["t"]) - float(s["t"])) < 0.08  # type: ignore[arg-type]
            for k in kept
        ):
            continue
        kept.append(s)
    majority = [
        int(np.bincount(np.clip(seq.stance[:, g], 0, 1)[seq.stance[:, g] >= 0], minlength=2).argmax())
        if (seq.stance[:, g] >= 0).any()
        else 0
        for g in range(2)
    ]
    out_strikes = []
    for s in kept:
        g, h, ts = int(s["g"]), int(s["h"]), float(s["t"])  # type: ignore[arg-type]
        i = int(np.clip(np.searchsorted(seq.t, ts), 0, len(seq.t) - 1))
        st = int(seq.stance[i, g]) if seq.stance[i, g] >= 0 else majority[g]
        lead = (h == 0) == (st == 0)
        out_strikes.append(
            {
                "t_s": round(ts, 3),
                "group": "AB"[g],
                "hand": ("left", "right")[h],
                "limb": "lead_hand" if lead else "rear_hand",
                "technique": None,
                "target": None,
                "outcome": None,
                "impact_rating": None,
            }
        )
    # Rows marked unclear (fighter hidden, replay) are not reviewed time for that
    # fighter: no negatives there. `reviewed_windows` keeps the time clear for both.
    by_group: dict[str, list[list[float]]] = {}
    for g in (0, 1):
        rows = [d for d in decisions if int(items[d["id"]]["fighter"]) in (g, -1)]
        unclear_g = merge_windows(
            [(float(items[d["id"]]["t_from"]), float(items[d["id"]]["t_to"])) for d in rows if d.get("unclear")]
        )
        if meta["mode"] == "full":
            by_group["AB"[g]] = subtract([[float(meta["t_start"]), float(meta["t_end"])]], unclear_g)
        else:
            by_group["AB"[g]] = merge_windows(
                [(float(items[d["id"]]["t_from"]), float(items[d["id"]]["t_to"])) for d in rows if not d.get("unclear")]
            )
    unclear = merge_windows(
        [(float(items[d["id"]]["t_from"]), float(items[d["id"]]["t_to"])) for d in decisions if d.get("unclear")]
    )
    reviewed = intersect(by_group["A"], by_group["B"])
    run_events = json.loads((run_dir / "events.json").read_text())
    segs = [
        {"start_s": max(s["start_s"], meta["t_start"]), "end_s": min(s["end_s"], meta["t_end"]), "kind": s["kind"]}
        for s in run_events["segments"]
        if s["end_s"] > meta["t_start"] and s["start_s"] < meta["t_end"]
    ]
    label = {
        "format": "strike_labels_v1",
        "bout_video_id": vid,
        "media_sha256": run_events["media_sha256"],
        "round": meta["round"],
        "t_start_s": meta["t_start"],
        "t_end_s": meta["t_end"],
        "complete": True,
        "labeled_by": args.labeled_by,
        "method": "candidate_review_v1" if meta["mode"] != "full" else "frame_by_frame_v1",
        "strikes": out_strikes,
        "reviewed_windows": reviewed,
        "reviewed_windows_by_group": by_group,
        "segments": segs,
        "gongs": args.gongs,
        "group_checks": [],
        "analysis_groups_key": gkey,
    }
    if int(meta.get("guide", 1)) >= 2:
        # Only rounds reviewed with guide 2 say anything about feints.
        label["feints"] = sorted(feints, key=lambda x: float(x["t_s"]))  # type: ignore[arg-type,return-value]
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(label, indent=1) + "\n")
    reviewed_s = {g: round(sum(b - a for a, b in w), 1) for g, w in by_group.items()}
    print(
        json.dumps(
            {
                "out": str(out),
                "strikes": len(out_strikes),
                "feints": len(feints),
                "reviewed_s": reviewed_s,
                "unclear_windows": len(unclear),
            }
        )
    )


if __name__ == "__main__":
    main()
