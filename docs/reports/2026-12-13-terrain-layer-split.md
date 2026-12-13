# 2026-12-13 — split `src/battle/terrain_layer.rs`

Pure refactor. No behaviour change: every moved body is byte-identical except its new module
path, imports, and `fn` widened to `pub(super)` where the parent dispatch calls it.

## Line counts

| File | Before | After |
| --- | --- | --- |
| `src/battle/terrain_layer.rs` | 274 | 170 |
| `src/battle/terrain_layer_ice.rs` | — | 45 |
| `src/battle/terrain_layer_props.rs` | — | 84 |

170 + 45 + 84 = 299, against 274 before: +25 of module docs, imports and the re-export line.
Every split file is inside the 200-line cap.

## The seam

- `terrain_layer.rs` keeps the dispatch alone: the module doc, `KIND_WALL`/`KIND_WATER`/
  `KIND_ICE`, `brush_of`, `draw` (the merged water field, the ice-run rim/ribbon/cap-end
  computation, the per-cell loop) and `draw_one`. It declares the two new submodules by
  `#[path = "..."]`, the same shape its test modules already used, so `src/battle/mod.rs`
  needed no edit.
- `terrain_layer_ice.rs` (`mod ice_run`) holds `ice_ribbon` and `ice_cap` verbatim.
- `terrain_layer_props.rs` (`mod props`) holds `kind_of`, `prop_scale`, `prop`, `TREE_BARK`
  and `tree` verbatim. One doc-only change forced by the move: `prop_scale`'s "(see
  [`draw_one`])" now reads "(see `draw_one` in the parent module)" because the link target
  moved to the parent.

## Public names preserved

`terrain_layer::{draw, brush_of, kind_of, prop_scale, KIND_WALL, KIND_WATER, KIND_ICE}` all
still resolve at the same path. `kind_of` and `prop_scale` are defined in `props` and
re-exported with `pub use props::{kind_of, prop_scale};` in `terrain_layer.rs`, so the
callers in `field.rs`, `editor/canvas.rs`, `canopy_front.rs` and `terrain_water_union.rs`
are untouched, as are the other terrain modules, `src/ui/**` and `src/demo.rs`.

## Tests moved

None. The three test modules stay attached to `terrain_layer` by the same `#[path]`
declarations at the bottom of `terrain_layer.rs`, and no test file was edited: `super::*`
still brings `SnapTerrain`, `Shape`, the kind constants, `brush_of` and `prop_scale` into
scope, so the seam needed no test change. All 14 tests under `battle::terrain_layer`
(`tests`, `water_ice_tests`, `run_ends_tests`) pass. Those pre-existing test files are
unchanged and keep their own counts (`terrain_layer_tests.rs` 232 lines,
`terrain_water_ice_tests.rs` 208, `terrain_run_ends_tests.rs` 163); splitting them was out
of scope for a pure refactor with tests unmodified.

## Gate

One run, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
/tmp/bd-layer-split-gate.log 2>&1` (fmt check, clippy, test, release build).

- `GATE_EXIT=0`
- `test result: ok. 1272 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 97.30s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 147.73s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

No clippy warnings name the three split files. No commits made.
