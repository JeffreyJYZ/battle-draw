# 2026-12-13 — the walls float

## Why

`docs/research/captures/2026-12-13/crops/field-pass/bestiary-wall-left.png`: a drawn wall is a grey bar
with **square ends, an offset drop shadow and no contact with the ground** — it reads as a UI element lying
on the field rather than as masonry standing on it.

The wall's bricks, courses and flag joints were reworked twice today and read correctly up close; what is
missing is how it meets the ground and how it ends.

## What to do

1. **Ground contact**: the wall should sit on the field, not float above a shadow that is offset from it.
   Check what the shadow offset is meant to represent (`battle/ground.rs`, the contact shadow the field
   paints under units) and make a wall's shadow sit under its base rather than beside it.
2. **Ends**: a run's ends should read as the end of a wall — a squared pier, a slight taper, or whatever the
   reference's chip and battle screenshots show. Read `docs/research/screens/04-terrain.png` and the bundle's
   wall shape before choosing.
3. Do not change the wall's face, courses or flag joints; the last two passes settled those.

## Proof

- A test that a wall run's painted ink reaches the field's ground line (or the cell's bottom edge) within a
  stated margin, so it cannot float.
- A test that the shadow's ink lies under the wall's base rather than offset beside it — state the offset you
  allow and why.
- A capture of `--snap-state=terrain-field` after a rebuild with the binary mtime confirmed newer, plus a crop
  at the same logical coordinates the look pass used, and your own reading at 100%.

## Rules

- Files you own: `src/battle/terrain_wall*.rs`, `src/battle/ground.rs` if the contact shadow lives there, and
  their tests. Do not touch `tools/geom/**`, `src/ui/**`, `src/demo.rs`, the water or stamp modules.
- Painted layer only: the sim's view of a wall cell does not change.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-wall-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a test run
  through `tail`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-wall-ground.md`: what the reference does at the ends and under the base, what
changed, the two tests, and the crop.
