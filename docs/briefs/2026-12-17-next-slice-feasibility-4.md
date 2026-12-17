# Fourth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #151 on merged main `1ab5385`.

## Scope

Inspect `docs/reports/2026-12-17-large-slice-decomposition.md`, prior feasibility reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PR #151 landed row 28 per-definition `iceGrip` phase 1; PR #150 landed Barrel chain-arm jitter; PR #149 landed Barrel shot-puncture fuse. Identify the smallest remaining code-reachable mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- `src/sim/projectile_flame.rs:55-57,83-86` reportedly claims bundle `p.alight` is 0 at spawn and zeroes flame damage; the decomposition report says `c3:1966-1987` sets `p.alight = 1` at `:1986`, `:3661` halves damage after first hit, `:3644-3655` pushes an alight body, arrows get alight from a kindled archer (`:22397`) and consume it (`:28130`). Verify exact current production behavior and whether a bounded correctness slice exists.
- Row 28 later phases mentioned in `docs/reports/2026-12-17-ice-grip-per-def.md` / decomposition report (`c3:6523`, `:23891`).
- Any other remaining accepted divergence that is actually bounded (row 4, 11, 36, 44, 58, 75, 78, etc.). Distinguish correctness fixes from large infrastructure.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-4.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no sleep/polling loops.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148/#149/#150/#151.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-4.md` (<=150 lines) with:

1. Short assessment of the `p.alight` lead and row 28 later phases, plus any other bounded candidates found.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `1ab5385`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary. Do not run a gate or full test suite.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
