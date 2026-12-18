# Thirty-third residual closure audit

Read-only audit while PR #194 peel pool is implemented in the same tree (sim/effects files may be mid-edit; do not touch or report transient state there; base assessment on committed main `2c6f1d5` or untouched files). Find the next concrete user-visible mismatch or bad behavior after peel pool that can be dispatched without owner gate, or say plainly none remains.

## Scope

- Read `PARITY.md`, `docs/reports/2026-12-18-full-alight-recipe.md`, `docs/reports/2026-12-18-next-slice-feasibility-31.md`, `docs/reports/2026-12-18-next-slice-feasibility-32.md`, recent reports through PR #193, production source and bundle `docs/research/assets/c3e6031.pretty.js` (direct `read` line ranges) as needed.
- Remaining accepted divergences: rows 4, 11, 28, 36, 44, 58, 75, 78 etc; full alight; WaterShock count (owner-blocked); oil field; any renderer/UI/records/audio/sim regression or bad behavior not yet recorded.
- Specifically evaluate whether full alight can split into a bounded, user-visible first slice without renderer/stuck-arrow (e.g. unit kindled state + flames/water/uproot + arrow ignite behavior, or projectile alight consumers that already exist) versus truly needing 150-250 lines; give exact files/functions/tests/fail-on-old if bounded. Check whether any remaining accepted divergence now has exact bundle recipe and small edit.
- Also scan recent PRs #186-#193 for regressions, panics, determinism/golden risks, performance stutter, stale docs counts, or untested edge paths reachable in gameplay/editor; report any concrete defect even if not a parity row.
- If no bounded slice remains and all remaining items are larger phases or owner-gated, say so plainly and rank cheapest concrete next phase with exact file/line estimates and owner-gate needs.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-33.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files/bundle ranges, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths; use direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- Never launch a GUI app or probe; static/source analysis only. Do not run any gate, test, build, or background shell.
- Verify every candidate against actual production code paths and bundle/reference data (cite file:line). Only propose work the current code can reach; no cosmetic masking, hardcoded outputs, test resets, broad rewrites, or work already landed/queued (peel pool).
- State PARITY counts accurately: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate addition = 37, Open none.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-33.md` (<=150 lines) with:
1. Any new concrete defects/mismatches found with evidence/citations and reachability.
2. Ranked next candidates (or larger phases): exact bundle/code lines, production files/functions, expected user-visible behavior change, tests/fail-on-old compiling against `2c6f1d5`, estimates, risks/owner gates.
3. One recommended next action with file ownership/proof requirements, or plain statement none remains beyond owner gates.
4. Facts/blockers for coordinator; flag factual errors in prior reports.

Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
