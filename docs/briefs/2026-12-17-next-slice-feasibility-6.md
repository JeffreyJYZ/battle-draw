# Sixth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #155 on merged main `676f227`.

## Scope

Inspect `docs/reports/2026-12-17-next-slice-feasibility-5.md`, prior feasibility/decomposition reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PR #152-#155 landed flame alight damage halving, push predicate, kindle arm, hp liveness guard and unscaled push vector. Identify the smallest remaining code-reachable mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Row 4 flame cell-query padding noted as a brief omission in the decomposition report: inspect current production cell/query logic and whether a bounded bundle mismatch exists.
- Remaining row 4 pieces (perch redirect, stuck arrow, oil, alight, cosmetic blind marker, away-fire) and any newly apparent bounded flame/projectile/motion/data semantics.
- Deferred full `alight` field + arrow kindled path (reported as a 31-literal, ~19-file rewrite): check whether any smaller phase has real consumers.
- Other accepted divergence rows (11, 28, 36, 44, 58, 75, 78, etc.): only report bounded candidates with existing production consumers; distinguish correctness fixes from large infrastructure (peels, flying hats, Barrel full trigger set, Giant blind face geometry/render, etc.).

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-6.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no sleep/polling loops.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#155.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-6.md` (<=150 lines) with:

1. Short assessment of row 4 flame cell-query padding, deferred alight phase candidates, and any other bounded candidates found.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `676f227`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary. Do not run a gate or full test suite.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
