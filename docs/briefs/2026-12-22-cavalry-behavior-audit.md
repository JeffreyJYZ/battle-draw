# Cavalry behavior audit (read-only)

User reports Cavalry are "dumb they just stand there dont do nothing". Audit current branch `fix/perfection-pass` (base `273a562`) for Cavalry behavior in production against the bundle (`docs/research/assets/c3e6031.pretty.js`, read directly with the `read` tool line ranges; never `sed`/`grep`).

## Required findings

- Reproduce Cavalry idling/standing with a deterministic headless fixture or existing demo/scene if possible (static inspection plus test ideas; do not modify code or run GUI). Trace Cavalry spawn placement, AI state transitions, target acquisition/flock/formation, movement/step, attack, and any special-Cavalry gates in `src/sim` (ai, step_move, defs, cohort/flock, morale, stance) and bundle equivalents.
- Check whether Cavalry has a speed/turn/charging/cooldown/state bug, missing bundle behavior, spawn placement issue, or formation/cohort gate that leaves it idle. Compare exact constants/conditions from bundle lines with production (`ai.rs`, `step_move.rs`, `flock.rs`, `defs_table.rs`, etc.).
- Check recent regressions from PRs #191-#197 or accepted divergence rows that affect Cavalry.
- Deliver ranked concrete root causes with file:line, bundle citation, exact expected behavior change, bounded fix estimate, deterministic test/fail-on-old plan against `273a562`. If multiple overlapping causes exist, separate them.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing reports; write only `docs/reports/2026-12-22-cavalry-behavior-audit.md`.
- No commits, pushes, tags, PRs.
- `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
