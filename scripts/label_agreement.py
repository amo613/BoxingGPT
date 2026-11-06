"""Agreement of two independent labellings of the same round (set `agree`
against set `v2`): event F1 with the same rule as the model (same fighter and
hand within 0.2 s), without the hand, and the count difference per fighter.

uv run python scripts/label_agreement.py
"""

from __future__ import annotations

import json

from boxinggpt_ml.env import ROOT
from boxinggpt_ml.eval.strikes import Event, f1, match


def events(lab: dict[str, object], key: str, hand: bool) -> list[tuple[float, int, int]]:
    items = lab.get(key, [])
    assert isinstance(items, list)
    return [
        (float(s["t_s"]), 0 if s["group"] == "A" else 1, (0 if s["hand"] == "left" else 1) if hand else 0)
        for s in items
    ]


def main() -> None:
    for f in sorted((ROOT / "data/labels/strikes/agree").glob("*/*.json")):
        other = ROOT / "data/labels/strikes/v2" / f.parent.name / f.name
        if not other.exists():
            continue
        a, b = json.loads(f.read_text()), json.loads(other.read_text())
        out: dict[str, object] = {"round": f"{f.parent.name[:8]} r{a['round']}"}
        for key in ("strikes", "feints"):
            for hand in (True, False):
                ea, eb = events(a, key, hand), events(b, key, hand)
                tp, fp, fn, _ = match([Event(t, g, h, 1.0) for t, g, h in ea], eb)
                out[f"{key}_f1{'' if hand else '_no_hand'}"] = round(f1(tp, fp, fn), 3)
            out[f"{key}_counts"] = [
                (
                    sum(1 for _, g, _ in events(a, key, False) if g == k),
                    sum(1 for _, g, _ in events(b, key, False) if g == k),
                )
                for k in (0, 1)
            ]
        print(json.dumps(out))


if __name__ == "__main__":
    main()
