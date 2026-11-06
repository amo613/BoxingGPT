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
