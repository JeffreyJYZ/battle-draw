# Cavalry mod.rs line cap

Follow-up to `docs/reports/2026-12-22-cavalry-behavior-fix.md` (left unedited). `src/sim/mod.rs` had reached 201 lines after `pub mod cavalry;` was added.

## What was done

The suggested fix (remove the single blank line at line 171) is not rustfmt-stable. That blank line separates two contiguous `mod` groups, and rustfmt's `reorder_modules` sorts within a group: removing it merges the groups and `cargo fmt --check` then demanded an alphabetical reorder of nine modules (`blast_shared_arms_tests`, `determinism_tests`, `robustness_tests`, `roman_shield_block_tests`, `specials_*_tests`, `stats_lines_tests` moved across `behaviour_*` and `hat_pool_tests`). The task forbids unrelated reordering, so the blank line was kept.

Instead, one redundant line was dropped: `#[path = "stats_lines_tests.rs"]` above `mod stats_lines_tests;`. The module name already equals its file name, so the default path resolves to the same `src/sim/stats_lines_tests.rs`. Behaviour is unchanged and no module moved.

## Verification

- `wc -l src/sim/mod.rs` -> `200`
- `cargo fmt --check` -> clean
- `cargo test --lib cavalry` -> 20 passed, 0 failed, raw foreground output

No other file changed, and no commit or push was made.
