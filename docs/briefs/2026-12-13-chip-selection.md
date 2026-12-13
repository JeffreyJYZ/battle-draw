# 2026-12-13 — you cannot see which brush is selected

## Why

`docs/reports/2026-12-13-palette-glyphs.md` item 6, confirmed in every one of the four tab captures:
**the selected chip looks exactly like the others.** A player has no way to tell which brush they are
about to draw with, on any tab, which is the most basic feedback the palette owes them.

The report's reading of the cause is specific: the chip's full-tile field rect in `chip_shape`
covers the two-point selection border, and the selection fill `chip_selected` is defined but never
used as the chip's fill.

## What to do

1. Make the selected chip unmistakable at 1280×720 — its own fill (the unused `chip_selected`), a
   border that is not covered by the interior, or both. Match the reference's treatment
   (`1ba73cf.js`, the palette chip rules) if it has one; if ours is clearer, say which you chose.
2. Keep the unselected chip exactly as it is.
3. While you are in that function: wide silhouettes shrink vertically because the fit uses
   `max(width, height)`, so Snake, Alligator, Cheetah, Dragon and Cavalry sit as low strips
   (item 7). Fix the fit so a wide silhouette keeps its height, without changing how the narrow
   figures sit. If the two changes belong in different functions, keep them in separate commits'
   worth of edits and say so.

## Proof

- A test that renders the same tab twice with different selected brushes and asserts the selected
  chip's painted fill or border differs from its neighbours — driven by the real chip builder, and
  asserting on the drawn element, not on a flag.
- A test that a wide silhouette's painted height is at least a stated fraction of the chip's
  interior, for one brush per tab that was flattened.
- Rebuild, re-capture all four tabs (`--snap-state=palette-army`, `palette-animals`,
  `palette-mythical`, `palette-terrain` or whatever names the review added), confirm the binary's
  mtime is newer than your files, and look at the first chip of each.

## Rules

- Files you own: `src/ui/chip.rs` and its test module(s). Nothing else — `src/demo.rs`,
  `src/main.rs` and `src/battle/terrain_layer*.rs` belong to other lanes; the terrain *palette art*
  is a separate job and not yours.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-chipsel-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-chip-selection.md`: the treatment chosen, the fit change, the tests, the
capture paths and your reading of the four first chips.
