# 2026-12-13 — split `src/battle/terrain_layer.rs` (274 lines)

## Why

It is the last file in the terrain modules over the repo's 200-line cap with tests counted — 274
lines, older than this week's work, and now the file where `draw` dispatches every terrain kind,
where the ice ribbon and its end caps live, where props are scaled and drawn, and where a snapshot's
kind byte becomes a `TerrainKind`. Every one of the last three terrain changes had to read all of it.

## What to do

Split by responsibility, keeping every public name and behaviour:

- the **dispatch** (`draw`, `brush_of`) and the per-cell loop,
- the **ice ribbon and its end caps** (`ice_ribbon`, `ice_cap`),
- the **props** (`prop`, `prop_scale`, `tree`),
- the **kind mapping** (`kind_of`) if it reads better beside the dispatch or in its own file.

`src/battle/terrain_layer.rs` should end up as the thin module that re-exports what callers use,
or as the dispatch alone, whichever reads cleaner. Either way every file stays inside the cap.

## Rules

- **Pure refactor.** No behaviour change, no restyled value, no moved rect, no renamed key. Existing
  tests pass unmodified; if one must change to compile, the seam is wrong — move the seam and say so.
- Each file under the 200-line cap with tests counted.
- Files you own: `src/battle/terrain_layer.rs` and anything new beside it. Do **not** touch
  `src/battle/terrain_water*.rs`, `terrain_ice.rs`, `terrain_wall*.rs`, `terrain_stamps*.rs`,
  `src/ui/**` or `src/demo.rs`.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-layer-split-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-terrain-layer-split.md`: before/after line counts, the seam, any test that
moved, and the gate numbers.
