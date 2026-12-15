# 2026-12-15 — the guard at the bundle's exact ellipse (0.06, 0.20)

## Why

The blade is now the bundle's own 0.075 half-width (0.97× painted). Row 118's last difference is the guard: our
ellipse is `(0.08, 0.20)`, painted 3.6591 px against the bundle's `sdEllipse(w - vec2(0.1, 0.0), vec2(0.06, 0.2))`
= 3.452 px (1.06×). The blade history says the remaining constants should be tested at the reference's own value
before a 6% enlargement stays recorded: try **`(0.06, 0.20)` exactly** at chip and field.

## What to establish and do

1. Capture the current guard `(0.08, 0.20)` at Ninja chip size and in `kit-field` at 1× as baseline.
2. Try the bundle's `(0.06, 0.20)` (same rotation/centre), capture the same two sizes, and judge at 1×: does the
   dark notch across the blade root still read at chip and field, or does it disappear into the hand?
3. Land `(0.06, 0.20)` if it reads at both; otherwise keep `(0.08, 0.20)` with the crops as reason.
4. Recompute the painted guard width and ratio. **If the guard lands at the bundle's constant, row 118 has no
   remaining divergence — move it to `match` in both tables, and update the summary counts and section-3 buckets with
   the script (rows 124 → match 92, differs 25, buckets accepted divergence 14, by rule 8, deliberate additions 4 =
   26; verify every number).** If the guard stays 1.06×, keep `differs` with the numbers updated.

## Proof

- Four crops (current and `(0.06,0.20)` at chip and field), verdict per size, painted width and ratio, budgets, the
  katana test pin updated to the landed guard, deterministic JSON if geometry changed.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-guard06-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `tools/geom/shapes.ts` (guard ellipse only), `assets/data/unit-geometry.json`,
  `src/visuals/tests/katana.rs`, `PARITY.md` row 118 and any count lines it changes, one test module. Do **not**
  touch the blade, arms, `src/ui/**`, `src/editor/**` or the Dragon files.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`. Captures with
  `--snap <path>` as a value, downscaled to 1280×720 before judging.

## Report

`docs/reports/2026-12-15-katana-guard06.md`: the two guards at both sizes, the verdict, what landed, the ratio, the
budgets, the test and the row/count outcome.
