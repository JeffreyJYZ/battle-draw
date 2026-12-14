# 2026-12-14 — the katana's weight, apples to apples, and whether thinner still reads

## Why

`PARITY.md` row 118 was just corrected and still compares unlike things. It now says the bundle's blade is a
"0.075-radii half-width = 0.647 px core" and that ours is "2.35 px painted (3.6×)". But a half-width compared with
a painted full width is not a ratio of the same quantity — after the Snake row was wrong and this row was wrong
once already, the number needs to be recomputed in matched units before it is trusted.

And the divergence's justification is "the reference's sword is sub-pixel at the size the game is played, so the
weight is taken for legibility". That is a testable claim: a slightly thinner blade may still read as a sword at
1280×720, which would shrink a deliberate divergence without losing the thing it was for.

## What to establish

1. **Matched units.** The bundle: `sdSegment(...) - 0.075` with `STEEL` inked 0.05 at `c3e6031.pretty.js:22213`,
   so its blade is a 0.075-radii half-width with a 0.05 inked edge; convert **half-width and full painted width**
   to px at a Ninja's 8.63-unit radius. Ours: the same two quantities from `tools/geom/shapes.ts`, measured from
   the built shape, not from the constant. State both ratios (half-width, and painted width) separately.
2. **Who shares the blade.** List every shape or brush that uses the katana geometry, so a width change does not
   silently alter a second unit.
3. **Does thinner read?** Produce 1× crops of the katana at the current 0.12 half-width and at one thinner value
   (try 0.10 and 0.09), from a debug binary, and judge at 1× — is it still a blade with an edge, or does it turn
   into a line that reads as debris? If an intermediate weight reads, land it; if it does not, keep 0.12 and say
   so with the crops and the measured widths.

## What to change

- If a thinner blade reads: adjust the blade half-width (and the guard only if it must move with it), keep the
  tip wedge, regenerate `assets/data/unit-geometry.json`, keep the layer and op budgets within `MAX_LAYERS` 15 and
  `MAX_OPS` 23, and re-record any entity/hash pin **with attribution** — never relax a pin to make a test pass.
- If nothing changes: no geometry edit at all.
- Either way: rewrite the row 118 measurement as matched units with the exact lines, and leave a test that pins
  the painted half-width, painted full width and the guard width, so a future change surfaces instead of drifting.

## Proof

- The measured widths before and after (half-width and full width, px), the two ratios, and the crops' filenames.
- If geometry changed: a test that the painted widths match the new constants, the budgets checked before and
  after, a 1× capture of a ninja-bearing scene showing the sword, and your own verdict on whether it reads.
- If not: the same crops showing the thinner candidate failing at 1×, with what it looked like.
- `cargo fmt` then `cargo fmt --check` if Rust changed.

## Rules

- Files you own: `tools/geom/shapes.ts`, `tools/geom/layers.ts`, the regenerated `assets/data/unit-geometry.json`,
  `PARITY.md` row 118, the pin files that must be re-recorded, and one test module. Do **not** touch `src/ui/**`,
  the terrain modules, the dragon files, or anything another lane is writing.
- 200-line cap with tests counted. Only one lane writes at a time — you are the writer.
- Captures: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`, path as
  the **value** of `--snap`, one at a time; never `target/release/battle-draw` (it hangs). Write captures under
  `docs/research/captures/2026-12-14/katana-width/`.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-katana-width-gate.log`. Report `GATE_EXIT` and every
  `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-katana-width.md`: matched-unit measurements, the shared-geometry list, the crop verdicts,
what changed or why nothing did, the budgets, the test, and the final row text.
