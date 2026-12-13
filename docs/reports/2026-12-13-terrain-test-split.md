# 2026-12-13 — three terrain test modules split under the line cap

Pure move. No assertion changed, no expectation relaxed, no test deleted, no test renamed.
No comment shortened to fit: the only comment text changed is the one-line module doc of each
split file, rewritten to name the subject that file now holds. Helpers each moved block needs
(`terrain`/`rendered`/`fills`, `cells`/`pond`/`rendered`, `dab`, `ice_dab`, `seg_dist`, `near`,
`strokes`) are duplicated into the sibling file, the crate's existing convention (see
`terrain_run_ends_tests.rs`, which duplicates `dab`/`ice_dab` the same way). One pre-existing
warning moved with its test (`unused variable: c` in `an_ice_stroke_bridges_without_inner_seams`,
was `terrain_water_ice_tests.rs:200`, now `terrain_ice_stroke_tests.rs:95`); the warning count
is unchanged at 7 in the filtered run.

## Files: before / after

| File | Before | After |
|---|---|---|
| `src/battle/terrain_layer_tests.rs` | 232 | 136 |
| `src/battle/terrain_layer_footprint_tests.rs` (new) | — | 135 |
| `src/battle/terrain_water_ice_tests.rs` | 208 | 141 |
| `src/battle/terrain_ice_stroke_tests.rs` (new) | — | 103 |
| `src/battle/terrain_water_tests.rs` | 201 | 136 |
| `src/battle/terrain_water_surface_tests.rs` (new) | — | 120 |

## Seams chosen

- `terrain_layer_tests`: per-kind dispatch cases stay (`a_wall_draws_a_shadow_a_face_and_a_top`,
  `water_without_a_published_field_still_draws_its_band`, `ice_draws_its_sheet_over_lake_colour`,
  `the_three_layers_keep_their_own_masks`). The footprint cases move to
  `terrain_layer_footprint_tests.rs` (`mod footprint_tests` in `terrain_layer.rs`):
  `a_prop_draws_its_own_silhouette_in_its_own_colour`,
  `a_tree_stamp_is_canopy_over_trunk_at_the_reference_ratio`,
  `a_wall_is_drawn_at_its_footprint_not_as_a_stamp`, `a_barrel_stands_taller_than_it_is_wide`,
  with the `extents` helper they use.
- `terrain_water_ice_tests`: water-run cases stay (`a_water_stroke_is_one_surface_without_seams`,
  `a_single_water_cell_still_has_an_edge`). The ice cases move to
  `terrain_ice_stroke_tests.rs` (`mod ice_stroke_tests` in `terrain_layer.rs`):
  `ice_ink_differs_from_the_white_field`, `an_ice_stroke_bridges_without_inner_seams`, with
  `ice_dab` and `seg_dist`.
- `terrain_water_tests`: coverage-band fill cases stay (`the_drawn_ramp_follows_the_published_cells`,
  `the_band_mix_follows_the_deep_channel_not_the_level`, with `fills` and `band`). The rim and
  wave cases move to `terrain_water_surface_tests.rs` (`mod surface_tests` in `terrain_water.rs`):
  `the_surface_moves_between_two_times`,
  `the_half_depth_line_sits_where_the_depth_channel_is_half`, `the_shore_rim_wobbles`, with
  `strokes` and `near`.

## Test count: unchanged

`cargo test --lib battle::terrain`, output to a file, unpiped:

- Before: `running 56 tests`, `54 passed; 0 failed; 2 ignored`.
- After: `running 56 tests`, `54 passed; 0 failed; 2 ignored`.

Per module, before and after: `terrain_layer::tests` 8 → 4 + `footprint_tests` 4;
`terrain_layer::water_ice_tests` 4 → 2 + `ice_stroke_tests` 2; `terrain_water::tests` 5 → 2 +
`surface_tests` 3. The before/after name diff over all 56 filtered tests shows only the nine
moved tests changing module path. Assertion counts per combined file are also unchanged
(terrain layer 25, water-ice 9, water 9), counted with `rg -c assert` on the HEAD file and on
the after pair.

## Gate

One gate, unpiped, to a file:
`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-terraintests-gate.log 2>&1`

- `GATE_EXIT:0`
- `test result: ok. 1299 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 140.53s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 119.02s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

The first gate run failed `cargo fmt --check` on a trailing blank line left at the end of each
truncated file; those three blank lines were removed and the gate re-run green above. The tree
also carried a sibling lane's uncommitted changes in `src/ui/chip/**` throughout; they are not
part of this work and were not touched.
