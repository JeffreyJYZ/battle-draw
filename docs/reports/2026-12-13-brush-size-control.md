# Brush-size control — 2026-12-13

## What landed

A visible brush-size stepper in the empty bottom-right corner, left of the `Team battle`
toggle: `[−] ● 14 [+]`. It is part of the bottom-right cluster `pills::team_toggle` returns,
so it appears on the drawing screen only (the battle screen never builds that cluster) and
needs no new call site beyond passing the current size in.

- Container: key `brush-size`, role `group`, label `Brush size <n>`, 104 × 28 pt, white fill
  and hairline border like the neighbouring pills. Order left to right: minus button
  (`brush-size-minus`), dot slot (`brush-dot-slot` holding `brush-dot`), readout
  (`brush-size-label`, the radius in points, rounded), plus button (`brush-size-plus`).
- Buttons are 20 pt circles. A live button is filled `chip_selected` with `icon` ink and a
  pointer cursor; at the size limit it takes no press, drops the fill and dims its mark to
  `ink_muted` with the default cursor, the same inert treatment the top strip uses. Both
  buttons and the container own an empty drag, so a press or drag that starts on the stepper
  never reaches the canvas or the panel.

## Rects

`brush_stepper_rect(viewport)` in `src/ui/pills.rs`: the toggle's height, its right edge
8 pt left of the toggle's left edge (`toggle_x − 8 − 104`).

| Window | Stepper rect | Toggle left | Panel right | Clearance to panel |
|---|---|---|---|---|
| 1280 × 720 | x 888.8, y 670.9, 104 × 28 | 1000.8 | 768.4 | 120 pt |
| 1024 × 640 | x 664.4, y 562.7, 104 × 28 | 776.4 | 655.3 | 9 pt |

The 104 pt width is the binding constraint: at the narrowest swept window (1024 × 640) only
121 pt sits between the panel's right edge and the toggle, and the stepper needs 104 + 8
(gap) of it. The START pill is centred and clears the stepper at every swept size; all three
clearances are asserted from the painted tree (dump rects), not from the layout helpers
alone, and every child rect is asserted inside the container rect.

## Dot scaling

Square-root scale over the slot: `dot_diameter(size) = 4 + 16 × sqrt((size − 4) / 156)`
(`DOT_MIN` 4 pt at the 4 pt minimum radius, `DOT_MAX` 20 pt — the slot — at 160 pt). The
dot is a glanceable relative size, not a ruler; the number beside it stays the exact
readout. Painted diameters at the pinned sizes, each strictly above the last and inside
the slot: 4 → 4.0, 14 → 8.1, 40 → 11.7, 100 → 16.6, 160 → 20.0 pt. Small brushes stay
separable: radius 10 reads 7.1 pt against the 4 pt floor at radius 4. The dot is centred
in a fixed slot, so the layout never jumps as the size changes.

Supersedes the first cut (linear `2 × size` clamped at 20), which saturated at radius 10
and read "big" for the whole range where players actually draw.

## Same path as the wheel

One press is one wheel notch: `BRUSH_STEP_DY = 100`, fed through the wheel's own law. The
button handler is `on_press_tx` calling `crate::editor::on_wheel(s, dy, tx)` directly — the
identical function the canvas wheel handler calls — and the enabled check uses the shared
pure core `wheel_size` that `on_wheel` delegates to. The wheel itself is untouched.

## Rejected

- **Additive ±1 pt steps.** A second size law; the brief forbids it and the wheel is
  multiplicative (`exp`), so ±1 pt would also feel dead at large sizes and huge at small.
- **A slider.** Wider than the 121 pt pocket at 1024 pt, and a drag on it fights the
  canvas/panel drag handling; two buttons plus a readout say more in less room.
- **Inside the palette panel.** The panel is draggable, so the control would move and could
  be dragged over the toggle; the panel header is already crowded with the history pair.
- **A fifth top-strip icon.** The strip is a tested fixed count of four with flush-right
  geometry; the bottom-right corner was empty and asked for this.
- **Linear dot, real size until clamped** (first cut). Saturates at radius 10: the default
  14 pt brush already filled the slot and told a player nothing across 10–160.
- **Log-scaled dot.** Also monotonic and fine, but sqrt states in one line and spreads the
  top of the range (100→160 still gains 3.5 pt) at least as well.
- **Stepper as a child of the toggle row.** A press on the stepper would be inside the
  toggle's press element; the cluster wrapper carries no press of its own, and a test
  asserts a stepper press never flips `team_battle`.

## Deviations from file ownership (two one-liners, both forced)

The brief confined edits to `src/ui/pills.rs` plus one new test module, but two one-line
touches outside it were unavoidable:

- `src/editor/chrome.rs` (1 line): pass `s.brush_size` into `team_toggle`. The dot diameter,
  the readout and the disabled state are build-time values; rune `El` has no state-bound
  children, and `team_toggle(viewport, on)` received no size, so the dot could not track the
  real radius without it.
- `src/editor/mod.rs` (1 line): `pub use pointer::{on_wheel, wheel_size};`. The `pointer`
  module is private to `editor`, so `ui::pills` could not call the wheel path at all.

Both are single lines with no behaviour change beyond exposing/passing existing values, and
both should survive the open PR's merge trivially. Line counts after the test split below:
`src/ui/pills.rs` 200 (not grown by the split), `src/ui/pills_tests.rs` 47,
`src/ui/pills_stepper_geometry_tests.rs` 143, `src/ui/pills_stepper_press_tests.rs` 96,
`src/ui/pills_toggle_tests.rs` 28 — every file under the 200 cap.

## Tests

Split by subject under the crate's `#[path]` test-module convention, every assertion kept
verbatim from the single-module version: parent `src/ui/pills_tests.rs` (47 lines, shared
harness only) with siblings `pills_stepper_geometry_tests.rs` (143: presence, clearances,
dot painting), `pills_stepper_press_tests.rs` (96: press-through-wheel, clamping/disabled),
and `pills_toggle_tests.rs` (28: the four pre-existing pills cases). `pills.rs` itself was
not touched by the split and stays at 200 lines:

- `the_stepper_is_on_the_drawing_screen_and_absent_from_a_battle` — present with readout
  `14` and group label on the editor (real `app::view` dump); absent with the toggle on a
  battle screen.
- `the_stepper_clears_the_toggle_the_panel_and_start_at_every_swept_size` — at 1280 × 720,
  1024 × 640 and 1600 × 900: no overlap with toggle, panel or START; painted rect equals
  `brush_stepper_rect`; every child inside the container.
- `the_dot_tracks_the_real_radius_and_clamps_to_its_slot` — sqrt mapping pinned pure
  (4→4, 10→7.14, 14→8.05, 40→11.69, 100→16.55, 160→20) and painted diameters at
  4/14/40/100/160 asserted strictly increasing, inside the slot, centred, with readout.
- `a_press_steps_through_the_same_on_wheel_the_canvas_uses` — real runtime clicks on both
  buttons land exactly on `on_wheel` results from the same starting size; two presses equal
  two wheel notches; neither press flips the toggle or draws a stroke.
- `the_stepper_clamps_at_both_ends_and_dims_the_dead_button` — repeated steps pin at
  `MIN_BRUSH_SIZE`/`MAX_BRUSH_SIZE` (4/160); at each limit the dead button's fill and mark
  ink switch to the disabled look and a click changes nothing, while the other button stays
  live.

## Proof

- Targeted: `cargo test pills` — 12 passed (includes the 5 new tests above plus the 4
  relocated ones and layout neighbours).
- Gate (final run after the dot remap and test split, unpiped to file):
  `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-brushsize-gate3.log 2>&1`
  — `GATE_EXIT=0`. All `test result:` lines: `1235 passed; 0 failed`,
  `39 passed; 0 failed`, and `0 passed` (the empty suite). Two earlier green gate runs
  preceded the remap and the split; this is the number for the tree as left. Note: a
  sibling warning-pass lane had edits in the shared tree during these runs.
- Capture: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/brush-size.png --settle --snap-state=drawn` — shows
  `[−] ● 14 [+]` immediately left of the Team battle toggle, clear of the palette panel and
  the START pill.
