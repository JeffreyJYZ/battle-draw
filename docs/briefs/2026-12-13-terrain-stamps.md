# 2026-12-13 — walls, barrels and mines are bands, not objects

## Why

`docs/research/captures/2026-12-13/crops/terrain-wall-water-ice.png` and
`crops/terrain-lower.png` show three terrain brushes that do not read as what they are:

- **wall** — a flat grey bar with brick ticks along its bottom edge only, so it reads as a ruler
  lying on the ground rather than a wall standing up;
- **barrel** — a continuous tan band with a scalloped top: the per-cell barrels merge into one
  long crate, with no rounded ends and no hoops, so a row of barrels reads as a plank;
- **mine** — an olive scallop strip, with no individual object and no spikes.

A player draws these deliberately, and each one currently reads as a stripe of colour. The water
lane is fixing the same class of defect for water and ice in the same files; do not start until it
has landed, and then follow whatever union approach it established so the two are consistent.

## What to do

Make each brush draw a recognisable object, tiled properly:

- **wall**: a face with courses of bricks across its whole height (a running bond, not a single
  tick row), a top edge that reads as a top, and no seam between adjacent cells.
- **barrel**: a barrel silhouette — rounded ends, at least two hoops — repeated per cell, with
  neighbours meeting cleanly instead of dissolving into a band.
- **mine**: a distinct disc with its spikes, per cell, still unmistakable when several sit side by
  side.

Use the reference for the shapes where it has them (`docs/research/screens/04-terrain.png` chips,
and the bundle's terrain shape functions), and choose by what reads clearly where it does not. Say
which you followed and which you decided.

## Proof

- Per brush, a test that paints a three-cell run and asserts the run is **not** a flat band: the
  ink varies across the cell in the way the object requires (a wall's course line offsets differ
  between rows; a barrel's silhouette has a waist narrower than its ends; a mine has a gap between
  body and spike tips). Drive the real painter and measure the painted shape.
- A test that adjacent cells in a run leave no white seam between them.
- One capture of the terrain field after the change, plus a crop of the same logical region the
  look pass used, and your own reading of it.

## Rules

- Files you own: the terrain drawing modules and their tests. Do not touch `src/visuals/**`,
  `src/battle/field.rs`, `src/demo.rs` or `src/ui/**` — other lanes own those.
- Do not change what the sim reads from terrain cells: painted layer only.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-stamps-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-terrain-stamps.md`: per brush, what the reference does, what you drew, the
tests, the capture and crop paths, and anything you could not judge from a still.
