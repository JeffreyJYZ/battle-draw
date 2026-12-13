# 2026-12-13 — undo and redo buttons

Undo (`U`/`Cmd-Z`) and redo (`R`/`Cmd-Y`/`Shift-Cmd-Z`) were key-only. Both now also have
visible controls in the palette panel header on the editor screen. The keys are unchanged.

## Where the controls sit

Inside the palette panel, at the right end of the tab row, on the tab row's centre line:
two 24×24 round buttons (`history-undo`, then `history-redo`), 4 pt apart, flush to the
panel's right padding. The centred tab row ends before them and the chip row starts below
them, so neither a tab nor a chip is covered and the panel's outer rect does not change.

At 1280×720:

- Palette panel: `[362.4, 615.8, 406, 83]` (unchanged).
- Undo: `[709.4, 621.8, 24, 24]`, 347 pt from the panel's left edge, 6 pt from its top.
- Redo: `[737.4, 621.8, 24, 24]`, 375 pt from the panel's left edge.

Because the rects derive from the panel rect, the buttons follow the panel when it is
dragged. They do not appear on the battle or result screens (no palette there), and the
top-right strip keeps its four reference icons: `t::ICON_BTN_COUNT`, `layout::icon_rects`
and its flush-right geometry are untouched.

The keys avoid the top strip's `icon-` prefix on purpose. Two existing tests treat every
`icon-*` button as a strip icon (`top_bar_has_title_and_four_buttons` counts the prefix,
`editor_fixed_chrome_sizes` sizes it at 36 pt); the first gate run failed both with
`icon-undo`/`icon-redo` (24 pt, count 8 instead of 4). `history-*` keeps the strip's
tests and meaning intact without excluding anything from them.

Sizes are theme constants: `HISTORY_BTN_SIZE` (24), `HISTORY_BTN_GAP` (4) and
`HISTORY_ICON_SIZE` (16) in `src/ui/theme.rs`.

## Icon approach

A vector glyph, not a font: `palette::history_shape` strokes a curved arrow in a 16 pt
view box (arrowhead plus a shaft curving away), redo mirrored. It uses the same
`Shape`/`stroke_svg` mechanism as the top strip's glyphs (`ui::topbar::glyph_shape`).
Buttons are round, white-filled with the hairline border, matching the strip's buttons.
Labels are `Undo (U)` and `Redo (R)`.

## Disabled-state rule

Enabled state is `History::can_undo()` / `can_redo()`, read by the editor chrome when it
builds the palette (`src/editor/chrome.rs`) and passed into `palette::panel`.

- Live: arrow in the full icon ink (`#3f4247`), pointer cursor, press calls
  `EditorState::undo()` / `redo()` — the same operations the keys call.
- Disabled: arrow in the muted ink (`#8c8c8c`), default cursor, no press handler at all:
  the top strip's inert treatment, so the button cannot look live and do nothing.

This needed `can_undo`/`can_redo` to stop being `#[cfg(test)]`
(`src/editor/history.rs`, two attributes removed): production chrome cannot read a
test-only method, and the stacks' fields are private to that module. `undo_len` stays
test-only.

Either way each button owns an empty `on_drag`, like a chip, so a press or drag starting
on a history button never moves the draggable panel and never changes the brush
selection.

## Tests

New module `src/ui/palette_history_tests.rs` (194 lines), three tests:

- `both_buttons_sit_in_the_panel_header_and_the_panel_rect_is_unchanged`: drives the real
  view tree (dump) at 1280×720; the painted `palette` rect equals
  `layout::panel_rect`, both buttons sit at `palette::history_rects`, inside the panel,
  overlapping no tab or chip on any tab; absent on the battle screen; the top strip
  still has exactly its four icons.
- `the_disabled_look_is_the_muted_ink_and_both_glyphs_draw`: `history_ink(true)` is the
  icon ink, `history_ink(false)` the muted ink, and both glyphs draw in both states.
- `presses_drive_the_same_history_the_keys_drive`: headless runtime with one stroke
  recorded through the real commit path (`plan_push`); a redo press while redo is empty
  changes nothing and does not move the panel; a drag starting on undo does not move the
  panel; an undo press removes the stroke and enables redo; a second undo press while
  disabled is a no-op; a redo press restores the stroke; the brush selection never
  changes. The existing `palette_move_tests` and chip press tests pass unchanged.

## Capture

`docs/research/captures/2026-12-13/undo-redo.png`, taken with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=drawn`
and read back: the pair sits at the palette header's right end, undo in the live ink and
redo muted, as the drawn scene requires (four recorded strokes, nothing undone yet).

One scene fix was needed for that capture to be honest: the `drawn` snap state pushed
strokes straight into the drawing, bypassing history, so undo read disabled over a
plainly drawn army. `SnapState::Drawn` in `src/demo.rs` now records through
`History::push`, the same call a real drag commit makes. Capture-only code; no runtime
path changes.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-undo-gate.log 2>&1`

- `GATE_EXIT:0` (after one `GATE_EXIT:101` run that caught the `icon-` prefix collision
  described above; renamed, re-gated green).
- `test result: ok. 1230 passed; 0 failed; 17 ignored` (lib suite).
- `test result: ok. 1269 passed; 0 failed; 17 ignored` (bin suite).

## Files

- `src/ui/palette.rs`: `history_rects`, `history_ink`, `history_shape`, the buttons in
  `panel`, and the test-module wiring. `panel` gained `can_undo`/`can_redo` parameters.
- `src/editor/chrome.rs`: passes `s.history.can_undo()` / `can_redo()` (2 lines).
- `src/ui/theme.rs`: the three size constants only.
- `src/editor/history.rs`: `can_undo`/`can_redo` ungated (see above).
- `src/demo.rs`: the `drawn` snap scene records through history (see above).
- `src/ui/palette_history_tests.rs`: new tests.

No commits, no pushes.
