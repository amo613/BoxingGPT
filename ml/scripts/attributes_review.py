"""Technique, target, outcome and impact per labelled punch, reviewed sheet by sheet.

`make` renders per punch a row of 8 crops (0.1 s before to 0.6 s after the start,
both fighters) and below it the same moments enlarged around the striking glove and
the opponent's head and torso (review guide, section "Punch attributes") into
`review/<video>/r<round>_attributes/`. A reviewer writes `decisions.jsonl` there,
one object per row id: `{"id": 3, "technique": "straight", "target": "head",
"outcome": "blocked", "impact": "none", "not_a_punch": false}`. `apply` writes a
copy of the label file with these attributes into the set `--set` (the source
label file is never changed); rows called `not_a_punch` keep their punch and are
listed as `attribute_doubts`. A straight punch becomes `jab` or `cross` from the
analysis stance of its fighter (the lead hand jabs; no stance for 70 % of 1 s leaves the
technique open), `technique_family` keeps straight, hook, uppercut or overhand. Each
strike records who decided its attributes (`attr_from`).

`transfer` carries the attributes of an attribute set onto a newer strike list of the
same round (same fighter and hand within 0.3 s); strikes without such a partner (new,
or another hand) are left open for review. `make --only <ids> --name <folder>` renders
a part of the punches into `r<round>_<folder>`; `--why <file>` gives each of them a
reason (`new`, `dispute`, `control`): controls are only counted by `apply`, never
written.

    uv run python scripts/attributes_review.py make --labels data/labels/strikes/<set>/<video>/<round>.json
    uv run python scripts/attributes_review.py apply --labels <same file> [--set attr_v1]
    uv run python scripts/attributes_review.py transfer --labels <newer strike file> --from-set attr_v1 --set <set>
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any, cast

import numpy as np

from boxinggpt_ml.data.fighters import Fighters, load_fighters
from boxinggpt_ml.data.review import CONTACT_ID, Item, render
from boxinggpt_ml.env import ROOT, load_env

ROWS_PER_SHEET = 6  # three punches, each a punch row and its enlarged contact row
FAMILY = {"jab": "straight", "cross": "straight", "hook": "hook", "uppercut": "uppercut", "overhand": "overhand"}
STANCE_SHARE = 0.7  # least share of one stance within 1 s for jab or cross


def straight_kind(f: Fighters, t: float, g: int, hand: str) -> str | None:
    """Jab or cross of a straight punch from the analysis stance of fighter `g` within 1 s
    (orthodox leads with the left hand); None when no stance holds 70 % of the time."""
    m = (f.t >= t - 1.0) & (f.t <= t + 1.0)
    st = f.stance[m, g]
    st = st[(st == 0) | (st == 1)]
    if len(st) == 0:
        return None
    southpaw = float(np.mean(st == 1))
    if max(southpaw, 1.0 - southpaw) < STANCE_SHARE:
        return None
    lead = "right" if southpaw > 0.5 else "left"
    return "jab" if hand == lead else "cross"


def review_dir(lab: dict[str, object], name: str = "attributes") -> Path:
    return load_env().ml_data_root / "review" / str(lab["bout_video_id"]) / f"r{lab['round']}_{name}"


def make(path: Path, name: str = "attributes", only: list[int] | None = None, why: list[str] | None = None) -> None:
    env = load_env()
    lab = json.loads(path.read_text())
    vid = str(lab["bout_video_id"])
    f = load_fighters(env.ml_data_root / "runs" / vid, str(lab["analysis_groups_key"]))
    items: list[Item] = []
    for n, s in enumerate(lab["strikes"]):
        if only is not None and n not in only:
            continue
        t = float(s["t_s"])
        times = [round(t + 0.1 * j, 3) for j in range(-1, 7)]
        g = 0 if s["group"] == "A" else 1
        items.append(Item(n, "punch", g, t, t - 0.1, t + 0.6, times, [str(s["hand"])]))
        items.append(Item(CONTACT_ID + n, "contact", g, t, t - 0.1, t + 0.6, times, [str(s["hand"])]))
    out = review_dir(lab, name)
    if why is not None:
        out.mkdir(parents=True, exist_ok=True)
        (out / "why.json").write_text(json.dumps(dict(zip([str(i) for i in (only or [])], why, strict=True))))
    sheets = render(env.ml_data_root / "videos" / vid / "source.mp4", f, items, out, ROWS_PER_SHEET, 300)
    sheets = [
        {"sheet": sh["sheet"], "items": [i for i in cast(list[int], sh["items"]) if i < CONTACT_ID]} for sh in sheets
    ]
    (out / "sheets.json").write_text(json.dumps(sheets, indent=1))
    rows = [
        {"id": it.id, "fighter": "AB"[it.fighter], "arm": it.hands[0], "t_s": it.t_center}
        for it in items
        if it.kind == "punch"
    ]
    (out / "rows.json").write_text(json.dumps(rows, indent=1))
    print(json.dumps({"out": str(out), "punches": len(rows), "sheets": len(sheets)}))


def apply(path: Path, label_set: str, by: str, name: str = "attributes") -> None:
    lab = json.loads(path.read_text())
    d = review_dir(lab, name)
    dec = {
        int(x["id"]): x for x in (json.loads(y) for y in (d / "decisions.jsonl").read_text().splitlines() if y.strip())
    }
    why: dict[str, str] = json.loads((d / "why.json").read_text()) if (d / "why.json").exists() else {}
    fighters = load_fighters(
        load_env().ml_data_root / "runs" / str(lab["bout_video_id"]), str(lab["analysis_groups_key"])
    )
    doubts = list(lab.get("attribute_doubts", [])) if why else []
    controls = agree = 0
    for n, s in enumerate(lab["strikes"]):
        a = dec.get(n)
        if a is None:
            continue
        if why.get(str(n)) == "control":
            controls += 1
            agree += (
                FAMILY.get(a["technique"], a["technique"]) == FAMILY.get(str(s.get("technique")))
                and (None if a["target"] == "unclear" else a["target"]) == s.get("target")
                and a["outcome"] == s.get("outcome")
            )
            continue
        if a.get("not_a_punch"):
            doubts.append({"t_s": s["t_s"], "group": s["group"], "hand": s["hand"]})
            continue
        fam = FAMILY.get(a["technique"], a["technique"] if a["technique"] == "straight" else None)
        s["technique_family"] = fam
        s["technique"] = (
            straight_kind(fighters, float(s["t_s"]), 0 if s["group"] == "A" else 1, str(s["hand"]))
            if fam == "straight"
            else fam
        )
        s["target"] = None if a["target"] == "unclear" else a["target"]
        s["outcome"] = a["outcome"]
        s["impact_rating"] = None if a["impact"] == "none" else a["impact"]
        s["attr_from"] = by
    if not why:
        lab["attributes_by"] = by
    lab["attribute_doubts"] = doubts
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / f"{lab['round']}.json"
    if out.resolve() == path.resolve():
        raise SystemExit(f"refusing to overwrite the source labels {path}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(
        json.dumps(
            {"out": str(out), "decided": len(dec), "punches": len(lab["strikes"]), "doubts": len(doubts)}
            | ({"controls": controls, "controls_agree": agree} if why else {})
        )
    )


ATTRS = ("technique", "technique_family", "target", "outcome", "impact_rating")


def transfer(path: Path, from_set: str, label_set: str) -> None:
    """Attributes of `from_set` (same video and round) onto the strikes of `path`."""
    lab = json.loads(path.read_text())
    src = json.loads((ROOT / "data/labels/strikes" / from_set / str(lab["bout_video_id"]) / path.name).read_text())
    by_default = str(src.get("attributes_by", "claude review"))
    old: list[dict[str, Any]] = src["strikes"]
    used: set[int] = set()
    kept = 0
    for s in lab["strikes"]:
        near = sorted(
            (abs(float(o["t_s"]) - float(s["t_s"])), k)
            for k, o in enumerate(old)
            if k not in used
            and o["group"] == s["group"]
            and o["hand"] == s["hand"]
            and abs(float(o["t_s"]) - float(s["t_s"])) <= 0.3
        )
        if near and "outcome" in old[near[0][1]]:
            k = near[0][1]
            o = old[k]
            used.add(k)
            for f in ATTRS:
                s[f] = o.get(f)
            s["attr_from"] = o.get("attr_from", by_default)
            kept += 1
        else:
            for f in ATTRS:
                s[f] = None
            s["attr_from"] = None
    lab["attributes_by"] = f"transfer from {from_set}"
    lab["attribute_doubts"] = src.get("attribute_doubts", [])
    out = ROOT / "data/labels/strikes" / label_set / str(lab["bout_video_id"]) / path.name
    if out.resolve() == path.resolve():
        raise SystemExit(f"refusing to overwrite the source labels {path}")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(lab, indent=1) + "\n")
    print(
        json.dumps({"out": str(out), "strikes": len(lab["strikes"]), "kept": kept, "open": len(lab["strikes"]) - kept})
    )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["make", "apply", "transfer"])
    ap.add_argument("--labels", type=Path, required=True)
    ap.add_argument("--set", default="attr_v1")
    ap.add_argument("--by", default="claude review", help="who decided the attributes (model)")
    ap.add_argument("--name", default="attributes", help="review folder suffix r<round>_<name>")
    ap.add_argument("--only", help="comma separated strike indices (make)")
    ap.add_argument("--why", help="file with one reason per --only index: new, dispute, control (make)")
    ap.add_argument("--from-set", help="attribute set to carry over (transfer)")
    args = ap.parse_args()
    if args.cmd == "make":
        only = [int(x) for x in args.only.split(",")] if args.only else None
        why = json.loads(Path(args.why).read_text()) if args.why else None
        make(args.labels, args.name, only, why)
    elif args.cmd == "apply":
        apply(args.labels, args.set, args.by, args.name)
    else:
        transfer(args.labels, str(args.from_set), args.set)


if __name__ == "__main__":
    main()
