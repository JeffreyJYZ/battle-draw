# 2026-12-14 — look at the editor's terrain tab, which has not been photographed since the chip work

## Why

The terrain **palette** was redrawn twice (the seven object chips, then the peel), and the terrain **field** was
reworked four times (water union, ice, wall footing, barrels and mines). The four palette-tab captures from
yesterday predate all of it, and no capture has ever shown the terrain tab *with a terrain brush selected and
the brush-size stepper live* — the state a player is in when they draw a wall.

## What to look at

Capture and read at exactly 1280×720:

- `--snap-state=palette-terrain` — the tab, seven chips, selected state, stepper
- `--snap-state=terrain-editor` — the editor with a terrain palette and a drawn field, if that scene exists
- `--snap-state=terrain-field` — the field with walls, water, ice, barrels, mines and trees
- `--snap-state=cursor-wall` — a wall brush selected at maximum size, so the ring, the stepper and the chip agree

Judge:

1. **Do the seven chips read as one set at 1×?** Wall slab, droplet, cube, disc with a red centre, peel,
   barrel with a hazard plate, tree — same weight, same optical size, no chip louder than its neighbours.
2. **Does the selected chip read** on this tab specifically, now that the terrain art changed?
3. **Does the stepper agree with the wall ring** — it should read the wall's own painted diameter (0.75 of the
   max), and the ring in `cursor-wall` should match that number.
4. **Does the field's drawn terrain hold up** — water as one surface, ice visible, wall on the ground with
   tapered ends, barrels separate, mines as discs — at the size a battle is watched.
5. **Anything that regressed** since the last terrain change: a chip that lost its silhouette, a field edge
   that now leaves a seam.

## Rules

- **Read-only.** Captures and one report. No source edits, no builds, no commits.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  one at a time. **Never `target/release/battle-draw`** — it hangs instead of writing the file. Confirm the
  debug binary is newer than the app sources; if it is not, rebuild it yourself before capturing.
- Downscale to exactly 1280×720 before cropping, and judge at 1×.
- Captures in `docs/research/captures/2026-12-14/`, crops under `crops/terrain-tab-pass/`.
- For every finding say whether it is **provable from a still** or needs a cursor, a press or a z-order — three
  findings from the HUD pass dissolved for exactly that reason.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-14-terrain-tab-pass.md`: one section per scene, what reads right, what reads wrong with
crop coordinates, and a ranked defect list ordered by what a player notices first.
