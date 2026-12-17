# Twelfth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #167 on merged main `91e0f36`.

## Scope

Inspect `docs/reports/2026-12-17-next-slice-feasibility-11.md`, prior feasibility/decomposition reports, `docs/reports/2026-12-13-field-pass.md`, `docs/reports/2026-12-13-silhouette-audit.md`, and `docs/reports/2026-12-13-field-pass-2.md`, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PRs #163-#167 landed Roman block 0.65, arrow block Sfx::Block, arrow life-end submerged, bullet swept submerged skip, and bullet hit push/stun. Identify the smallest remaining code-reachable bug/mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Ranked follow-on from feasibility-11: Dragon/Giant deflect arm (report says needs a new projectile field); bullet/arrow deflection, penetration, and sweep behavior against other bundle branches.
- Remaining bounded simulation/data/audio/motion/effect correctness mismatches: audit physics/material interactions, units/flock/formation state, projectile lifetimes/hits, terrain/water/ice/oil, explosions, audio routing, effect lifetimes.
- Bounded visual defects from the correctly named field-pass/silhouette reports (e.g., red team units rendering blue, wall seam ticks, trees gap, arms invisible, Dragon forms, Grenadier bandolier): verify against current source and say which, if any, are code-testable bounded fixes without new art or GUI/capture. Do not cite non-existent reports or ghost lines.
- Remaining accepted divergence rows (4, 11, 28, 36, 44, 58, 75, 78, etc.). Distinguish correctness fixes from large infrastructure or missing art/render channels. Say plainly if no bounded slice remains.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-12.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run a gate or test suite; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#167.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-12.md` (<=150 lines) with:

1. Short assessment of remaining bounded candidates and any new correctness findings.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `91e0f36`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
