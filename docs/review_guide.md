# Review guide: strikes thrown (`candidate_review_v1`)

Each sheet shows rows of crops around both fighters. The fighter labels `A`
(orange letters) and `B` (cyan letters) sit above each head. Arms are drawn
on top of the video: **green = the fighter's left arm**, **magenta = the
fighter's right arm** (left and right as the pose model sees them; always
answer with the colour you see). Thin white lines are the rest of the body.

## Candidate and random rows (8 crops)

The header names the item (`#12 A 63.40s`): the fighter under review and the
time. Crops run from 0.3 s before to 0.4 s after (labels -0.3 … +0.4); the
crop with the yellow border is the moment the arm extended fastest
(candidates) or a random moment (random rows).

Question per row: **does the named fighter throw a punch that starts in this
row** (the arm extends from the guard towards the opponent and comes back)?
- Count every thrown punch: landed, blocked or missed, jabs, crosses, hooks,
  uppercuts, body shots. Feints that stop halfway and pushes are not punches
  (full rows with guide 2 mark feints separately, see below).
- Answer the arm colour(s): `left` (green), `right` (magenta), both if two
  punches start in the row. Empty list when there is no punch.
- Only the named fighter counts in candidate and random rows.

Output one JSON object per row: `{"id": 12, "hands": ["left"]}`.

## Full rows (10 crops, one second of one fighter)

Every second of the round has two rows, one per fighter (header `#5 A 63.0s`).
Crops are 0.1 s apart (slots 0 to 9). Mark **every** punch of the named
fighter that starts in this second: `{"id": 5, "strikes": [{"hand": "right",
"slot": 3}]}` where `slot` is the first crop in which the arm clearly starts to
extend. `{"id": 5, "strikes": []}` when nothing starts. A punch that started in
the previous second belongs to the previous row.

**Feints** (guide 2: every sheet folder whose `items.json` meta has
`"guide": 2`): mark a clear feint of the named fighter with the same fields
plus `"kind": "feint"`, for example `{"hand": "left", "slot": 6, "kind":
"feint"}`. A feint is a short, sharp fake: the hand (often with the shoulder or
a dip of the body) starts towards the opponent like a punch and stops early,
well before full extension, to draw a reaction. Not a feint: pawing or
measuring with the lead hand (slow, repeated touching or reaching), guard
adjustments, a punch that is blocked or falls short (that is a thrown punch),
body or head movement without a hand action. When unsure whether it was a
punch or a feint, decide by the extension: arm clearly extended towards the
target means punch; stopped at half way or less means feint.

## Rules
- When a row is too unclear to judge (fighters hidden, motion blur, cut),
  answer as best you can and add `"unclear": true`.
- Do not guess from earlier rows; judge each row on its own crops.

## Dispute rows (adjudication, 12 crops, 0.05 s apart)

Folders `r<N>_adjudicate` hold rows where two labellings, or a labelling and
the model, disagree. Each row shows the named fighter (`#7 B 242.60s`) from
0.25 s before to 0.30 s after the moment in question; the yellow crop (slot 5)
is that moment, the slot number and offset stand above each crop. The
question is always: **does the named fighter start a thrown punch within
±0.25 s of the yellow crop?** Judge carefully and independently: earlier
labels may be wrong in either direction. Render larger native frames yourself
whenever the crops are not enough (they usually are not for close exchanges).

- Punch: `{"id": 7, "punch": true, "hand": "left", "slot": 4}` (slot = first
  crop where the arm clearly starts to extend; hand = arm colour drawn).
- No punch: `{"id": 7, "punch": false}`; a clear feint instead:
  `{"id": 7, "punch": false, "feint": true, "hand": "left"}`.
- Two different punches in the row: answer the one closest to the yellow crop.

The same rules as above decide what is a punch (thrown, landed, blocked or
missed) and what is not (pawing, measuring, pushes, holding).
