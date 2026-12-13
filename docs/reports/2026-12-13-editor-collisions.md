# 2026-12-13 — editor chrome collisions: START anchoring and the PAUSED pill over the hint

Brief: `docs/briefs/2026-12-13-editor-collisions.md`, items 3 and 4 of `docs/reports/2026-12-13-editor-pass.md`. No gate was run, per the brief: other lanes are in the tree. Every test named below was run targeted, on the shared tree as it stood.

## START now anchors to the placed palette

`start_button` in `src/editor/chrome.rs` no longer positions against the viewport. `layer` computes the placed panel rect (default spot, or `palette_pos` clamped inside the window through the same layout helpers the palette paints from) and hands it to `start_rect`, which centres START on the panel horizontally and puts it one gap above the panel's top edge, gap `START_PANEL_GAP = 16.0` pt, shadow included. A second, accidental benefit: START is now centred on the panel rather than on the window, which removes defect 8 of the editor pass (START sitting about 74 logical points right of the palette centre in the default layout, because the panel is centred in the aspect-fit content rect while START was centred on the window).

The collision the brief asked to call out: above the panel is impossible at the top of the window. With the panel dragged to a top corner, a pill one gap above its top edge would either leave the viewport or sit in the top strip, over the hint line and, at the top-right, over the top-bar icon buttons. The choice made: when the above-panel spot would start higher than the hint strip's bottom (`HINT_Y + HINT_H` = 64 pt), START flips to one gap below the panel's bottom edge instead of overlapping the panel or the top bar. Either way the rect is clamped inside the viewport. At every size the layout sweep covers (narrowest 900x600) the flipped spot fits with room to spare, so the clamp never has to overlap the panel in practice; it only binds on a window shorter than the panel, the pill and two gaps combined, which no sweep size reaches. The moved-palette scene at (820, 90) takes the flipped spot, and the capture below shows it clear under the panel.

The existing clearance test still passes unchanged in substance: `the_editor_offers_start_once_there_is_something_to_fight` asserts the pill's bottom edge clears the default panel's top edge by at least 4 pt (it now clears by the full 16 pt gap).

## The hint yields while the PAUSED pill shows

What the reference does, read out of the bundle in `docs/research/assets/1ba73cf.js` before choosing: `#paused` is a centred pill at `top:52px` (86 px under team labels), rendered when the game reports paused. `#hint` sits at `top:46px`, and its rule `#hint:not(.error){display:none}` hides it unless it carries an error message, in which case its text is the error string, not the key hints. So in the reference the two never genuinely share the strip: the pill owns it, and the hint line is not drawn at all in normal play. Our port draws the instructional hint always, as a standing divergence, so the precedence had to be ported rather than the positions: while `s.paused`, `layer` in `src/editor/chrome.rs` does not add the hint bar at all, and the PAUSED pill (drawn by the editor view, untouched) stands alone. Unpausing restores the hint line exactly as before. The hint's own text also supports this: "Space to pause" is the wrong instruction while the game is already paused.

## Rect tests

Both tests drive the real chrome builder headlessly through `ui::dump` on a full `AppState`, not the geometry helpers alone.

- `start_travels_with_the_palette_to_each_corner` (`src/editor/chrome_collisions_tests.rs`): a drawn state with the palette at the default spot, all four corners, and the moved-palette position (820, 90). For each, START's rect from the dump is asserted inside the 1280x720 viewport, non-overlapping with the palette row's own rect, centred on the panel's centre within 1 pt, and exactly one gap (16 pt) from the panel, above or below, never both and never further. Below is the flipped case at the top corners and the moved position.
- `paused_pill_replaces_the_hint_line` (`src/editor/chrome_collisions_tests.rs`): at 1280x720 and at 900x600 (the narrowest size the layout sweep covers), a paused editor dump contains the `paused` pill and no `hint` or `hint-bar` row, so the two rects cannot intersect because only one surface is on screen; the unpaused control dump at the same sizes contains the hint and no pill, proving the suppression is tied to the paused state and nothing else.

Run targeted, all green: the five tests `start_travels_with_the_palette_to_each_corner`, `paused_pill_replaces_the_hint_line`, `the_editor_offers_start_once_there_is_something_to_fight`, `pausing_the_editor_renders_the_paused_pill` and `the_drawn_hint_is_centred_on_the_canvas`; then the wider module set `editor::chrome`, `editor::hint` and `editor::editor_counts_tests` (16 tests); then `editor_no_overflow_at_all_sizes`, `editor_text_fits`, `the_hint_bar_is_drawn_with_the_reference_text` and `a_paused_battle_does_not_leak_the_pill_onto_the_editor`. One slip to record: the first attempt at that targeted run piped through `tail`, which failed on a cargo argument error before any test ran and was rerun unpiped; no test output was truncated or relied on.

## Captures

Rebuilt first: `target/debug/battle-draw` at 2026-12-13 22:39:00 SGT, newer than `src/editor/chrome.rs` (22:37:58), `src/editor/chrome_tests.rs` (22:38:42) and `src/editor/chrome_collisions_tests.rs` (22:37:58). Captured one at a time with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`, no GUI launch.

- `docs/research/captures/2026-12-13/collisions-moved-palette.png` (2560x1440) and crop `docs/research/captures/2026-12-13/crops/editor-collisions/moved-palette-start.png`: reading it myself, START sits centred under the dragged panel with the 16-logical-point gap, clear of the top-bar icons and of the panel itself; the bottom of the screen is empty canvas with the counts pill and stepper where they belong, and nothing points at nothing any more. The crop shows panel, chips and START as one assembly.
- `docs/research/captures/2026-12-13/collisions-paused-editor.png` and crop `docs/research/captures/2026-12-13/crops/editor-collisions/paused-pill.png`: reading it myself, the PAUSED pill stands alone under the wordmark with no text behind it; the line that used to read "Tab for m[PAUSED]ce to pause" is simply absent while paused, and the rest of the empty editor is unchanged.

## Diff

- `src/editor/chrome.rs` (62 insertions, 129 deletions against HEAD, the deletions being the test module moving out): hint conditional on `!s.paused`; new `START_PANEL_GAP`, `placed_panel_rect` and `start_rect`; `start_button(viewport, panel)` positioned from `start_rect`; test modules split into path files. One hunk in this file is not mine and was preserved as found: the `pills::team_toggle` call now passes `super::pointer::ring_diameter(s)`, the stepper lane's uncommitted change (see the undo-enabled-ink report's tree), kept byte-for-byte.
- `src/editor/chrome_tests.rs` (new, 107 lines): the previous inline chrome tests moved verbatim, one unused import dropped.
- `src/editor/chrome_collisions_tests.rs` (new, 115 lines): the two rect tests above.
- `src/ui/layout.rs`: untouched. The anchoring helper lives in `src/editor/chrome.rs` because START's size constants live in `src/battle/chrome.rs` and layout importing battle chrome backwards was the worse trade; `layout` still supplies every rect used.
- Not touched, per the brief: `src/ui/pills.rs`, `src/ui/palette/**`, `tools/geom/**`, the terrain modules, `src/demo.rs`. No commits, no pushes. `cargo fmt` run, then `cargo fmt --check` clean; all three files under the 200-line cap (117, 107, 115).
