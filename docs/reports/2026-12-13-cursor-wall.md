# 2026-12-13 — `cursor-wall`: the scene selected a brush the visible tab cannot show

Item 5 of `docs/reports/2026-12-13-editor-pass.md` left two observations unexplained: no chip read as
selected in `cursor-wall`, and its ring measured 75% of `cursor-max`'s. Both have one cause, and it is the
scene, not the app. This report records the proof, the fix and the re-capture.

## Diagnosis

`scene_cursor_wall` set `selected_brush = 22` (the Wall, a Terrain brush) but left the palette on the Army
tab. The palette builds `brushes_for_tab(tab_index)`, so on Army it draws brushes 0–7 and none of them can
match brush 22: no chip is selected, correctly. The ring is 75% because the wall tool paints at
`theme::WALL_BRUSH_FACTOR` (0.75) of the stored radius, the same factor `editor::pointer::ring_diameter`
and `stroke_width` apply.

Both facts are now tests in `src/ring_capture_tests.rs`, driving the real view (`crate::app::view` through
`rune::Runtime`) rather than restating them:

- `a_wall_selection_on_the_army_tab_shows_no_selected_chip` builds the pre-fix state by hand (size = max,
  brush 22, cursor at 640×360, tab untouched), asserts the Army row drawn by the view contains no `chip-22`
  and that no chip carries `chip_selected_border`, the border colour the selected chip is painted with.
- `the_cursor_wall_scene_shows_the_wall_chip_selected_on_the_terrain_tab` takes `snap_state(CursorWall)`
  after the fix and asserts the visible row contains `chip-22` and that it is the only chip with the
  selected border.

Test output:

```
running 7 tests
test demo::ring_capture_tests::cursor_scene_sets_cursor_and_default_tool ... ok
test demo::ring_capture_tests::cursor_max_scene_sets_max_size ... ok
test demo::ring_capture_tests::cursor_wall_scene_sets_wall_at_max ... ok
test demo::ring_capture_tests::the_cursor_wall_ring_is_the_wall_factor_of_the_max_ring ... ok
test demo::ring_capture_tests::snap_state_round_trips_cursor_variants ... ok
test demo::ring_capture_tests::the_cursor_wall_scene_shows_the_wall_chip_selected_on_the_terrain_tab ... ok
test demo::ring_capture_tests::a_wall_selection_on_the_army_tab_shows_no_selected_chip ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1353 filtered out
```

## The 0.75 relation is the whole explanation

`the_cursor_wall_ring_is_the_wall_factor_of_the_max_ring` compares the two scenes through the ring the view
actually builds (`editor::cursor_shape` with `editor::ring_diameter`), reading the stroke points' x-span:

- same `brush_size` (160) and same cursor position in both scenes, erase ring off in both, so the tool is
  the only variable;
- `cursor-max` spans exactly 320 (2 × 160), `cursor-wall` exactly 240 (2 × 160 × 0.75), tolerance 1e-3;
- the wall span equals `editor::ring_diameter` for its own state to 1e-3, so no second scale is applied
  between the scene and the painted ring;
- ratio 0.7500 to 1e-4.

Nothing else in the scene scales the ring. The fix changes only the tab and picked brush, not the geometry, so
the pass's own raster measurement of this ring (484/644 px at 2×, 242/322 logical) still applies.

## The fix

`src/demo.rs`, `scene_cursor_wall` only:

```diff
 pub fn scene_cursor_wall(s: &mut AppState) {
     s.editor.brush_size = crate::ui::theme::MAX_BRUSH_SIZE;
     s.editor.selected_brush = 22;
+    let tab = s.editor.tab_for_selected();
+    s.editor.open_tab(tab);
+    // `open_tab` restores that tab's remembered pick; the scene wants the wall itself.
+    s.editor.selected_brush = 22;
+    s.editor.remember_pick(22);
     s.editor.cursor = crate::editor::BrushCursor::at(true, 640.0, 360.0);
 }
```

`tab_for_selected` is the editor's own mapping from a brush to its category tab, `open_tab` is what the
palette's tab press calls, and `remember_pick` is what a chip press records. The scene now reaches the
same state a player does by opening Terrain and clicking the wall: new brush, tab and remembered pick in
one coherent state. No app code changed.

## Capture

`target/debug/battle-draw` rebuilt at 22:53:30, newer than `src/demo.rs` at 22:50:48 and
`src/ring_capture_tests.rs` at 22:53:00. Snapped with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=cursor-wall`:

![cursor-wall after the fix](../research/captures/2026-12-13/cursor-wall-fixed.png)

File: `docs/research/captures/2026-12-13/cursor-wall-fixed.png` (the pass's own `cursor-wall.png` is left
untouched).

Reading it against the pass's capture:

- The Terrain tab is the active one (pale pill behind "Terrain"), and the wall chip — the first, dark bar —
  is the selected tile: blue 2pt border and pale fill. The selected-tool evidence the pass found missing is
  now on screen.
- The ring is the smaller wall ring, ~240 logical across, around a pale disc, and it reads as a wall brush
  cursor rather than a mystery shrink.
- The stepper now reads **240** with a near-full dot. That differs from the pass, which read 160; the
  stepper truth fix landed in `142ca55` after that pass, so the pass's "stepper still claims 160" line is
  stale at HEAD. With the Terrain tab open the number and the ring agree.

## Scope and checks

- Files changed: `src/demo.rs`, `src/ring_capture_tests.rs`. Nothing under `src/ui/**`, `src/editor/**` or
  the terrain modules.
- `src/ring_capture_tests.rs` is 199 lines; `src/demo.rs` grew 7 lines (it was already over 200 before this
  change).
- `cargo fmt`, then `cargo fmt --check`: clean.
- No gate run, no commits, no pushes, per the brief.
