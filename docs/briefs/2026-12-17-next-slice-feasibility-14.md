# Fourteenth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #170 on merged main `f25ebd9`.

## Scope

Inspect `docs/reports/2026-12-17-next-slice-feasibility-13.md`, prior feasibility/decomposition reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PRs #163-#170 landed Roman block 0.65, arrow block Sfx::Block, arrow life-end submerged, bullet swept submerged skip, bullet hit push/stun, bullet frozen-aquatic skip, direct-hit morale shock, and bullet hat knock. Identify the smallest remaining code-reachable bug/mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Rank-2/3 follow-ons from feasibility-13: near-miss morale suppression (`c3:6335-6338`, `B.x` at `:11228-11235`) and whether its sim half is bounded using existing morale state or needs `suppression`/`flinch_at` fields (port reportedly has no `duck` consumer); Dragon/Giant deflect (reportedly needs `wild` field on 57 Projectile literals).
- Remaining bounded simulation/data/audio/motion/effect correctness mismatches: audit other projectile/material interactions, unit stats/flock/formation state, terrain/water/ice/oil, explosions, audio routing, effect lifetimes, and bundle branches not yet compared. Also check inputs/rules leaks or dead state with real consumers.
- Bounded field-pass/silhouette items only if code-testable without new art or GUI/capture.
- Remaining accepted divergence rows (4, 11, 28, 36, 44, 58, 75, 78, etc.). Distinguish correctness fixes from large infrastructure or missing art/render channels. Say plainly if no bounded slice remains.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-14.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run a gate or test suite; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#170.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-14.md` (<=150 lines) with:

1. Short assessment of remaining bounded candidates and any new correctness findings.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `f25ebd9`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
