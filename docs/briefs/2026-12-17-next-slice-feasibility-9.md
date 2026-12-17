# Ninth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #162 on merged main `9a62ab2`.

## Scope

Inspect `docs/reports/2026-12-17-next-slice-feasibility-8.md`, prior feasibility/decomposition reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PRs #149-#162 landed Barrel shot/chain fuses, row 28 iceGrip, flame alight/push/kindle/multi-hit/steam/ice-steam, arrow splash/mine arm. Identify the smallest remaining code-reachable mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Follow-ons named by feasibility-8: arrow end-point `submerged` predicate (reported as needing `v` and `deepWalker` pinned first), and flame grid-cell hit order (reported as needing a grid-tile oracle). Verify whether either has a smaller bounded phase with real consumers.
- Remaining bounded correctness mismatches in existing production systems: row 4 perch redirect, stuck arrow, oil, alight, cosmetic blind marker, away-fire; full `alight` field/arrow kindled path phases; row 11 flock filters; row 28 later phases; row 36 pose channels; row 44 live meat ramp; row 58 Barrel triggers/peels/flying hats; row 75 opacity fade; row 78 bench.
- Newly apparent correctness mismatches anywhere in existing sim/effects/bootstrap state with deterministic tests and few files. Only report work the current code can reach.
- Distinguish correctness fixes from large infrastructure or missing art/render channels. Say plainly if no bounded slice remains.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-9.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no sleep/polling loops.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run a gate or test suite; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line).
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#162.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-9.md` (<=150 lines) with:

1. Short assessment of remaining bounded candidates and any new correctness findings.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `9a62ab2`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
