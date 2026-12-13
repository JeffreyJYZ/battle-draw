# 2026-12-13 — result chart axis, marks and the team rows

## Why

The result screen now has captures (`docs/research/captures/2026-12-12/result.png`,
`result-hover.png`, `crops/result-teams.png`, `crops/chart-tip.png`) and nobody has checked
them against the reference's chart code. Three things look wrong in the crops and each one
needs to be proven from the bundle before a line changes:

1. **The y gridlines do not look evenly spaced.** In `crops/result-teams.png` the 20 label
   sits at y≈60, 10 at y≈145 and 0 at y≈272, so the 10→0 gap is visibly bigger than the
   20→10 gap. If that is real, the plotted value-to-pixel mapping and the gridline positions
   disagree, which makes every sample's height wrong. Confirm by reading the drawing code
   and printing the computed y for 0, 10, 20 and 30 at 1280x720, and by checking the
   reference's own axis (`c3e6031.pretty.js`, the chart section near `gt()`'s render).
2. **The red series carries marks the blue one does not.** Small hollow squares appear at
   some red vertices (see the marks at the left edge and near x≈1210 in
   `crops/result-teams.png`), and nothing equivalent appears on blue. Find out whether the
   reference draws per-sample markers at all, whether they are circles or squares, and
   whether both series get them. A mark on one series only is a defect; a mark on both that
   we draw as a square instead of a dot is a style mismatch to record.
3. **The team rows are ragged.** `Soldier 14 → 0` and `Sniper 9 → 4` start their counts at
   different x, so the columns do not line up (`crops/result-teams.png`). Check the bundle's
   `report-card` row markup and CSS: if it is a grid or has a fixed-width count column, match
   it; if the reference is ragged too, leave it alone and say so.

Also confirm the endpoint readouts (the `4` and `0` beside the last dots) sit on their
samples, not on the axis, and that the hover readout agrees with the series it reads
(`crops/chart-tip.png` says 9s / Red 9 / Blue 8 — verify against the sampled data for that
scene rather than trusting the picture).

## Files you own

- `src/ui/chart.rs`, `src/ui/chart_hover.rs`, `src/ui/chart_tests.rs`,
  `src/ui/chart_hover_tests.rs`
- `src/ui/result_card.rs`, `src/ui/result_theme.rs`, `src/ui/result_layout_tests.rs`
- If a row-layout module exists for the team rows, that file too.

Nothing else. In particular do not touch `src/audio/**`, `src/demo.rs`, `PARITY.md`, or any
other lane's report.

## Rules

- The bundle is the authority, not our tests. Quote the bundle path and line for every rule
  you implement, and for every divergence you decide to keep.
- Never read a number off a screenshot and call it a defect: prove it from the code that
  computes it, and prefer a test that prints the computed y for 0/10/20/30.
- A test must drive the production function and assert the visible artefact. Recording a
  value and then asserting that value is not a test.
- One writer: you have the tree. Keep it compiling at all times; never start a second gate
  from inside the same run.
- Gate once: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-chart-gate.log 2>&1`
  and report `GATE_EXIT` plus both `test result:` lines. Never pipe the gate through a filter.
- Do not commit, do not push, do not open a PR. Leave the work in the tree and report.
- If a capture is needed, `target/release/battle-draw --snap <path> --settle --snap-state=result`
  with `RUNE_OPEN_INACTIVE=1`, and `--snap-state=result-hover` for the hover state. Never
  launch without that flag.

## Report

Write `docs/reports/2026-12-13-result-chart.md`: for each of the three items, the bundle
evidence, what ours does, whether it changed, and the test or capture that proves it. Name
anything you found that this brief did not mention.
