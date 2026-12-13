# 2026-12-13 — the gate's warnings should be zero

## Why

Every gate run prints warnings, and nobody reads them any more, which is how a real one hides.
The list from today's run, with the two from this week's own commits already gone:

```
src/ui/palette.rs:177          clippy::int_plus_one (or similar, see the log)
src/ui/result_report.rs:8      unused import `crate::ui::result_copy as copy`
src/sim/charge.rs:40           unused variable `cy`
src/audio/route/layer.rs:21    unused import
src/audio/names.rs:27          (see the log)
src/editor/canvas.rs:113,117   (see the log)
src/editor/count.rs:25         (see the log)
src/audio/mixer/frame.rs:83    (see the log)
src/battle/effects/puffs.rs:115 (see the log)
src/editor/tab_memory_tests.rs:9     unused mut
src/ui/layout_sweep_tests.rs:332     unused mut
src/visuals/tests/slime.rs:117       unused mut
```

`/tmp/bd-errbox-gate.log` and `/tmp/bd-warn2.log` hold the full text with the exact lint names;
read them rather than working from this summary.

## What to do

1. Make the crate build **warning-free** for lib, bin and tests (`cargo build`, `cargo test
   --no-run`, plus the clippy pass the gate runs). Delete dead imports and dead locals, drop
   needless `mut`, and satisfy the clippy lints the honest way rather than with `#[allow]`.
2. **A warning that hides a bug is not a warning to silence.** `charge.rs:40` computes a centre
   and never uses `cy` — check whether the caller meant to use it (a y offset that got dropped)
   before deleting it. Same for any unused-parameter or unreachable-code lint you meet. If one
   turns out to be a real defect, report it and fix the defect, not the warning.
3. `#[allow(...)]` is allowed only where the lint is wrong about correct code, with a one-line
   reason beside it, and each one listed in your report.

## Boundaries

- Do **not** touch `src/ui/palette.rs`, `src/ui/theme.rs`, `src/editor/chrome.rs`,
  `src/editor/history.rs`, `src/demo.rs`, `src/ui/pills.rs` — two lanes own them right now. If a
  warning lives in one of those, list it in your report and leave it.
- No behaviour change: this is a hygiene pass. If a fix would change behaviour, stop and report.

## Proof

- `cargo build 2>warnings.txt` and `cargo test --no-run 2>>warnings.txt` and the clippy command
  the gate uses, each run unpiped into a file, then `rg '^warning' warnings.txt` prints nothing.
  Report the command lines and the empty result.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-warnings-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines.
- Never pipe a test or gate run, never sleep-wait on a background run. No commits, no pushes.

## Report

`docs/reports/2026-12-13-warning-pass.md`: every site and what it was, which ones were real
defects, which lints you suppressed and why, and the proof that the warnings are gone.
