# Strike animal-call layer random gates

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-19.md` on merged main after PR #176 lands.

## Bundle behavior

- Report finding: the `Strike` arm gates six animal-call layers on event magnitude, but bundle `c3:7560-7619` uses the per-event random draw (`n` mapped to `Math.random()`), while gains use `e`=event size. Fix spans `route.rs:235` and `arms_combat.rs:14-65`.
- Verify exact bundle lines, current `Strike` routing/combat-arm layer pick and gain semantics, per-event random draw availability/order, and affected tests in the feasibility-19 report/source before editing; flag any factual error if the report is wrong.
- Do not duplicate or shift unrelated RNG draws; use existing event draw mapping per verified report. Keep key, preset, rate, gain, all other arms, and landed slices unchanged. WaterShock accepted deviation, wall Spark, deflect and `wild` stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #176 base when ready; current source is PR #176 head `10ba8d8`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-19.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; avoid growing over-cap files if possible and record exact minimal lines or unavoidable growth.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-19.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-strike-random-layer-gates.md`.
- Do not implement WaterShock count change, wall Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix implementing the verified `Strike` random layer gates with exact citations and the existing event draw, preserving `e`=size gains and all other arms.
2. Deterministic tests in existing/new <=200-line test module covering random layer selection across draws and unaffected size/gain/preset/rate controls; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against PR #176 head `10ba8d8`: temporarily restore old magnitude-gated production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed random-gate behavior; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-strike-random-layer-gates.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
