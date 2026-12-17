# Near-miss morale suppression

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-14.md` on merged main `f25ebd9`.

## Bundle behavior

- Report finding: near-miss morale suppression (`c3:6335-6338`, `B.x` at `c3:11228-11235`). A name-keyed helper plus separate mutating pass applies `0.02` to Ape and `0.01` to Cavalry when a bullet passes within `radius + 10`.
- Verify exact bundle lines, current bullet sweep/post-hit flow, `B.x`/morale API, helper vs mutating pass separation, values and affected tests in feasibility-14 report/source before editing; flag any factual error if the report is wrong.
- Report notes near-miss pass cannot live in `first_hit` (`&World`), no `Morale` field is needed, and wall bound is `t <= 1` not a raycast fraction. Do not add unnecessary state. Keep all landed bullet/arrow/hat/shock/push/stun/block behavior unchanged. Rank-2 wall ricochet Spark (new effect channel/capture) and rank-3 deflect (`wild` field) stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/near-miss-morale-suppression` at `f25ebd9`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-14.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-14.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-near-miss-morale-suppression.md`.
- Do not implement wall ricochet Spark, deflect, full `alight` field, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production implementation of near-miss morale suppression with helper and separate mutating pass per `c3:6335-6338` / `c3:11228-11235`, exact citations, no new state.
2. Deterministic tests in existing/new <=200-line test module covering Ape 0.02 and Cavalry 0.01 suppression on near-miss, outside-radius no-suppression control, and non-listed unit control; keep existing bullet/damage/morale/determinism tests green without relaxing assertions. If the pinned battle truly changes, re-record golden only with dated attribution.
3. Executed fail-on-old proof compiling against `f25ebd9`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed near-miss suppression; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37. Correct stale deferred wording only if verified (e.g., inert `onPunctured` note) without changing counts.
5. Write `docs/reports/2026-12-17-near-miss-morale-suppression.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
