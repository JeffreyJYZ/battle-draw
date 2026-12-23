# M false-branch Cavalry fixture fix

Addendum to `docs/reports/2026-12-23-m-false-branch.md` (left byte-identical; this report records the follow-up fix).

The coordinator full gate caught one regression: `sim::cavalry::strike_tests::two_cavalry_lines_close_and_trample` panicked at `src/sim/cavalry_strike_tests.rs:197:5` with `no Cavalry left its start position` (2032 passed, 1 failed). The test built two ungrouped targetless Cavalry lines (`cohort = -1`). Under the ported bundle false branch, `m` returns false for ungrouped units and sets `Idle` plus wander, so the fixture no longer closed on the centroid fallback.

Fix (`src/sim/cavalry_strike_tests.rs`): join line 0 to team cohort 0 and line 1 to team cohort 1 (`World::join_cohort`) and assign matching `unit.cohort` values, with a dated comment explaining that hunt intel now feeds `m`. Assertions and the trample/closing thresholds are unchanged. The fixture still exercises two three-unit Cavalry lines closing and landing trample impacts, now through the real cohort path rather than an ungrouped fallback the bundle does not have.

Verification: `cargo test --lib two_cavalry_lines_close_and_trample` -> `1 passed; 0 failed`; `src/sim/cavalry_strike_tests.rs` is 197 lines (`<=200`). The coordinator re-runs the full gate for this branch.
