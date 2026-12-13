# 2026-12-13 — water and ice do not read as terrain

## Why

`docs/research/captures/2026-12-13/crops/terrain-wall-water-ice.png` shows a drawn water row and an
ice row on the field:

- **water** is a run of pale octagons, each outlined, with a visible seam between cells and a
  faint fill — it reads as a stencil of 17 separate shapes, not as a body of water;
- **ice** is almost invisible: white cells on a white field, only a hairline edge.

A drawn row of water should read as one continuous surface with an edge, and ice as a cold, solid
surface that is clearly *there* against the field. As drawn, both look like unrendered placeholders,
which is why the look pass ranked them second after the upside-down units.

## What to do

Make water and ice read as terrain a player deliberately drew:

- **one surface per connected run**, not a shape per cell: no inter-cell seams inside a run, one
  outline around the outside of the run (or none, if the reference draws none), and a fill that
  carries the colour at a glance.
- **ice must be visible on the field's white** — a tint and an edge that survive at 1280x720, with
  whatever highlight the reference uses.
- keep whatever the sim reads from the same cells (flammability, wetness, ice breaking) exactly as
  it is: this is the painted layer, not the physics.

Check the reference first: `docs/research/screens/04-terrain.png` for the chips, and the bundle's
terrain drawing (`c3e6031.pretty.js`, the water/wall/ice shape functions near the terrain brush
code) for how a run is shaded. Where the bundle draws per-cell, decide by whether it reads as water
on screen and say which you chose.

## Proof

- A test that paints a three-cell water run and asserts there is **no seam** between adjacent
  cells (the ink along the shared boundary is continuous, or the run is one shape), and that a
  single-cell run still has an edge.
- A test that ice ink differs from the field's background by a stated minimum across the cell, so
  "invisible ice" cannot come back.
- Capture: `--snap-state=terrain-field` into
  `docs/research/captures/2026-12-13/terrain-water-ice-fixed.png`, plus a crop at the same logical
  coordinates the look pass used, and your own reading of it.

## Rules

- Files you own: the terrain drawing modules (`src/battle/terrain_layer*.rs`, `src/battle/ground.rs`
  if the tint lives there) and tests for them. Do **not** touch `src/battle/field.rs` or
  `src/visuals/**` — another lane owns the unit orientation in those; if the fix needs one of them,
  say so in your report and stop there.
- Do not change what the sim reads from terrain cells. Painted layer only.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-water-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a test
  or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-terrain-water-ice.md`: what the bundle does, what you changed, the seam
and visibility tests, the captures, and anything you could not judge from a still.
