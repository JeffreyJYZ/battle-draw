# Spawn stroke identity, clippy precision and gate snapshot

Branch `fix/perfection-pass`, base `273a562`, uncommitted tree. No commits or pushes. Full gate left to the coordinator.

## Changed files and `wc -l`

- `src/sim/spawn.rs`: 430 (was 395)
- `src/sim/spawn_prefix_tests.rs`: 158 (was 113)
- `src/editor/canvas.rs`: 492 (was 483)
- `src/visuals/sickly.rs`: 120 (was 118)
- `src/sim/determinism_tests.rs`: 181 (was 176)
- `src/sim/battle_tests_colony_econ.rs`: 114 (was 110)
- `docs/reports/2026-12-22-spawn-identity-fixes.md`: this file (new)

`spawn.rs` and `canvas.rs` were over 200 lines before this change; both are named deliverables of the brief.

## 1. Stroke identity in the spawn stream

`stroke_seed` now takes the stroke's index in `Drawing.strokes` and mixes it after the other invariants. Index 0 mixes nothing, so the first stroke keeps its old stream bit for bit. `segment_seed` carries the index through, and the per-segment seed still mixes both endpoints, so appending a tail point leaves every earlier segment's seed and draws unchanged.

- `spawn_units_impl` enumerates `drawing.strokes` (terrain strokes included, then skipped as before), so the index is the real position in the drawing for both `spawn_units` and `spawn_units_placed`.
- New public helpers `stamp_points_at` and `stamp_points_in_at` take the index. `stamp_points` and `stamp_points_in` remain as index-0 wrappers, so existing callers and tests are unchanged.
- `src/editor/canvas.rs`: `draw_stroke_at` takes the index; `draw_stroke` stays as an index-0 wrapper for the terrain preview tests. Committed strokes draw at their enumerate index, and the in-progress stroke draws at `strokes.len()`, the index it gets once committed, so preview and battle spawn agree.

## 2. Sickly hash precision

`src/visuals/sickly.rs` used `43758.5453` twice as an `f32` literal. It is now `43758.545`, the shortest literal with the same bits. Bit equality checked before the edit: both round to `0x472aee8c` (`43758.546875`). A comment records the equivalence.

## 3. Colony economy end snapshot

`a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share` failed with `left: 26, right: 31` at the indoor end snapshot. Re-ran it after the spawn-index change: observed indoors `26`, soldiers still `6`. The expected indoor value is now `26`, with a comment naming the stroke-index spawn stream change. The hatch-gate assertions above it are untouched and still pass. This is the end snapshot, not the hatch gate.

## Tests

- `cargo test --lib prefix_tests`: 6 passed. Adds `two_identical_strokes_in_one_drawing_draw_different_stamps` (same stamp count per stroke, not every position equal) and `appending_to_the_second_stroke_keeps_its_earlier_stamps` (position and heading bits identical for every earlier stamp of stroke index 1).
- `cargo test --lib colony_econ_tests`: 2 passed.
- `cargo test --lib determinism_tests`: 1 passed with the re-recorded golden.
- `cargo test --lib editor::canvas`: 11 passed, 1 ignored (`canvas_bench`).
- `cargo test --lib sickly_overlay`: 3 passed.

## Fail-on-old evidence

Reverted only the index mix in `stroke_seed` (replaced it with `let _ = index;`). `cargo test --lib two_identical_strokes_in_one_drawing_draw_different_stamps` then failed:

```
test sim::spawn::prefix_tests::two_identical_strokes_in_one_drawing_draw_different_stamps ... FAILED
panicked at src/sim/spawn_prefix_tests.rs:99:5:
two identical strokes in one drawing must not share every stamp
```

Restored the mix. `src/sim/spawn.rs` sha256 before and after the restore: `c5a451d52c7ac7e2a4c12126ad2eab85965ae7e8c98c394ff1dd4a5e08614b91` (byte-identical).

## Golden change

`src/sim/determinism_tests.rs` moved from `0x6a281a12bed92825` to `0x148fa57c4e25376f` (printed `148fa57c4e25376f`, 40 units, 1200 ticks, `done=false`, `winner=None`, macos aarch64). The comment now names the stroke-index seed. No assertion was relaxed.

## Clippy and format

- `cargo clippy --all-targets`: zero warnings in any file this branch touches. `excessive_precision` is gone from `sickly.rs`. One pre-existing test-only clone warning in `canvas.rs` (`&[st.clone()]`) was also fixed with `std::slice::from_ref`. The remaining generated warnings are in untouched files.
- `cargo fmt --check`: clean (exit 0).
