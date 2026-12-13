# 2026-12-13: the brush-size stepper now tells the truth

## What the number means

The stored `brush_size` is a **radius**, and stays one. The sim stamps with it as a radius:
`sim/spawn.rs` sets `d = stroke.width` and computes area `PI*d*d + 2*d*len` with a disc
jitter of radius `d`, and `editor/pointer.rs` `stroke_width` documents the stored size as
the brush radius the sim's area and stamp radius use. Nothing in the sim changed.

The readout now shows the **painted diameter**: twice the effective radius the next stroke
paints across, which is also the canvas ring's diameter. The label is
`round(painted_diameter)`, and the group label reads "Brush diameter N".

| stored radius | tool | painted diameter (label) | ring |
|---|---|---|---|
| 14 (default) | soldier | 28 | 28 |
| 160 (max) | soldier | 320 | 320 |
| 160 (max) | wall | 240 | 240 |
| 14 (default) | wall | 21 | 21 |

## The ring's formula

Unchanged. `editor/pointer.rs` `ring_diameter` already returned twice the effective
radius (`2 * brush_size`, wall at `2 * 0.75 * brush_size`, eraser at full size), so the
ring was always the true painted diameter. The readout was the wrong side, not the ring:
halving the ring to match a radius label would have made it lie about the stamp area.
No edit to `pointer.rs` was needed.

## The wall case

When the wall brush is selected the stepper shows the size the wall actually paints
(240 at max, not 320), because `editor/chrome.rs` now passes
`pointer::ring_diameter(state)` to the stepper as the painted diameter alongside the
stored radius the buttons step. In erase mode the ring and sweep use the full size, so
the label shows the full diameter then too. Selecting the wall therefore visibly moves
the number and the dot, as the ring also moves.

## The dot

`dot_diameter` now takes a painted diameter and maps it **linearly**, clamped to the
20 pt slot: `4 + 16 * clamp((d - 8) / 312, 0, 1)`, where 8 and 320 are the smallest and
largest painted diameters. Equal diameter steps move the dot by equal amounts, as they
move the ring. The old square-root scale (8 at default, 20 at max over a 28 to 320 ring)
is gone: diameter 28 paints a 5.03 dot, 80 paints 7.69, 200 paints 13.85, 320 fills
the slot at 20, and a mid-range diameter such as 160 paints 11.79, never the full dot.

## Files

- `src/ui/pills.rs`: stepper code split out so the file stays under the 200-line cap;
  `team_toggle` takes the stored radius and the painted diameter.
- `src/ui/pills_stepper.rs` (new): the stepper, `dot_diameter`, `step_size`, re-exported
  from `pills` under the same names.
- `src/editor/chrome.rs`: one call site passes `ring_diameter(state)`. A one-line wiring
  change outside the brief's owned list, required for the wall case above.
- `src/editor/mod.rs`: re-exports `ring_diameter` and `cursor_shape` so the stepper
  tests can read the painted ring shape the view builds.
- Tests: `src/ui/pills_stepper_geometry_tests.rs` updated to painted diameters, plus
  `src/ui/pills_stepper_truth_tests.rs` (new), registered in `src/ui/pills_tests.rs`.

## Tests

- `the_label_and_dot_agree_with_the_painted_ring` (`pills_stepper_truth_tests.rs`): for
  stored radii 4, 14, 40, 160, wall at 160, and wall erase at 160, reads the ring span
  off the painted `cursor_shape` stroke points (the shape `editor::view` builds) and
  asserts the label number and the dot agree with that span within 1 pt (label
  rounding), tolerance stated in the test.
- `the_dot_is_monotonic_and_never_full_at_mid_range`: dot diameter strictly increases
  over painted diameters 8 to 320 and stays below the slot maximum at 160.
- `the_dot_tracks_the_painted_diameter_and_clamps_to_its_slot` (geometry tests):
  endpoints 4 and 20, linear values at 28, 80 and 200, painted dot rects at five sizes.
- `cargo test pills`: 14 passed. `cargo test ring`: 45 passed in the lib plus 3 in the
  binary. `cargo test cursor`: 17 passed. One rerun in the middle failed to compile on
  a sibling lane's in-flight `palette_history_ink_tests.rs` (E0716, not this change);
  the rerun after that lane settled passed as above.
- Gate: no full gate was run. `pgrep -f gate.sh` returned nothing (rc=1) at the start
  and at the end, so no gate was live; only the targeted test runs above were run.
- Format: `cargo fmt`, then `cargo fmt --check` clean.

## Captures

Taken after a rebuild: `target/debug/battle-draw` mtime 22:32:31 SGT, newer than the
newest changed source (`src/ui/pills.rs`, `src/editor/mod.rs`, 22:31:16 SGT). Each is
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
2560x1440 PNG, in `docs/research/captures/2026-12-13-stepper/`:

- `cursor.png`: stepper reads **28** with a small dot beside a 28 ring at centre. The
  dot is small because the scale is linear now; the number carries the exact size.
- `cursor-max.png`: stepper reads **320** with a full dot under the 320 ring.
- `cursor-wall.png`: stepper reads **240** with a near-full dot under a ring visibly
  three quarters of the max ring. The stepper is no longer pixel-identical to max.
- `crops/wall-ring-and-stepper.png`: one frame holding the wall ring's edge (top left)
  and the stepper reading 240 (bottom right).

My reading: in all three frames the number, the dot and the ring now describe the same
brush, and switching soldier to wall at the same stored size changes the readout by
the same 25 percent the ring changes.
