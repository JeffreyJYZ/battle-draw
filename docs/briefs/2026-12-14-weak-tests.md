# 2026-12-14 — the two tests that cannot fail

## Why

The test audit found three weak tests and the coordinator dissolved one of them: `demo_stats_tests.rs:37` already
renders a frame, reads `rt.instances.len()` and compares it with the printed `draw` figure, so the stats test is a
formatting companion rather than a tautology. The other two are real:

- `src/ui/stats_tests.rs:64-71` asserts `fps() == 1e3 / frame_ms()`, which is the definition of `fps()`. A wrong
  `fps()` cannot fail that assertion.
- `src/sim/stats_lines_tests.rs:23-31` asserts a derived `Default` is all zeros. That tests the derive, not the
  counters' behaviour.

Both are green ticks that assert nothing, and this session's evidence rests on tests meaning what they say.

## What to change

1. **`fps()` against an independent number.** After `sample_frame(0.020)` the smoothed frame time is the known
   `want`; assert `fps()` equals a literal computed from `want` (`1e3 / want` written as a constant with a stated
   tolerance), not recomputed from the state. At rest, assert the literal frame rate the reference names.
2. **the counters' increment path.** Replace (or extend) the zero-default test with one that drives a real event
   through the production path — the same path the sim uses to count — and asserts the matching counter moved by
   the expected amount while an unrelated counter did not. Read `StatsCounters`' consumers first so the test
   drives the actual increment, not a hand-set field.

Keep both tests small and in their existing modules. Do **not** change the production behaviour to make a test
easier; if the production path cannot be driven from a unit test, say exactly why in the report and test the
closest public function.

## Proof

- Both rewritten tests, with the independent expected value visible in the source.
- A sentence per test naming the production function whose deletion or corruption would now make it fail.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-weak-tests-gate.log`; report `GATE_EXIT` and every
  `test result:` line. The suite count should rise by one if the counters test is added rather than replacing.

## Rules

- Files you own: `src/ui/stats_tests.rs`, `src/sim/stats_lines_tests.rs`, and their brief/report. Nothing else —
  no `src/ui/**` production code, no `src/sim/**` production code.
- `cargo fmt` then `cargo fmt --check`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-weak-tests.md`: the two rewrites, what each would now catch, and the gate output.
