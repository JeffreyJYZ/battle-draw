# 2026-12-13 — three terrain test modules over the line cap

## Why

Measured now, not remembered:

```
src/battle/terrain_layer_tests.rs        232 lines
src/battle/terrain_water_ice_tests.rs    208
src/battle/terrain_water_tests.rs        201
```

All three predate this week's terrain work and none of them sets out to be that long: they accumulated
cases as water, ice and the layer were fixed. The cap is 200 with tests counted, and a test file is read
as often as the code it tests.

## What to do

Split each by subject into sibling modules under the crate's existing `#[path]` convention, keeping
every assertion. Suggested seams, adjust if the file reads differently:

- `terrain_layer_tests`: the per-kind dispatch cases (wall, water, ice, props) separate from the ribbon
  and end-cap cases;
- `terrain_water_ice_tests`: the water-run cases separate from the ice cases;
- `terrain_water_tests`: the coverage-band fill cases separate from the rim and wave cases.

Every resulting file must be under 200 lines with tests counted. Do not delete a test and do not
shorten a comment to fit — the fix for a cap is another file.

## Proof

- Report the before/after line count per file and the test count per module, and show that the total
  number of tests is unchanged (`cargo test --lib battle::terrain`, output to a file, unpiped).
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-terraintests-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/battle/terrain_layer_tests.rs`, `terrain_water_ice_tests.rs`,
  `terrain_water_tests.rs`, and any new sibling module they split into (plus the `#[path]`
  declarations in their parent). Do not touch the drawing code, `src/demo.rs` or `src/ui/**`.
- **Pure move.** No assertion changed, no expectation relaxed, no test renamed unless a rename is
  needed to keep two modules' names distinct — and say so when it is.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through
  `tail`. No commits, no pushes.

## Report

`docs/reports/2026-12-13-terrain-test-split.md`: per file before/after, the seam chosen, the test count
before and after, and the gate numbers.
