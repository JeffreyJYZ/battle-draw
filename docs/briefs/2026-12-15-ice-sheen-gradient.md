# 2026-12-15 — the ice sheen as a 9-stop elliptical gradient? An experiment

## Why

With the ice and water rims now banded smoothstep strokes, the only large item left in row 57 is the **sheen**:
the bundle's crossed-sine field (two sines `0.045` / `0.013`, `0.35 * smoothstep(0.55, 0.9)`) drawn by us as three
flat white alphas on 8 px cells. The audit computed an exact-enough alternative:

- per cross, an **elliptical radial gradient** with axes about **18 × 69 px** at the `s = 0.55` contour, **9 stops**
  at `0 / 0.471 / 0.55 / 0.63 / 0.71 / 0.79 / 0.87 / 0.94 / 1.0` with alphas
  `0.350 / 0.350 / 0.340 / 0.305 / 0.245 / 0.166 / 0.081 / 0.021 / 0`, plus clipping to the mask and live cells.

It called that "more ops, not a smaller change". But "more ops" is worth testing the way the rim was: if an ice
sheet can afford one gradient per cross inside the terrain budget, the 8 px steps (1–9 levels) become a smooth
falloff and row 57 shrinks to the quantised lake alone.

## What to establish and do

1. Read the audit's sheen section and the current `terrain_ice_sheen.rs` and `terrain_ice.rs`: how the 3-band draw
   is organised today, and what the renderer offers for a rotated elliptical radial gradient with stops (check Rune's
   gradient API and how the radial/linear stop support works here).
2. Try drawing each live ice cell's sheen as the 9-stop gradient clipped to the cell's mask (or the closest
   supported form), keeping the three-band draw as the fallback if the exact form cannot be expressed. Measure the op
   and point budget of one sheet before and after.
3. Capture an ice scene at exactly 1280×720 before and after (a temporary one-dab scene if no snap state shows an
   unbridged ice sheet — the ice-rim lane used one and reverted it; say which), crop a cell and judge at 1× whether
   the 8 px steps are gone.
4. **Land it only if** the gradient reads correctly at 1× (no seams, no clipped corners, stops in the right order), the
   budget stays within the terrain's caps, and the tests pass. Otherwise keep the banded sheen and record the reason
   with the numbers (ops, unsupported API, cost).
5. If it lands: pin the gradient's stops/axes in a test and update row 57 in both tables (sheen now gradient; lake
   quantisation remains). Counts script-checked.

## Proof

- Budget before/after, the gradient description actually used, before/after crops at 1×, tests, and the row.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-ice-sheen-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/battle/terrain_ice_sheen.rs`, `src/battle/terrain_ice.rs`, their test module, `PARITY.md`
  row 57. Do **not** touch the water modules, `src/ui/**`, `src/editor/**` or `tools/geom/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`. Captures with
  `--snap <path>` as a value, downscaled to 1280×720 before judging.

## Report

`docs/reports/2026-12-15-ice-sheen-gradient.md`: what was attempted, budgets, crop verdict, what landed or the
reason it stayed banded, tests and the row.
