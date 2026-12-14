# 2026-12-14 — nobody has looked at the app at any size but 1280×720

## Why

Every capture this week was taken at 1280×720, and every layout claim rests on it. But the app runs in a resizable
window, the layout code has its own inset rules, and several things were *pinned to the bottom edge* (the counts
panel, the palette, the START pill, the stepper). A bottom-pinned row of controls at 1280×720 has 14 pt of margin;
at 900×560 it may not.

Tests sweep widths, but a test asserts the rects it was written to assert. Nobody has **looked** at a smaller or
larger window.

## What to look at

At **1024×640** and at **1440×900**, capture and read:

- the editor (`paused-editor`): strip, hint, palette, unit pill, stepper, Team battle toggle, START once drawn
- the battle (`running-battle`): strip with back control, counts panel, units, midline
- the result screen (`result`): the card, its tiles, the two buttons under it
- the team HUD (`team-paused`): two-column counts, labels, paused pill, step control

Judge at native size (no downscaling — the point is the size itself):

1. **Does anything clip or overlap** at the smaller size — the palette against the strip, the counts panel against
   the viewport edge, the result card's tiles against its border, the stepper against the toggle?
2. **Does the layout still read** — is the palette still usable, are the counts legible, does the result card still
   fit its margins?
3. **At the larger size**, does anything stretch badly or leave a gap that reads as a broken layout (the palette
   pinned at a corner of a huge field, the card floating with too much margin)?
4. **Do the buttons under the result card** stay inside the window at both sizes?

If a scene cannot be resized by `--snap`, say so and test what can be: the window size is a launch argument in
`demo.rs`, and a scene that hardcodes 1280×720 is itself worth reporting.

## Rules

- **Read-only.** Captures and one report. No source edits beyond nothing; no builds except rebuilding the debug
  binary if it is older than the app sources.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  one at a time. **Never `target/release/battle-draw`** — it hangs.
- Captures in `docs/research/captures/2026-12-14/`, crops under `crops/sizes/`.
- For every finding say whether it is provable from a still or needs interaction.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-14-window-sizes.md`: what each size shows, what clips, what reads badly, and a ranked list —
with the caveat named explicitly if the capture path cannot actually change the window size.
