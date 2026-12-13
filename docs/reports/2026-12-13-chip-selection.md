# 2026-12-13 — selected chip visible, wide silhouettes keep their height

Items 6 and 7 of `docs/reports/2026-12-13-palette-glyphs.md`. Brief:
`docs/briefs/2026-12-13-chip-selection.md`.

## Selection treatment (item 6)

Copied the reference tile (`crops/palette-glyphs/ref-04-terrain.png`): the selected chip is a
rounded pale-blue tile with a blue border, distinct from its neighbours, at the chip's own radius.

- New `chip_shape_for(brush, size, selected)` in `src/ui/chip.rs`. Unselected keeps the old plain
  white full-tile rect exactly. Selected paints the previously unused `chip_selected` fill
  (`#e6f0ff`) as a rounded rect inset by 2 pt (the border width) with radius `CHIP_RADIUS - 2`,
  concentric with the chip element's 9 pt radius. The inset is the fix itself: the old full-tile
  rect covered the element's 2 pt `chip_selected_border` ring, and the pale fill never painted.
- `chip_shape` stays as the unselected entry point, so other surfaces (result highlight, previews)
  are unchanged.
- One wiring change outside `chip.rs`: `src/ui/palette/chips.rs` passes its existing `selected`
  flag into `chip_interior`, which now calls `chip_shape_for`. No other behaviour there changes;
  the element keeps its 2 pt blue border, which is now visible because the field no longer
  covers it. `src/ui/chip/unit.rs` only takes the fit box described below.

## Wide-silhouette fit (item 7)

`fit_loops` now takes a fit rectangle instead of a square side. For a chip it is the tile width
inside the border by the old art-box height; for a sprite it is the square canvas.

- Aspect `width/height <= 1.25`: old fit unchanged (`min(box) * FIT / max(w, h)`), so narrow
  figures sit exactly where they sat.
- Aspect `> 1.25`: contained by height — scale is `box_height * FIT / height`, capped so the
  painted width stays within `0.98` of the box width. The width overhangs the square art box
  (that is what the wider tile is for) instead of shrinking the whole figure to a low strip.
  Feet stay on the box baseline; `inked`/`coverage` use the same fit.

Painted-height gains (fraction of the 30 pt art side, from the silhouette aspect ratios):
Snake 0.27 to 0.44, Alligator 0.31 to 0.51, Dragon 0.41 to 0.65, Cavalry 0.48 to 0.78,
Cheetah 0.54 to 0.78. Snake and Alligator still cannot fill the height — their resting
silhouettes are genuinely that flat (the raised S-neck and crocodile profile are glyph work,
items 2 and 3, not fit work) — but both now span nearly the full tile width at their real aspect.

## Tests

New `src/ui/chip_selection_tests.rs` (wired from `chip.rs`, 107 lines; `chip.rs` itself 196):

- `the_selected_chip_paints_a_pale_rounded_field_its_neighbours_do_not`: builds every Army chip
  through the real builder, asserts the selected first chip's field op is the pale rounded inset
  rect and every neighbour's is the plain white full-tile rect.
- `wide_silhouettes_keep_their_height_inside_the_chip`: scans `inked` for Snake (>= 0.40 of the
  art side), Alligator (>= 0.46), Dragon (>= 0.55), Cavalry and Cheetah (>= 0.65), and asserts
  none exceeds the art side.
- `narrow_figures_keep_the_old_fit`: Soldier's painted height stays in the old band.

Targeted run before the gate: `cargo test chip::` — 17 passed, including the three new tests.

## Captures

Binary rebuilt first: `target/debug/battle-draw` mtime 16:48:23, newer than `src/ui/chip.rs`
(16:48:11) and `src/ui/palette/chips.rs` (16:46:31). One tab at a time,
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`:

- `docs/research/captures/2026-12-13/chipsel-palette-army.png`
- `docs/research/captures/2026-12-13/chipsel-palette-animals.png`
- `docs/research/captures/2026-12-13/chipsel-palette-mythical.png`
- `docs/research/captures/2026-12-13/chipsel-palette-terrain.png`

Reading of the four first chips: on every tab the first chip now carries the blue border ring
and pale fill and is unmistakable against its seven neighbours, matching the reference's
selected tile in `ref-04-terrain.png`. Cavalry (Army) and Dragon (Mythical) are visibly larger
and taller; Cheetah's legs and body grew; Snake and Alligator read wider and slightly taller
but remain flat-profile glyphs, as expected — their posture is the separate glyph lane.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-chipsel-gate.log 2>&1`

GATE_EXIT: 0

- `test result: ok. 1275 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 94.40s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 97.94s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Files touched

- `src/ui/chip.rs` (196 lines), `src/ui/chip_selection_tests.rs` (new, 107 lines)
- `src/ui/chip/unit.rs` (fit box parameter only)
- `src/ui/palette/chips.rs` (passes `selected` through; wiring only)
- This report. No commits, no pushes. `src/demo.rs`, `src/main.rs` and terrain modules untouched.
