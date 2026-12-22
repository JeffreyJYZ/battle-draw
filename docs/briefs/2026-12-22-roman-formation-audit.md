# Roman formation audit (read-only)

User reports Romans "dont line up in a formation like the official game". Audit current branch `fix/perfection-pass` (base `273a562`) formation and Roman behavior against the bundle (`docs/research/assets/c3e6031.pretty.js`, read directly with `read` tool line ranges; never `sed`/`grep`).

## Required findings

- Identify bundle formation rules (Roman shield wall/testudo/line/cohort spacing/rows/columns, spacing/formationByState/flock laws, Roman-specific defs such as shield block, ranges, spacing extras) and compare production `src/sim/flock.rs`, `ai.rs`, `step_move.rs`, `spawn_place.rs`, `defs*.rs`, formation tables and tests. Quote exact calls/lines.
- Check spawn placement and editor-to-battle spawn order/spacing for Roman units, and whether formation is supposed to be a rectangular line/rows (e.g. spawn grid vs flock separation) and whether the port differs.
- Check whether recent PRs/divergence rows (e.g. row 11 underfoot/low-lying/cohort-huntRange per-team vs per-type or formation arrays) cause the visible mismatch; distinguish acceptable known divergence from actual bug.
- Deliver ranked concrete root causes with file:line, bundle citation, exact expected behavior change, bounded fix estimate, deterministic test/fail-on-old plan against `273a562` (e.g. headless formation snapshot at tick N).

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing reports; write only `docs/reports/2026-12-22-roman-formation-audit.md`.
- No commits, pushes, tags, PRs.
- `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
