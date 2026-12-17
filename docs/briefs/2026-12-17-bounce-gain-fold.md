# Bounce sound gain fold

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-16.md` on PR #172 head `3902e63` (base merged main `e1e986b`).

## Bundle behavior

- Report finding: `Event::Bounce` should use gain fold `0.25 + 0.75 * min(1, n)` (`c3:7497-7498`), but `src/audio/route.rs:163` routes `Bounce` through `plays` at gain 1. Existing `plays_with` helper (`route.rs:150-152`) already folds gain for other events.
- Verify exact bundle lines, current `route.rs` arm/helper signature, coin/ring gain fold semantics, false `projectile_expire.rs:16-17` comment claiming the fold happens, and affected tests in feasibility-16 report/source before editing; flag any factual error if the report is wrong.
- Fix is one routing arm plus route test; no new state or behavioral changes to other sounds. Keep grenade bounce emits and all landed slices unchanged. Wall Spark, deflect, `flinchAt`/duck stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch `fix/bounce-gain-fold` will be created from the merged #172 base when ready; current source is PR #172 head `3902e63`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-16.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; `route.rs` is already 225 lines at HEAD, so avoid growing it if possible and record the exact minimal lines or unavoidable growth; do not refactor unrelated routing.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-16.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-bounce-gain-fold.md`.
- Do not implement wall Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix applying the `0.25 + 0.75 * min(1, n)` gain fold for `Event::Bounce` via existing `plays_with` helper with exact citation; correct the false `projectile_expire.rs` comment.
2. Deterministic route tests in existing/new <=200-line test module covering Bounce gain fold at `n = 0`, fractional/1 or verified values and other-event controls; keep existing audio route/coverage/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `3902e63`: temporarily restore old gain-1 route, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed Bounce gain fold; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-bounce-gain-fold.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap note for `route.rs`, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
