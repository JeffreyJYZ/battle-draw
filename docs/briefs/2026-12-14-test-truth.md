# 2026-12-14 — tests that cannot fail

## Why

This repository has been bitten twice by the same defect shape, both recorded: a stats test called
`record_drawn(n1)` and then asserted `drawn == n1`, which passes with the production path deleted, and a
"fixed" draw readout passed its test while the capture printed `0` and then a unit count. A test that records the
value it then asserts is not a test; it converts a defect into a green tick, which is worse than no test because it
spends the reader's trust.

Since the whole session's evidence is tests plus captures, the tests themselves are the load-bearing surface. This
lane audits them for the exact ways they can lie.

## What to look for

Read the test modules under `src/**` (including `#[path]`-included `*_tests.rs` and the pin suites) and find tests
matching one of these shapes:

1. **Record-then-assert** — calls the recording function with a value and asserts the same value back.
2. **Constant vs constant** — asserts a constant equals its own literal, or a `const` against a duplicate literal
   in the same file, so changing the behaviour never fails it.
3. **Wrong path** — exercises one function but asserts the output of another (a helper's return, a default, a
   manually-built struct) rather than what the production path produced.
4. **Vacuous** — asserts a `Result` is `Ok`/`is_some()` without checking the value, or loops over an empty
   collection, or asserts a condition the type system already guarantees.
5. **Pin recorded from the same call it guards** — a pin test whose expected values are the machine's own output
   captured in the same process, so it can never drift back to a known-good value (distinguish this from a
   deliberate re-record, which must be attributed in the pin file).

For each candidate, **read the production path** before calling it a defect: some tests look tautological because
they pin an interface or a deliberate re-record. State which production function would have to be deleted or
broken for the test to fail — if the answer is "none", it is a finding.

## Rules

- **Read-only.** One report. No source edits, no `cargo` command of any kind, **no build and no gate** — another
  lane is compiling the same tree and a second cargo process makes both slower and the numbers meaningless. Do
  not run tests to "check" a candidate; reason from the source.
- Do not touch `tools/geom/**`, PARITY, or any file under `src/ui/**`; other lanes own those this hour.
- Report every finding with `file:line`, the mechanism in one sentence, and the smallest rewrite that would make
  it a real test. Rank by how load-bearing the covered behaviour is (stats/HUD/readouts first, then geometry
  pins, then the rest).
- Explicitly list the candidates you examined and **rejected**, with the reason — three findings dissolved for
  over-claiming this week, and a report that only lists hits hides its own error rate.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-test-truth.md`: the ranked findings with proposed rewrites, the rejected candidates with
reasons, and one closing judgement — how many of the suite's tests would still fail if their production path were
deleted, counted by module rather than guessed.
