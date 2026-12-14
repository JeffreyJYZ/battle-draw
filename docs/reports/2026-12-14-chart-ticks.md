# 2026-12-14 — chart time ticks: round or print the half-step?

Bundle rule: `docs/research/assets/c3e6031.pretty.js:8947-8952`, `ct(s)`:
`if (s < 60) return "".concat(Math.round(s), "s");` — tick labels are rounded to whole seconds.

Our rule: `src/ui/chart_scale.rs:58-65`, `clock_label(s)` returns `format!("{}s", s.round())` for `s < 60.0`. Same rounding.

Verdict: ours already matches the bundle. The ragged printed spacing (`0s, 3s, 5s, 8s, 10s, 13s`) is the reference's own: ticks land every 2.5 s (`Rt(13, 6)` at `c3e6031.pretty.js:9980`) and `ct` rounds each to a whole second. No code change.

Proof: `src/ui/chart_tests.rs` test `a_thirteen_second_series_prints_the_bundle_rounded_ticks` asserts the layout's time-tick labels for a 13-second series are exactly `["0s", "3s", "5s", "8s", "10s", "13s"]`.

Gate: GATE_EXIT=0; `test result: ok. 1349 passed; 0 failed; 17 ignored`. No crop (nothing changed).