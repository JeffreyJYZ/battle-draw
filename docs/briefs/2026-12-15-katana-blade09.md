# 2026-12-15 — can the blade go to 0.09? The last katana ratio

## Why

Row 118's blade is 0.10 half-width, 1.24× the bundle's painted 1.640 px at a Ninja's radius. The original width
experiment tested 0.09 and 0.12 but chose 0.10 on field-size crops; the guard experiment afterwards showed **chip
size** can decide what field crops cannot (the reference guard read at chip where the enlarged one looked safe). The
blade's 0.09 was dismissed at field scale only, so the 1.24× is the last katana ratio that has not been tested at both
sizes.

## What to establish and do

1. Capture the current 0.10 blade at **chip size** (Ninja chip on the Army palette) and in **kit-field** at 1×,
   cropped to the sword, as the baseline.
2. Try 0.09 half-width (the tip wedge base may follow to 0.09 to avoid a new shoulder) and capture the same two
   sizes. Judge at 1×: does the blade still read as a blade with an edge at the chip, or does it become a dark line?
3. Land 0.09 if it reads at both; otherwise keep 0.10 and record the chip crop as the reason. Recompute the painted
   width and the ratio in row 118 (both tables); if 0.09 lands, the painted full width should move from 2.037 toward
   ~1.83 px (ratio ~1.12×).
4. Pin the landed painted width in the katana test. If geometry changes: regenerate the JSON once, prove deterministic
   with a second run, and check Ninja budgets.

## Proof

- Four crops (0.10 and 0.09 at chip and field), a verdict naming what the blade does at each, the new painted width
  and ratio, the budgets and the test.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-blade09-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `tools/geom/shapes.ts` (the blade and tip-wedge constants only), `assets/data/unit-geometry.json`,
  `src/visuals/tests/katana.rs`, `PARITY.md` row 118, and one test module. Do **not** touch the guard, the arms,
  `src/ui/**`, `src/editor/**` or the Dragon files.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`. Captures with
  `--snap <path>` as a value, downscaled to 1280×720 before judging.

## Report

`docs/reports/2026-12-15-katana-blade09.md`: the two widths at both sizes, the verdict, what landed, the budgets,
the test and the row.
