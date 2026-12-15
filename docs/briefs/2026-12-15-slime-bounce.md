# 2026-12-15 — the slime should not bounce while it walks

## Why

The slime-squash audit disproved row 85's algebra and found the real divergence underneath it:

- The bundle's `sizeY = gt*(1 - 0.5vt)` is **write-only** — two occurrences, never drawn. The drawn y uses
  `ce = 1/ne = 1/(gt*(1 + vt))`, the same inverse pair ours uses. So there is no transcription to fix.
- What differs is our **walking pulse** `1 + 0.12*stride*(0.5 - 0.5cos(2*phase))`: the reference Slime has
  `gait.bounce = 0`. At radius 8.63, mid-walk, ours deforms to `sx/sy = 1.1984 / 0.834446` where the bundle
  draws `1.070 / 0.934579` — `+3.32 / -1.73 px` on drawn half-extents at pulse peak, `+2.93 / -1.96 px` mid-hop.
  Rest, mid-hop and landing with `stride = 0` differ by zero; jelly wobble agrees.

So our slime visibly squashes as it walks and the reference's does not. The recorded "differs from the bundle's
`x*(1+vt)`, `y*(1-0.5vt)` by about 3%" in row 85 and at `:166` / `:218` is wrong about both the formula and the size.

## What to change

1. **Make the slime stop pulsing on stride.** Find where the walking pulse is applied (`effects/squash.rs`,
   `visuals/frame.rs`) and the per-brush `gait.bounce`-style data it reads; set Slime's to the bundle's value (zero)
   so a walking slime keeps only the inverse pair and its jelly wobble. Do not delete the pulse code: other brushes
   that bounce must keep it unchanged.
2. **Correct the record**: row 85 in both tables and the `3%` clause at `PARITY.md:166` and item 7 at `:218`, using
   the audit's numbers (`+3.32 / -1.73 px` peak, `+2.93 / -1.96 px` mid-hop, zero at rest).
3. If the audit's list of brushes with nonzero gait bounce shows any other brush whose bundle value is zero, say so
   in the report; fix only the Slime in this lane.

## Proof

- A test on the production draw path: a Slime's painted shape at two stride phases is identical (no pulse), while a
  bouncing brush's shape still differs between stride phases.
- A 1× capture of a walking slime before and after if any scene shows one (look at `running-battle`, `team-many`,
  `kit-field`); if no scene fields a Slime, say so and add nothing — the test carries the proof.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-slime-gate.log`;
  report `GATE_EXIT` and every `test result:` line. Counts stay 124 rows; script-check if any status changes.

## Rules

- Files you own: `src/effects/squash.rs`, `src/visuals/frame.rs`, the gait/bounce data in `tools/geom/*.ts` if the
  value lives there (regenerate once and prove deterministic if so), `src/visuals/draw.rs` only if the pulse is
  applied there, `PARITY.md`, and one test module. Do **not** touch `src/ui/**`, `src/app_view.rs`, terrain code or
  the ice/water modules.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-15-slime-bounce.md`: where the pulse came from, the per-brush bounce check, the changed value,
the test, the capture verdict, and the corrected rows.
