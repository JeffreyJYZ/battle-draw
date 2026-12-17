# Hit and ricochet preset gain folds

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-17.md` on PR #173 head `6cca0aa` (base merged main `d290ee7`).

## Bundle behavior

- Report finding: after PR #173 folded `Bounce` gain, two `Preset::Hit` direct arms remain at gain 1 in `src/audio/route.rs:162`, against bundle `c3:7455-7462`.
- For `Who::NONE`: `BulletHit` gain is `min(1.3, 0.6 + 0.4*n)` and `Ricochet` gain is `min(1, n + 0.2)`. Emitter sizes already match `n`. Use existing `plays_with` helper for both arms.
- Verify exact bundle lines, current route arms/helper, Who gating, emitter size conventions, and affected tests in feasibility-17 report/source before editing; flag any factual error if the report is wrong.
- Keep PR #173 Bounce fold and all other events/Who paths unchanged. Rank-2 Steam gain, rank-3 HatOff gain/delay, wall Spark, deflect stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch `fix/hit-presets-gain-fold` is created from merged #173 base when ready; current source is PR #173 head `6cca0aa`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-17.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; `route.rs` is already 227 lines at HEAD, so avoid growing it if possible and record exact minimal lines or unavoidable growth; do not refactor unrelated routing.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-17.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-17-hit-presets-gain-fold.md`.
- Do not implement Steam gain, HatOff delay, Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix applying both `Who::NONE` gain folds (`BulletHit` `min(1.3, 0.6+0.4*n)`, `Ricochet` `min(1, n+0.2)`) via existing `plays_with` helper with exact citations; correct misleading `emit_ranged.rs` comment if verified.
2. Deterministic route tests in existing/new <=200-line test module covering both gain folds at representative `n` values (`0`, fractional, cap) and unaffected event/Who controls; keep existing audio route/coverage/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `6cca0aa`: temporarily restore old gain-1 arms, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record these landed gain folds; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-hit-presets-gain-fold.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap note for `route.rs`, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
