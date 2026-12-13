# 2026-12-13 — a unit facing left is drawn upside down

## Why

`docs/research/captures/2026-12-13/crops/running-right-units.png` shows the whole right-hand side
of a running battle: helmets are **below** the faces, the brims hang under the chin, and the
figures read as bodies rotated a half turn rather than turned around. The left-hand team is
upright.

So every unit whose heading points left is rotated 180° instead of mirrored. That is not a
styling quibble — a player sees an army lying on its back for the whole battle, on half the field.

## What to do

Find where a unit's pose is oriented from its heading and make a left-facing unit a **mirror** of
the right-facing one, not a half-turn rotation. Mirrored means: flip horizontally, keep the
helmet on top, keep the shadow under the feet, keep the silhouette's vertical order.

Watch for the same mistake in the terrain or effect layers if they share the orientation helper.

## Proof

- A test that renders one brush twice, facing right and facing left, and asserts the second is the
  first mirrored: the ink's vertical extent and top-of-mass stay at the top, and the horizontal
  profile reverses (compare column ink coverage from left and right, not a whole-image hash).
- A capture of the same scene as the report's crop:
  `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/units-facing-left-fixed.png --settle
  --snap-state=running-battle`, plus a crop of the right-hand units at the same logical coordinates
  the report used. Say in the report whether the two sides now read as one army facing each other.

## Rules

- Files you own: `src/battle/field.rs`, `src/visuals/**`, `src/battle/terrain_layer*.rs` **only if**
  the same helper is the cause — and if it is, say so before touching terrain, because another lane
  may be in it. Do not touch `src/ui/**`, `src/editor/**`, `src/audio/**`, `src/demo.rs`.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-facing-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-unit-facing.md`: where the orientation is applied, what it did wrong, the
mirror test, the capture and crop paths.
