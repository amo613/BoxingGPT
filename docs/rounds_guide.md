# Rounds guide (round boundaries of a whole video)

Goal: start and end of **every round** of the bout in one video, to about ±1 s.
They are the truth for the `rounds` stage, the weak labels of the
`gong-detector` (a bell rings near every boundary) and the windows for strike
labelling.

## Definitions
- **start**: the first moment the boxers start boxing after the bell or the
  referee's signal (they leave the corners or touch gloves and engage).
- **end**: the moment the action stops for the bell at the end of the round
  (referee steps in, boxers turn to their corners), or the stoppage (KO, TKO,
  referee stops the fight), or the end of the video.
- Broadcast cuts, replays and close ups inside a round do not end it. A
  pause for a knockdown count, a cut check or a lost mouthpiece stays inside
  the round.

## Method
1. Read the video's `notes` in the manifest (`ml/data/videos/*.json`).
2. Coarse pass: contact sheets every 10 s, for example
   `uv run python scripts/contact_sheet.py --video-id <id> --from 0 --to 600 --step 10 --cols 6 --width 320 --out <scratch>/c.jpg`,
   viewed with your Read tool. Find where each round and each break lies.
3. TV broadcasts usually show a graphic with the round number and the clock.
   Check once whether the clock counts down (time left) or up (time elapsed).
   With two clock readings in a round you can compute its start and end
   (start = time of the reading minus elapsed time; scheduled length from the
   manifest). Confirm each boundary with one sheet at 1 s steps (±5 s).
4. Without a clock (amateur videos): refine every boundary with a sheet at 1 s
   steps around it.
5. Crop when the clock is too small: render the frame yourself with OpenCV
   (seek with `cv2.CAP_PROP_POS_MSEC`), crop the graphic, save to your scratch
   folder and view it.

## Output
Write `~/BoxingGPT-data/review/<video id>/rounds/rounds.json`:

```json
{"bout_video_id": "<id>", "round_length_s": 180,
 "rounds": [{"round": 1, "start_s": 63.2, "end_s": 243.1, "start_how": "clock", "end_how": "visual", "ended_by": "bell"}],
 "notes": "anything odd: cut breaks, missing rounds, a round shown twice, delayed broadcast clock"}
```

`start_how` / `end_how`: `clock` (computed from the graphic and confirmed),
`visual` (seen at 1 s steps). `ended_by`: `bell`, `stoppage`, `video_end`.
Rounds that the video does not show (cut out) are left out; say so in `notes`.
