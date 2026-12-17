# Arrow 50% mine arm

Implement the bounded rank-2 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-7.md` on merged main `59ca5be`.

## Bundle behavior

- Report finding: arrow 50% mine arm in `src/sim/projectile_arrow.rs` (same file as PR #159's deep-water splash). Verify exact bundle lines, current arrow/mine collision code, RNG draw semantics, arm timer/state and affected tests in the feasibility-7 report and source before editing; flag any factual error if the report is wrong.
- Use the existing deterministic RNG stream for the 50% chance; do not shift unrelated RNG draws or add new state unless verified bundle requires it. Keep PR #159 deep-water landing Splash/puff behavior unchanged. Rank-3 flame deep-water steam stays deferred.
- If a mine hit branch requires choosing arm vs non-arm behavior, keep unarmed/mine-live behavior exact to bundle.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/arrow-mine-arm` at `59ca5be`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-7.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-7.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-arrow-mine-arm.md`.
- Do not implement rank-3 flame deep-water steam or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix for the arrow/mine 50% arm behavior matching bundle lines/citations, preserving existing arrow landing behavior and unrelated RNG draws.
2. Deterministic tests in existing/new <=200-line test module covering 50% arm true/false branches with fixed RNG and non-mine arrow control; keep existing arrow/mine tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `59ca5be`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed arrow mine-arm rule; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-arrow-mine-arm.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
