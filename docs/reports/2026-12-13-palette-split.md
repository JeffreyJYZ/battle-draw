# 2026-12-13 — palette split report

## Before / after line counts

Before: `src/ui/palette.rs` alone, 505 lines (inline `mod tests` at lines 371-505, plus the two
external test files `src/ui/palette_move_tests.rs` at 109 lines and
`src/ui/palette_history_tests.rs` at 194 lines, both left in place and untouched).

After (`wc -l`, tests included in each file's count):

| file | lines |
| --- | --- |
| `src/ui/palette.rs` | 73 |
| `src/ui/palette/tabs.rs` | 124 |
| `src/ui/palette/chips.rs` | 105 |
| `src/ui/palette/tooltip.rs` | 158 |
| `src/ui/palette/history.rs` | 90 |
| `src/ui/palette/drag.rs` | 31 |

Every new file is under the 200-line cap. Total grows 505 to 581 because each submodule carries
its own module doc and `use` block where the single file shared one; no line of behaviour was
added or dropped.

## Seam chosen and why

Five sibling modules under `src/ui/palette/`, one per responsibility the brief named, plus the
tooltip split out of the chip grid:

- `tabs.rs` — `Tab`, `TABS`, `TAB_LABELS`, `CATEGORIES`, `brushes_for_tab`, and the tab-row
  builder. The tab table is the data every other palette caller reads (`TAB_LABELS`,
  `brushes_for_tab`, `CATEGORIES` are used from `editor/`, `run_keys.rs`, hit tests), so the
  data and the row that draws it stay together.
- `chips.rs` — the chip-row builder and `chip_interior`. Takes the brush slice and the chip
  rects the panel already computed, so the rects the tooltip positions against are the same
  rects the chips drew from.
- `tooltip.rs` — the hover tooltip, extracted from the chip grid into its own module returning
  `Option<El>`. It is the only part that is neither a chip nor drawn unconditionally; keeping
  it in `chips.rs` pushed that file past 200 once its tests were counted.
- `history.rs` — `history_rects`, `history_ink`, `history_shape`, and the (now `pub(super)`)
  history button.
- `drag.rs` — `on_palette_drag`, unchanged.

`src/ui/palette.rs` keeps only the panel shell: rect computation, the outer `col` with its
fill/radius/border/shadow and its press/drag handlers, and assembly of the five children in
the original order (tab row, undo, redo, chip row, tooltip). It re-exports every previously
public name (`Tab`, `TABS`, `TAB_LABELS`, `CATEGORIES`, `brushes_for_tab`, `panel`,
`history_rects`, `history_ink`, `history_shape`, `on_palette_drag`), so `palette::panel(...)`
and every other existing call path compile unchanged. This is the same file-module-plus-subdir
layout `chip.rs` (`chip/tint.rs`, `chip/unit.rs`) and `theme.rs` (`theme/palette.rs`) already
use in this crate.

## Tests moved

Test bodies are unmodified. Only the `use` lines changed where a test moved into a submodule
(it now names `brushes_for_tab` via `crate::ui::palette::brushes_for_tab` instead of the old
parent glob), because the seam moved, not the test.

Moved with their modules (all from the old inline `mod tests` in `palette.rs`):

- into `tabs.rs`: `four_tabs_in_reference_order`, `each_tab_has_chips`,
  `army_tab_is_the_eight_soldiers_row_of_eight`
- into `chips.rs`: `chip_rows_fit_the_panel_at_the_reference_width`,
  `the_selected_chip_is_outlined_but_never_filled_with_a_swatch`
- into `tooltip.rs`: `hovering_a_chip_shows_its_name_and_digit`,
  `leaving_a_chip_hides_its_tooltip`

Not moved, byte-identical, still wired from `palette.rs` by the same `#[path = ...]`
attributes: `palette_move_tests.rs` (3 tests) and `palette_history_tests.rs` (3 tests). Note:
`palette_move_tests.rs` already carried an unrelated modification in the tree when this lane
started (an unused `ElementInfo` import removed); this lane did not touch that file.

## Gate

One gate run, unpiped, to `/tmp/bd-palette-split-gate.log`:

- `GATE_EXIT=0`
- `test result: ok. 1235 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 331.66s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 116.28s`
- A third `test result:` line follows in the log (0 passed, the doc-test target); both test
  suites above are the gate's `cargo test` result.

## Things that look wrong, reported not fixed

- The panel comment and the `on_palette_drag` doc both say chips and tabs carry their own
  empty `on_drag` so a press on them never moves the panel. Tabs do not: only chips and the
  history buttons carry an empty drag. A press starting on the tab strip does move the panel,
  which is what `dragging_the_tab_strip_moves_the_panel_and_chips_follow` asserts. The comment
  overclaims; behaviour is consistent with the test.
- `chip_interior`'s doc says "the silhouette canvas, then its label under it". The function
  draws only the silhouette canvas; there is no label element. Stale doc line, left as-is.
- The tooltip inner row builds its digit text as `format!(" {d}")` with a leading space and a
  `ml(6.0)` margin on the same element, so the spacing is doubled. Cosmetic only; left as-is.
