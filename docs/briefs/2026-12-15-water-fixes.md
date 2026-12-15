# 2026-12-15 — take the two fixable items out of the water row

## Why

The water-shading audit found the base fill, the 8 px wet/deep grid, the taint law, the ripple law and every emitter
matching the bundle, and the rest banding that only a shader can do. Two items are neither shader limits nor
deliberate:

1. **An invented wobble drift.** The bundle's shore wobble (`c3:22220`) is static in time; ours adds `time * 6.0` px to
   x (`src/battle/terrain_water.rs:35,45-47`), so every shore moves sideways at 6 px/s. `WOBBLE_DRIFT` should be 0
   (or the term removed) and the wobble evaluated at the static position the bundle uses.
2. **Rim drawn before ripples instead of last.** The bundle paints the shore/drop rim over the water and its ripples
   (`1.4 px smoothstep` bands at alpha 0.8 and 0.6); ours draws ripples after the rim, so a ripple can cross the rim.
   The rim's flat-versus-smoothstep shape is the accepted shader limit; its **order** is not and can be fixed.

## What to change

1. Set the wobble drift to zero (delete the drift constant if nothing else reads it — do not leave a dead constant
   behind for tests).
2. Draw the rim after the ripple pass so ripples are clipped beneath it, matching the bundle's paint order. Do not
   change the rim's colours, width or alpha: the banding/step approximation stays as recorded.
3. Update `PARITY` row 56 in both tables with the audit's text (section 6 of
   `docs/reports/2026-12-15-water-shading-audit.md`), dropping the wobble clause once the drift is gone and keeping
   the shader-limit list with its numbers.

## Proof

- A test that the shoreline is time-invariant: the same water shape drawn at two different `time` values is
  identical (the old drift fails this).
- A test that a ripple's painted element precedes the rim in draw order (or that the rim's element is the last water
  element), driving the production drawing function.
- A 1× capture of the water terrain scene (`terrain-field` or whichever state fields water) before and after if the
  scene exists; if a still cannot show the drift, say so (motion), and show the rim-over-ripple order if any scene
  has a ripple; otherwise the tests carry it.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-water-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/battle/terrain_water.rs`, `terrain_water_taint.rs` (order only), the water draw path if the
  order lives in `field.rs`/`frame.rs` (say which), `PARITY.md`, and one test module. Do **not** touch `src/ui/**`,
  `src/editor/**`, `src/app_view.rs` or the ice modules.
- 200-line cap with tests counted; pins re-recorded only with attribution.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-15-water-fixes.md`: what was removed, where the rim moved in the order, the tests, the capture
verdict, and the updated row.
