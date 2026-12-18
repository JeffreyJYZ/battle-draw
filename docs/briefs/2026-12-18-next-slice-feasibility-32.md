# Thirty-second mismatch and bad-behavior audit

Read-only audit while PR #190 golden-pin fix CI runs. Goal: find concrete remaining code-reachable behavior mismatches or bad behaviors (sim, audio, rendering, UI, records, performance) beyond the already accepted PARITY divergences and recent slices through PR #190, so the coordinator can keep converging after the queued flying-hats slice.

## Scope

Base current branch head `aafbe4b` (PR #190 with re-recorded golden digest `0xe01b76faf95b9ee6`); merged main is `c29ae1b`; flying-hats implementation may be dispatched in other files after merge, so do not touch or report transient state there. Read `PARITY.md`, recent reports (`docs/reports/2026-12-18-*`), prior feasibility reports, production source, and bundle data as needed. Look for:
- Remaining fidelity bugs not captured by accepted-divergence rows (simulation edge cases, material/terrain/water/ice/oil interactions, projectile/unit/effect lifetimes, audio routing/level/gating, rendering/UI state, records/snapshots, performance stutter or allocation hot spots).
- Regressions or gaps introduced by recent PRs #186-#190 (deflect, Spark, ice events, ice voice names).
- User-visible bad behaviors the tests cannot see (stale state, ordering, GUI/logic bugs, missing controls, overflow/underflow, NaNs, out-of-bounds, panics) reachable from actual gameplay/editor paths.
- Concrete bounded slice candidates with exact bundle lines, production files/functions, expected behavior change, tests + fail-on-old plan compiling against `aafbe4b`; or a larger phase decomposition if only that remains.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-32.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach. Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed/queued (flying hats, deflect, Spark, ice bridge/names, peel slip).
- State PARITY counts accurately: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate addition = 37, Open none.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-32.md` (<=150 lines) with:
1. Any new concrete mismatches/bad behaviors found (with evidence/citations and reachability).
2. Ranked next 3 candidate slices or larger phases: exact bundle/code lines, production files/functions, expected behavior change, tests/fail-on-old plan compiling against `aafbe4b`, estimates, risks.
3. One recommended next action with file ownership and proof requirements.
4. Facts/blockers for coordinator; plainly say if no bounded slice remains beyond queued work.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
