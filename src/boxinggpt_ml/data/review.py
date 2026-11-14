"""Review sheets for labelling strikes (method `candidate_review_v1`).

Candidates are peaks of the arm extension speed (wrist moving away from the
own shoulder, in torso lengths per second) with a low threshold, merged over
both hands of a fighter; 10 % random windows check what the search misses.
Each item becomes a row of 8 crops from 0.3 s before to 0.4 s after the peak.
In `full` mode every second of the round becomes a row of 10 crops.
"""

from __future__ import annotations

import itertools
import json
import math
from collections.abc import Mapping
from dataclasses import asdict, dataclass, field
from pathlib import Path

import cv2
import numpy as np

from boxinggpt_ml.data.fighters import (
    L_ELBOW,
    L_HIP,
    L_SHOULDER,
    L_WRIST,
    NOSE,
    R_ELBOW,
    R_HIP,
    R_SHOULDER,
    R_WRIST,
    RATE_HZ,
    Fighters,
    Seq30,
)
from boxinggpt_ml.data.strike_features import body_frame

OFFSETS = [-0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4]
GROUP_COLOUR = {0: (30, 150, 255), 1: (255, 200, 40)}  # BGR: A orange, B cyan
LEFT_ARM = (120, 230, 60)  # BGR green
RIGHT_ARM = (180, 70, 255)  # BGR magenta
SKELETON = [(5, 6), (5, 11), (6, 12), (11, 12), (11, 13), (13, 15), (12, 14), (14, 16), (0, 5), (0, 6)]


def extension_speed(seq: Seq30) -> np.ndarray:
    """Arm extension speed [T, 2 fighters, 2 hands] in torso lengths per second (0 when unknown)."""
    t_len = seq.xy.shape[0]
    out = np.zeros((t_len, 2, 2), np.float32)
    for g in range(2):
        _, scale, ok = body_frame(seq.xy[:, g], seq.mask[:, g])
        for h, (s, w) in enumerate(((L_SHOULDER, L_WRIST), (R_SHOULDER, R_WRIST))):
            m = seq.mask[:, g, s] & seq.mask[:, g, w] & ok
            e = np.linalg.norm(seq.xy[:, g, w] - seq.xy[:, g, s], axis=1) / scale
            d = np.zeros(t_len, np.float32)
            d[1:] = (e[1:] - e[:-1]) * RATE_HZ
            valid = m.copy()
            valid[1:] &= m[:-1]
            valid[0] = False
            d = np.where(valid, d, 0.0)
            out[:, g, h] = np.convolve(d, np.ones(3) / 3, mode="same")
    return out


def peaks(signal: np.ndarray, threshold: float, half_width: int = 4) -> list[int]:
    """Indices of local maxima above `threshold` within ±`half_width` steps."""
    out: list[int] = []
    n = len(signal)
    for i in range(n):
        v = signal[i]
        if v < threshold:
            continue
        a, b = max(0, i - half_width), min(n, i + half_width + 1)
        if v >= signal[a:b].max() and (not out or i - out[-1] > half_width):
            out.append(i)
    return out


@dataclass
class Item:
    id: int
    kind: str  # candidate | random | full | dispute | zoom | punch | overview
    fighter: int  # 0 = A, 1 = B, -1 = both
    t_center: float
    t_from: float
    t_to: float
    frame_times: list[float]
    hands: list[str] = field(default_factory=list)  # hands with a peak (candidates)
    peak_value: float = 0.0


def make_items(
    seq: Seq30, threshold: float, random_share: float, mode: str, seed: int = 0
) -> tuple[list[Item], np.ndarray]:
    es = extension_speed(seq)
    items: list[Item] = []
    t0 = float(seq.t[0])
    t_end = float(seq.t[-1])
    if mode == "full":
        k = 0
        while t0 + k < t_end:
            a = t0 + k
            for g in range(2):
                items.append(Item(len(items), "full", g, a + 0.5, a, a + 1.0, [a + 0.1 * j for j in range(10)]))
            k += 1
        return items, es
    rng = np.random.default_rng(seed)
    hw = 4
    for g in range(2):
        found: list[tuple[int, str, float]] = []
        for h, name in enumerate(("left", "right")):
            sig = np.where(seq.live & seq.present[:, g], es[:, g, h], 0.0)
            found += [(i, name, float(sig[i])) for i in peaks(sig, threshold, hw)]
        found.sort()
        merged: list[list[tuple[int, str, float]]] = []
        for p in found:
            if merged and p[0] - merged[-1][0][0] <= hw:
                merged[-1].append(p)
            else:
                merged.append([p])
        cand_t: list[float] = []
        for grp in merged:
            i = max(grp, key=lambda x: x[2])[0]
            tc = float(seq.t[i])
            cand_t.append(tc)
            items.append(
                Item(
                    len(items),
                    "candidate",
                    g,
                    tc,
                    tc + OFFSETS[0],
                    tc + OFFSETS[-1],
                    [tc + o for o in OFFSETS],
                    sorted({x[1] for x in grp}),
                    max(x[2] for x in grp),
                )
            )
        n_rand = math.ceil(random_share * len(cand_t))
        live_idx = np.flatnonzero(seq.live & seq.present[:, g])
        tries = 0
        while n_rand > 0 and len(live_idx) and tries < 1000:
            tries += 1
            tc = float(seq.t[rng.choice(live_idx)])
            if any(abs(tc - c) < 0.7 for c in cand_t):
                continue
            cand_t.append(tc)
            items.append(
                Item(len(items), "random", g, tc, tc + OFFSETS[0], tc + OFFSETS[-1], [tc + o for o in OFFSETS])
            )
            n_rand -= 1
    items.sort(key=lambda it: (it.t_center, it.fighter))
    for i, it in enumerate(items):
        it.id = i
    return items, es


# Row kinds whose crop holds both fighters (fixed over the row) instead of following one.
WIDE = ("zoom", "punch")
CONTACT_ID = 1_000_000  # id offset of the contact row that follows a punch row


def _nearest_frame(f: Fighters, t: float) -> int:
    i = int(np.clip(np.searchsorted(f.t, t), 0, len(f.t) - 1))
    if i > 0 and abs(f.t[i - 1] - t) < abs(f.t[i] - t):
        i -= 1
    return i


def _crop_box(
    f: Fighters, idxs: list[int], fighter: int, img_w: int, img_h: int, k: float
) -> tuple[int, int, int, int]:
    """Square crop around the fighter under review over the row (both fighters when `fighter` is -1)."""
    sel = f.bbox[idxs] if fighter < 0 else f.bbox[idxs, fighter : fighter + 1]
    boxes = sel.reshape(-1, 4) * k
    boxes = boxes[np.isfinite(boxes[:, 0])]
    if len(boxes) == 0:
        boxes = f.bbox[idxs].reshape(-1, 4) * k
        boxes = boxes[np.isfinite(boxes[:, 0])]
    if len(boxes) == 0:
        return 0, 0, img_w, img_h
    x0 = boxes[:, 0].min()
    y0 = boxes[:, 1].min()
    x1 = (boxes[:, 0] + boxes[:, 2]).max()
    y1 = (boxes[:, 1] + boxes[:, 3]).max()
    side = max(x1 - x0, y1 - y0, 1.3 * float(np.median(boxes[:, 3]))) * 1.1
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    side = min(side, img_w, img_h)
    xa = int(np.clip(cx - side / 2, 0, img_w - side))
    ya = int(np.clip(cy - side / 2, 0, img_h - side))
    return xa, ya, int(side), int(side)


def _contact_box(
    f: Fighters, idxs: list[int], striker: int, hand: str, img_w: int, img_h: int, k: float
) -> tuple[int, int, int, int]:
    """Square crop around where a punch can land: the striking wrist and the
    opponent's head, shoulders and hips over the row (contact rows)."""
    o = 1 - striker
    w = L_WRIST if hand == "left" else R_WRIST
    pts = []
    for i in idxs:
        for g, joints in ((striker, (w,)), (o, (NOSE, L_SHOULDER, R_SHOULDER, L_HIP, R_HIP))):
            for j in joints:
                kp = f.kpt[i, g, j]
                if np.isfinite(kp[0]) and kp[2] >= 0.3:
                    pts.append(kp[:2] * k)
    if len(pts) < 3:
        # Few keypoints (far camera): the upper body of the opponent's box.
        ob = f.bbox[idxs, o] * k
        ob = ob[np.isfinite(ob[:, 0])]
        if len(ob) == 0:
            return _crop_box(f, idxs, -1, img_w, img_h, k)
        x, y, w, h = np.median(ob, axis=0)
        side = min(max(w, 0.6 * h) * 1.6, img_w, img_h)
        cx, cy = x + w / 2, y + 0.3 * h
        xa = int(np.clip(cx - side / 2, 0, img_w - side))
        ya = int(np.clip(cy - side / 2, 0, img_h - side))
        return xa, ya, int(side), int(side)
    a = np.array(pts)
    x0, y0 = a.min(axis=0)
    x1, y1 = a.max(axis=0)
    opp_h = f.bbox[idxs, o, 3] * k
    opp_h = opp_h[np.isfinite(opp_h)]
    least = 0.55 * float(np.median(opp_h)) if len(opp_h) else 0.0
    side = min(max(x1 - x0, y1 - y0, least) * 1.3, img_w, img_h)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2 - 0.1 * side  # the nose is not the top of the head
    xa = int(np.clip(cx - side / 2, 0, img_w - side))
    ya = int(np.clip(cy - side / 2, 0, img_h - side))
    return xa, ya, int(side), int(side)


def _follow_boxes(
    f: Fighters, idxs: list[int], fighter: int, img_w: int, img_h: int, k: float
) -> list[tuple[int, int, int, int]] | None:
    """Per slot square crops of one size that follow the fighter; slots without
    a box take the nearest slot's centre (no jumps in zoom)."""
    if fighter < 0:
        return None
    b = f.bbox[idxs, fighter] * k
    ok = np.isfinite(b[:, 0])
    if not ok.any():
        return None
    side = float(min(max(1.3 * np.median(b[ok, 3]), np.median(b[ok, 2]) * 1.6) * 1.1, img_w, img_h))
    cx = b[:, 0] + b[:, 2] / 2
    cy = b[:, 1] + b[:, 3] / 2
    good = np.flatnonzero(ok)
    out = []
    for j in range(len(idxs)):
        n = good[np.argmin(np.abs(good - j))]
        xa = int(np.clip(cx[n] - side / 2, 0, img_w - side))
        ya = int(np.clip(cy[n] - side / 2, 0, img_h - side))
        out.append((xa, ya, int(side), int(side)))
    return out


def _draw_person(
    img: np.ndarray, kp: np.ndarray, g: int, focus: bool, k: float, box: tuple[int, int, int, int], px: int
) -> None:
    xa, ya, side, _ = box
    s = px / side

    def pt(i: int) -> tuple[int, int] | None:
        if not np.isfinite(kp[i, 0]) or kp[i, 2] < 0.3:
            return None
        return (int((kp[i, 0] * k - xa) * s), int((kp[i, 1] * k - ya) * s))

    for a, b in SKELETON:
        pa, pb = pt(a), pt(b)
        if pa and pb:
            cv2.line(img, pa, pb, (235, 235, 235), 1, cv2.LINE_AA)
    width = 3 if focus else 1
    arms = (((L_SHOULDER, L_ELBOW, L_WRIST), LEFT_ARM), ((R_SHOULDER, R_ELBOW, R_WRIST), RIGHT_ARM))
    if not focus:
        arms = tuple((chain, (235, 235, 235)) for chain, _ in arms)
    for chain, col in arms:
        pts = [pt(i) for i in chain]
        for pa, pb in itertools.pairwise(pts):
            if pa and pb:
                cv2.line(img, pa, pb, col, width, cv2.LINE_AA)
        if pts[-1] and focus:
            cv2.circle(img, pts[-1], width + 1, col, -1, cv2.LINE_AA)
    head = pt(0) or pt(5) or pt(6)
    if head:
        cv2.putText(img, "AB"[g], (head[0] - 6, max(12, head[1] - 10)), cv2.FONT_HERSHEY_SIMPLEX, 0.5, (0, 0, 0), 3)
        cv2.putText(
            img, "AB"[g], (head[0] - 6, max(12, head[1] - 10)), cv2.FONT_HERSHEY_SIMPLEX, 0.5, GROUP_COLOUR[g], 1
        )


def render(
    video: Path, f: Fighters, items: list[Item], out_dir: Path, rows_per_sheet: int, px: int, wide: bool = False
) -> list[dict[str, object]]:
    """Write review sheets; returns the sheet index (sheet file and item ids).
    `wide` keeps both fighters in every crop (always so for zoom and punch rows)."""
    out_dir.mkdir(parents=True, exist_ok=True)
    cap = cv2.VideoCapture(str(video))
    vid_h = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    vid_w = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    k = vid_h / f.size[1]
    need: dict[int, list[tuple[int, int]]] = {}
    plan: list[list[int]] = []
    for it in items:
        idxs = [_nearest_frame(f, t) for t in it.frame_times]
        plan.append(idxs)
        for slot, i in enumerate(idxs):
            need.setdefault(int(f.frame_index[i]), []).append((it.id, slot))
    crops: dict[tuple[int, int], np.ndarray] = {}
    # Zoom rows keep both fighters in one fixed crop; the others follow the fighter under review.
    boxes = {
        it.id: _contact_box(f, plan[n], it.fighter, it.hands[0], vid_w, vid_h, k)
        if it.kind == "contact"
        else _crop_box(f, plan[n], -1 if wide or it.kind in WIDE else it.fighter, vid_w, vid_h, k)
        for n, it in enumerate(items)
    }
    follow = {
        it.id: None
        if wide or it.kind in WIDE or it.kind == "contact"
        else _follow_boxes(f, plan[n], it.fighter, vid_w, vid_h, k)
        for n, it in enumerate(items)
    }
    by_id = {it.id: (it, plan[n]) for n, it in enumerate(items)}
    if need:
        first, last = min(need), max(need)
        cap.set(cv2.CAP_PROP_POS_FRAMES, first)
        pos = first
        while pos <= last:
            ok, frame = cap.read()
            if not ok:
                break
            for item_id, slot in need.get(pos, []):
                it, idxs = by_id[item_id]
                fi = idxs[slot]
                fb = follow[item_id]
                box = fb[slot] if fb is not None else boxes[item_id]
                xa, ya, side, _ = box
                crop = cv2.resize(frame[ya : ya + side, xa : xa + side], (px, px), interpolation=cv2.INTER_AREA)
                for g in range(2):
                    if np.isfinite(f.kpt[fi, g, 0, 0]):
                        _draw_person(crop, f.kpt[fi, g], g, it.fighter in (g, -1), k, box, px)
                if (
                    it.kind not in ("full", "zoom", "overview", "contact")
                    and abs(it.frame_times[slot] - it.t_center) < 1e-6
                ):
                    cv2.rectangle(crop, (0, 0), (px - 1, px - 1), (0, 230, 255), 3)
                crops[(item_id, slot)] = crop
            pos += 1
    cap.release()
    sheets: list[dict[str, object]] = []
    for s0 in range(0, len(items), rows_per_sheet):
        chunk = items[s0 : s0 + rows_per_sheet]
        rows = []
        for it in chunk:
            n = len(it.frame_times)
            top = 40
            row = np.zeros((px + top, n * px, 3), np.uint8)
            who = "A+B" if it.fighter < 0 else "AB"[it.fighter]
            head = f"#{it.id} {who} {it.t_from:.1f}s" if it.kind == "full" else f"#{it.id} {who} {it.t_center:.2f}s"
            if it.kind == "zoom":
                head = f"{who} from {it.t_from:.1f}s, enlarged"
            elif it.kind == "punch":
                head = f"#{it.id} {who} {' '.join(it.hands)} {it.t_center:.2f}s"
            elif it.kind == "contact":
                head = f"#{it.id - CONTACT_ID} {who} {' '.join(it.hands)} contact, enlarged"
            elif it.kind == "overview":
                head = f"{it.t_from:.1f}s to {it.t_to:.1f}s"
            cv2.putText(row, head, (4, 17), cv2.FONT_HERSHEY_SIMPLEX, 0.55, (0, 230, 255), 1)
            for slot in range(n):
                c = crops.get((it.id, slot))
                if c is not None:
                    row[top:, slot * px : (slot + 1) * px] = c
                label = f"{it.frame_times[slot] - (it.t_from if it.kind == 'full' else it.t_center):+.1f}"
                if it.kind == "full":
                    label = f"{slot}"
                elif it.kind == "dispute":
                    label = f"{slot}  {it.frame_times[slot] - it.t_center:+.2f}"
                elif it.kind in ("punch", "contact"):
                    label = f"{it.frame_times[slot] - it.t_center:+.1f}s"
                elif it.kind == "overview":
                    label = f"{it.frame_times[slot]:.1f}s"
                elif it.kind == "zoom":  # position on the full row it enlarges
                    label = f"slot {(it.frame_times[slot] - it.t_from) * 10:.1f}"
                cv2.putText(row, label, (slot * px + 4, 35), cv2.FONT_HERSHEY_SIMPLEX, 0.45, (200, 200, 200), 1)
            rows.append(row)
        sheet = np.vstack(rows)
        name = f"sheet_{s0 // rows_per_sheet:03d}.jpg"
        cv2.imwrite(str(out_dir / name), sheet, [cv2.IMWRITE_JPEG_QUALITY, 88])
        sheets.append({"sheet": name, "items": [it.id for it in chunk]})
    return sheets


def save_items(path: Path, items: list[Item], meta: Mapping[str, object]) -> None:
    path.write_text(json.dumps({"meta": meta, "items": [asdict(it) for it in items]}, indent=1))
