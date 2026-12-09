# Brief: the result report must reconcile with the battle

## Goal

The result card shows numbers. Prove each one is the battle's own, not a plausible-looking computation.

## Checks

- Units standing at the end: the chart's last point for each team equals that team's surviving count, and the peak equals its starting count.
- Per-unit rows: `start -> end` sums to the team total on both sides, and the initial counts equal what was drawn.
- `Victory in N seconds`: `N` equals the result tick divided by 60, to the displayed precision.
- Winner and band: the banner, the card heading and the `WINNER` chip agree, and a draw or a wipe shows what the app intends rather than a blank.
- MVP, first blood, bloodiest moment, deadliest: each is derived from the kill log, so re-derive it independently from the recorded kills and compare.
- Empty and degenerate battles: one unit each, no deaths, a battle with zero units on one side, and a very long battle.

## Constraints

- Use real battles through the simulation, not hand-built reports.
- Fix a wrong number at its source. Do not change the design of the card; report a design question instead.
- Files: new test files only, `src/ui/result_reconcile_tests.rs` plus any `src/ui/result_reconcile_*` you need, wired from `src/ui/mod.rs`, which you own. Do not edit `src/ui/mod.rs` beyond the one `mod` line, and never touch `src/sim/`, `src/run.rs`, `src/dev/`, `src/audio/`, `src/main.rs`.

## Report

Every check, any number that disagreed with the battle and why, the fix, and final counts.