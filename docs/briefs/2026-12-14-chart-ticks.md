# 2026-12-14 — do the chart's time ticks print halves, or round them?

## Why

`docs/reports/2026-12-14-result-pass.md`: the result chart's x axis reads `0s, 3s, 5s, 8s, 10s, 13s`. The spacing
looks uneven — 3, 2, 3, 2, 3 — and the cause is now known:

```rust
// src/ui/chart_scale.rs
let dt = nice_step(peak, TIME_LINES);   // 13 s / 4 lines → a 2.5 s step
// src/ui/chart_scale.rs:58
clock_label(s) => format!("{}s", s.round())   // 2.5→3, 7.5→8, 12.5→13
```

So the *ticks* are even (every 2.5 s) and the *labels* are rounded to whole seconds, which is what makes the
printed spacing look ragged. Whether that matches the reference is the question: `s::nice_step` and
`clock_label` were ported from the bundle, so one of them may have lost a detail.

## The question

Read the bundle's chart code (`c3e6031.pretty.js`, the `gt()`/sample chart section around the tick builder) and
answer: **does the site round tick labels to whole seconds, or print the half-step?**

- If it rounds, our labels are correct and the ragged look is the reference's own — record it and stop.
- If it prints `2.5s`, or uses a different tick count so that steps land on integers, ours diverges: fix
  `chat_label`/the step count to match, whichever is the actual rule.

## Proof

- A test on the label rule with the case that exposed it: a 13-second series must produce the labels the
  bundle produces, whichever way the question resolves — assert the exact strings, not a count.
- If the tick count changes instead, a test that the step divides the peak into equal, integer-labelled steps
  for the lengths the battles actually produce (8–40 s), so `0/3/5/8/10/13` cannot come back.
- A 1× capture of `--snap-state=result` after a rebuild if anything changed, cropped to the axis.

## Rules

- Files you own: `src/ui/chart_scale.rs`, `src/ui/chart.rs` and their tests. Do **not** touch the result card,
  the highlight tiles or `src/ui/chart_hover*`.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before finishing.
- If the answer is "we already match", make **no** code change and say so with the bundle line — a recorded
  non-defect is the deliverable.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-ticks-gate.log`. Report `GATE_EXIT` and every
  `test result:` line. `cargo test` alone is not the gate.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`;
  never wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-chart-ticks.md`: the bundle's rule with its line, our rule with its line, the verdict,
the test, and the crop if anything changed.
