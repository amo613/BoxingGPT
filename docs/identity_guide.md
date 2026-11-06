# Identity checks guide (group checks)

Each sheet `sheet_NNN.jpg` has 4 tiles. Each tile is one video frame, cropped
around the people the analysis found. Every person with a pose has a yellow
box and a number (1, 2, 3, … from left to right). The header shows the item id
(`#k`) and the video time. `items.json` lists the items of every sheet.

## Per video
1. Read the video's `notes` and `fighters` in the manifest
   (`ml/data/videos/*.json`, find the `bout_video_id`): names and colours.
2. Look at the first two sheets and define the two boxers of this bout as
   `P1` and `P2` by stable features (shorts colour and pattern, vest and
   headgear for amateurs, gloves, skin, hair, tattoos, build). `P1` is the
   boxer more to the left in the first tile where both are visible. Write
   `identity.json`: `{"P1": "description", "P2": "description"}`. Keep `P1`
   and `P2` fixed for all tiles of the video, also when they change sides.
3. For every tile write one JSON line to `checks.jsonl`:

```json
{"id": 3, "boxes": {"1": "P1", "2": "R", "3": "P2"}, "stance": {"P1": "orthodox", "P2": "unclear"}, "missing": [], "view": "live"}
```

- `boxes`: every number in the tile gets exactly one of
  - `P1`, `P2`: the boxers of this bout,
  - `R`: the referee,
  - `O`: any other person (coach, cutman, official, announcer, ring card
    person, photographer, camera operator, spectator, a boxer of another bout),
  - `X`: the box does not frame one person: two people merged into one box
    with no clear main person, or only a small part of a person.
  A box around a clinch that clearly centres on one boxer gets that boxer.
- `stance` for each boxer you can see: `orthodox` (left foot forward, that is
  closer to the opponent; the left hand leads), `southpaw` (right foot
  forward), `unclear` (feet hidden, turned sideways to the camera, mid step,
  sitting, or you cannot tell). Judge from the feet first, then from the lead
  hand. Use `unclear` generously: a wrong stance is worse than `unclear`.
- `missing`: `P1` and/or `P2` when that boxer is visible in the tile (at least
  half of the body) but has no box of their own.
- `view`: `live` (normal live ring view), `replay` (replay or slow motion),
  `break` (between rounds: boxers in their corners, people in the ring),
  `other` (crowd, close up without the fight, graphic).
4. Every item id exactly once, in id order. At the end compare the line count
   with `items.json`.

When a tile is too small to judge, render a larger view yourself: the item's
`frame` indexes `frames.json` of the run; simpler, seek the video with OpenCV
to the item's time `t`, crop around the boxes from `items.json` and save the
image to your scratch folder, then view it with your Read tool.
