# 2026-12-15 — pin the pond shock's cell-count magnitude, and correct row 86

## Why

The pond-shock audit found the substitute path live and the formula matching (`explosion.rs:73-75` rounds and
clamps `min(40, max(6, round(cells/24)))`, `audio/tests/shock_emit.rs` drives the real projectile step) but recorded
that **no test pins the magnitude itself** — the emit test reads the size back from the ring. It also corrected three
claims in row 86's text and found one divergence worth stating: with two or more ponds the port uses the union water
field's cell count where the bundle shocks one pond per chain at that pond's own cells.

## What to do

1. **A test that pins the magnitude from the cell count.** Unit-level on the production formula or a driven
   emission: for several cell counts, assert the emitted shock's magnitude equals `min(40, max(6, round(cells/24)))`
   — include a value that hits the 6 floor, one in the middle, one above the cap (and a rounding boundary, e.g. a
   count whose division lands at .5). Read the value from the production ring/shock, not from a copy of the formula.
2. **Correct row 86** in both tables with the audit's proposed text (section 4 of
   `docs/reports/2026-12-15-pond-shock-audit.md`), adjusting the last clause since the magnitude test now exists; fix
   note 159 ("round/clamp magnitude over the union water field") and note 217 (the substitute does fire). Say plainly
   that two or more ponds inflate the count toward 40.

## Proof

- The magnitude test failing if the floor, cap or rounding in `explosion.rs` moves.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-shock-mag-gate.log`;
  report `GATE_EXIT` and every `test result:` line. Counts unchanged; script-check if a status moves.

## Rules

- Files you own: `src/sim/explosion.rs` only if the formula needs extracting to be testable (no behaviour change),
  `audio/tests/shock_emit.rs` or a new test module, `PARITY.md`. Do **not** touch `src/ui/**`, `src/editor/**`,
  `src/visuals/**` or the water drawing modules.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-pond-shock-test.md`: the test's cases and expected numbers, what would have failed before,
and the corrected rows.
