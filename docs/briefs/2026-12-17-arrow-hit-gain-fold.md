# ArrowHit preset gain fold

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-18.md` on merged main `fde8993` after the clean merged gate completes.

## Bundle behavior

- Report finding: fold `ArrowHit` gain `min(1, n + 0.3)` at `src/audio/route.rs:166` through existing `plays_with` helper.
- Reachable emitters pass `Who::NONE` at sizes 1.0 and 0.5, so dry landings should drop 1.0 to 0.8 at size 0.5. Verify exact bundle lines, current route arm/helper, Who gating, emitter sizes, and affected tests in feasibility-18 report/source before editing; flag any factual error if the report is wrong.
- Preserve Key/Preset/voice behavior and all other audio events/Who paths. Splash small-arm silence, Ui rate jitter, wall Spark and deflect stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch `post-175` at `fde8993`; implementation branch will be created after the merged-main gate finishes.
- Read `docs/reports/2026-12-17-next-slice-feasibility-18.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; `route.rs` is already over 200 lines at HEAD, so avoid growing it if possible and record exact minimal lines or unavoidable growth; do not refactor unrelated routing.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-18.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-17-arrow-hit-gain-fold.md`.
- Do not implement Splash silence, Ui jitter, Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix applying `ArrowHit` gain `min(1, n + 0.3)` via existing `plays_with` helper with exact citation; preserve all unrelated audio/sim behavior.
2. Deterministic route tests in existing/new <=200-line test module covering ArrowHit fold at representative sizes (1.0, 0.5, 0) and unaffected event/Who controls; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `fde8993`: temporarily restore old gain-1 ArrowHit arm, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed fold; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-arrow-hit-gain-fold.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap note for `route.rs`, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
