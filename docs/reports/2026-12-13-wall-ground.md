# 2026-12-13 — the wall sits on the ground

## What the reference does

`walls.frag` (`docs/research/assets/c3e6031.pretty.js:22228`): the top is the painted mask, the
face hangs `WALL_HEIGHT` 7 px below it in slices, and the ground shadow is sampled at
`(-1.5, WALL_HEIGHT + WALL_SHADOW)` with `WALL_SHADOW` 4 px, softened by a smoothstep over the
softened mask. The mask itself (`tools/geom/masks.ts:28`) is a rounded box, round 0.1 units, so a
run end is that box end face-down: nearly square, inked round the body outline and along the
top/face edge. No battle screenshot in `docs/research/screens/` (05, 06) shows a wall in play, and
`04-terrain.png` shows only the toolbar chip, so the shader and mask are the reference for the ends.

Our port deepened the face to 10 px (decided earlier, kept). At that depth the shader's hard slab
shadow, shifted 1.5 px left and 4 px past the foot, read as a second pale bar lying beside the
wall, and nothing inked the foot, so the base ended mid-air above it.

## What changed (`src/battle/terrain_wall.rs`, `terrain_wall_edges.rs`)

- **Shadow under the base, not beside it.** The x shift is dropped (centred on the base) and the
  visible strip below the foot is condensed from 4 px to `WALL_SHADOW_PX` 3 px. The shadow still
  falls on the ground in front of the wall, but flush with its ends instead of poking out at the
  left end.
- **Foot line.** `edges()` now inks a third line, at `ridge_bottom + WALL_FACE_PX`, the face's
  bottom edge, in the same front tone as the top/face edge. The wall meets its shadow on a dark
  contact line instead of ending above it.
- **Tapered ends.** `corner_cuts` cuts the top's upper corner pair and the face's foot pair with
  triangles of leg `END_TAPER_FRAC` 0.18 of the ridge height, larger than the mask's own 0.1-unit
  round, so a run ends as a squared pier with tapered outer corners. Interior stamps are cut the
  same way and show the previous stamp's identical fill beneath, so the taper reads only at a
  run's true ends.
- Face, courses and flag joints are untouched, as briefed.

## Tests (`src/battle/terrain_wall_ground_tests.rs`)

- `wall_ink_reaches_the_ground_line`: a rendered wall's face fill bottom matches the mask bottom
  plus `WALL_FACE_PX` within 1.5 px, and a front-tone stroke passes within 1 px of that foot.
- `wall_shadow_sits_under_the_base`: the shadow fill's bottom sits between -0.5 px and
  `WALL_SHADOW_PX + 0.5` px from the foot, and its x extent stays inside the face's x extent
  within 0.5 px. Allowed offset stated in the test: 0 px sideways, at most `WALL_SHADOW_PX` of
  depth below the foot.

One existing assertion updated: an intact wall's top is now its mask plus the two end cuts
(3 contours, was 1), in `terrain_wall_tests.rs`.

## Capture

Rebuilt first (`cargo build`), binary mtime confirmed newer than the three changed wall sources,
then `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
docs/research/captures/2026-12-13/field-terrain-wall-ground.png --settle
--snap-state=terrain-field` (2560×1440). Crop at the look pass's coordinates
(`docs/reports/2026-12-13-field-pass.md` §4, `terrain-wall.png` at x 350, y 180, 1100×200):
`docs/research/captures/2026-12-13/crops/field-pass/terrain-wall-ground.png`.

Reading at 100%: the run ends in tapered corners at both ends of the visible left end instead of
square-cut ends; the dark foot line runs the length of the face; the shadow is now a thin strip
directly under the foot, flush with the ends, no longer a pale rectangle offset below-left. The
seam ticks at stamp boundaries on the foot line are unchanged course joints (the courses were
out of scope) and still show as small marks on the contact line.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-wall-gate.log 2>&1`:
`GATE_EXIT:0` (an earlier run stopped at the format check on one long line in
`terrain_wall_tests.rs`; rustfmt fixed it and the gate was re-run).

- `test result: ok. 1318 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 86.87s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 63.20s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

Both new tests pass in the gate log (`wall_ink_reaches_the_ground_line`,
`wall_shadow_sits_under_the_base`).
