# 2026-12-14 — the two tests that cannot fail

## Rewrite 1: fps() against an independent literal

`src/ui/stats_tests.rs` `the_frame_metre_smooths_with_the_reference_weight`:

- At rest, asserts `st.fps() ≈ 59.880239520958085` (1e3 / 16.7).
- After `sample_frame(0.020)`, asserts `st.fps() ≈ 59.29439667951379` (1e3 / 16.8665), a constant, not `1e3 / st.frame_ms()`.

Would now fail if: `Stats::fps()` is deleted or corrupted (e.g. returns a constant, uses the wrong divisor, or drops the `max(0.001)` clamp in a way that changes the value).

## Rewrite 2: counters' increment path

`src/sim/stats_lines_tests.rs` `an_infection_increments_only_the_matching_counter` (replaced `the_counters_start_at_zero`):

Drives `plague::infect` (the production increment site for `StatsCounters::infections`) on a Soldier in a fresh `World`, asserts `infections` rose by 1 and `shots` stayed unchanged.

Would now fail if: `plague::infect` stops incrementing `w.stats.infections`, or increments `shots` (or another unrelated counter) instead.

## Gate

`scripts/gate.sh` → /tmp/bd-weak-tests-gate.log, GATE_EXIT=0.

- test result: ok. 1357 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 201.03s
- test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 104.18s
- test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s