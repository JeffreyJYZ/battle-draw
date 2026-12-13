# 2026-12-13 — water and barrels read wrong at field scale

## Why

The water and ice fixes were verified on a two- and three-cell run in a crop. At field scale the look pass
sees something else: **water reads as a ladder with bars protruding past its outline**, and a row of
**barrels merges into one log tube** with no gaps between objects. Mines read as a row of red-centred
eyes.

Crops: `docs/research/captures/2026-12-13/crops/field-pass/terrain-water-ice-left.png`,
`terrain-barrels-trees.png`, `terrain-mines-bananas.png`.

Both are the same class of defect — a shape that reads correctly in a small run and wrong in a long one —
and both were introduced by the fixes that made them continuous.

## What to do

1. **Water**: a long run must read as one surface. Find what the "ladder" is — most likely the rim or the
   wave bars being drawn per bridged segment rather than per run, or drawn at every bridge joint — and
   draw the rim and the waves once per run. Nothing may protrude past the run's own outline.
2. **Barrels**: neighbouring barrels must read as separate objects. They currently meet and merge; the
   reference's row shows each barrel with its own rounded ends and a visible gap or seam. Restore the
   separation without returning to the old flat plank.
3. **Mines**: keep the disc and the red centre, but a long row should not read as one repeated eye — check
   the spacing against the reference and say what you changed.
4. Do not regress the short-run cases the existing tests cover; they are right and stay.

## Proof

- A test over a **long** run (at least eight cells, the length the field actually draws) that asserts the
  rim's ink does not extend past the run's painted outline by more than a stated margin, and that the wave
  bars are spaced along the run rather than only at joints.
- A test that two adjacent barrels' silhouettes do not merge: there is a background-coloured column
  between them at the reference's spacing.
- A capture of `--snap-state=terrain-field` after a rebuild with the binary mtime confirmed newer, plus
  crops of the same regions the look pass used, and your own reading at 100%.

## Rules

- Files you own: `src/battle/terrain_water*.rs`, `src/battle/terrain_stamps*.rs`, `terrain_ice*.rs` only
  if the same joint logic is shared, and their tests. Do not touch `tools/geom/**`, `src/ui/**`,
  `src/demo.rs`, `src/visuals/dragon*` or the cavalry files.
- Painted layer only: do not change what the sim reads from cells.
- 200-line cap with tests counted.
- **Do not run a gate** — two other lanes are in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-water-barrels-field-scale.md`: what the ladder was, what changed for each of the
three, the long-run tests, and the crops.
