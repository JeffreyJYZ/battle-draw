# Second residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #149 on merged main `90ef86c`.

## Scope

Inspect `docs/reports/2026-12-16-next-slice-feasibility.md` (ranked candidates after the now-landed Barrel shot-puncture slice), the current `PARITY.md`, and recent reports. Verify what remains and pick the smallest code-reachable slice that can be implemented and verified without weakening tests, inventing assets, or building unrelated infrastructure.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, PARITY, or any existing report; write only `docs/reports/2026-12-16-next-slice-feasibility-2.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no sleep/polling loops.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or the repo root broadly.
- Read local reference data under `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148/#149.
- State each remaining divergence accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-16-next-slice-feasibility-2.md` (<=150 lines) with:

1. Short re-ranking of still-unlanded candidates from the prior feasibility report and any newly spotted bounded slice.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, and fail-on-old plan.
3. One recommended next slice with file ownership and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation.

Finish with the report path and a concise summary. Do not run a gate or full test suite.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
