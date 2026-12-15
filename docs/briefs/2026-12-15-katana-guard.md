# 2026-12-15 — can the katana's guard come down to the reference's 0.4 radii?

## Why

Row 118 was corrected twice: the blade is now 0.10 half-width (1.24× the bundle's painted width) and the guard is
still **5.316 px painted against the bundle's 3.452 px** — a 1.54× divergence, larger than the blade's. The blade
experiment showed that a thinner blade still reads at 1× and at chip size, so the same question is open for the
guard: is 0.52 radii actually needed for legibility, or is it another inherited "enlarged for the size the game is
played" that a chip and a field still hold at the reference width?

## What to establish and do

1. Read the guard's current geometry and painted width (`tools/geom/shapes.ts` and the generated JSON / the pinned
   test), the bundle's `sdEllipse(..., vec2(0.06, 0.2))` guard and its 0.4-radii across, and the hand/rotation it
   sits on.
2. Capture the current guard at **chip size** (palette Army, the Ninja chip) and at **field size** (`kit-field`), 1×,
   cropped, as the baseline.
3. Try the reference guard (0.4 radii across) and one intermediate (0.46) **without changing the blade**; capture both
   at the same two sizes and judge at 1×: does the guard still separate the grip from the blade, or does it disappear
   into the hand at either size? A guard that vanishes is worse than one 1.5× too wide.
4. Land the narrowest guard that still reads at both sizes, or keep the current one and record the failed sizes with
   the crops. Recompute the painted width and update row 118 in both tables with the measured ratio.

## Proof

- The three crops at each size (current, 0.46, 0.40) and a verdict naming what the guard does at each.
- A test pinning the landed guard's painted width so a future change surfaces.
- If geometry changed: regenerate the JSON once, prove deterministic with a second run, and check the Ninja's layer
  and op budgets (`MAX_LAYERS` 15 / `MAX_OPS` 23).
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-guard-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `tools/geom/shapes.ts`, `assets/data/unit-geometry.json`, `src/visuals/tests/katana.rs`, `PARITY.md`
  row 118, and one test module. Do **not** touch the blade's half-width, `src/ui/**`, `src/editor/**` or the Dragon
  files.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`. Captures with
  `--snap <path>` as a value, downscaled to 1280×720 before judging.

## Report

`docs/reports/2026-12-15-katana-guard.md`: the three widths at both sizes, the verdict, what landed, the budgets, the
test and the row.
