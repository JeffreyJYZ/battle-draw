# Arrow deep-water landing Splash and puff

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-7.md` on merged main `91f50df`.

## Bundle behavior

- Report finding: arrow deep-water landing Splash sound + puff is missing around `src/sim/projectile_arrow.rs:94-103`.
- Verify exact bundle lines, current production arrow update logic, sound event and puff/effect spawn semantics in the feasibility-7 report and source before editing; flag any factual error if the report is wrong.
- No RNG, no new state. Keep all other arrow behavior unchanged. Rank-2 arrow 50% mine arm and rank-3 flame deep-water steam remain deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/arrow-water-splash` at `91f50df`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-7.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-7.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-arrow-water-splash.md`.
- Do not implement rank-2 arrow mine arm, rank-3 flame steam, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix for arrow deep-water landing: emit the bundle Splash sound and spawn the puff/effect with exact bundle behavior/citations.
2. Deterministic tests in existing/new <=200-line test module covering deep-water landing Splash/puff and non-deep-water case; keep all existing arrow tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `91f50df`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed arrow splash/puff behavior; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-arrow-water-splash.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
