# Fifteenth residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice after PR #171 on merged main `f0d44a2`.

## Scope

Inspect `docs/reports/2026-12-17-next-slice-feasibility-14.md`, prior feasibility/decomposition reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PRs #163-#171 landed Roman block 0.65, arrow block Sfx::Block, arrow life-end submerged, bullet swept submerged skip, bullet hit push/stun, bullet frozen-aquatic skip, direct-hit morale shock, bullet hat knock, and near-miss morale suppression. Identify the smallest remaining code-reachable bug/mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Known follow-ons from feasibility-14: wall ricochet Spark (needs new effect channel and capture, maybe decomposable), Dragon/Giant deflect (needs `wild` field on 57 Projectile literals, maybe mechanical), `flinchAt`/duck render consumer, `onPunctured` inert behavior. Verify exact current state and whether any is a bounded phase with a compileable fail-on-old test.
- Remaining bounded simulation/data/audio/motion/effect correctness mismatches: audit other projectile/material interactions, unit stats/flock/formation state, terrain/water/ice/oil, explosions, audio routing, effect lifetimes, and bundle branches not yet compared. Check inputs/rules leaks or dead state with real consumers.
- Bounded field-pass/silhouette items only if code-testable without new art or GUI/capture.
- Remaining accepted divergence rows (4, 11, 28, 36, 44, 58, 75, 78, etc.). Distinguish correctness fixes from large infrastructure or missing art/render channels. Say plainly if no bounded slice remains; if none, name the cheapest next larger phase with concrete files/tests and why it is not bounded.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, or any existing report; write only `docs/reports/2026-12-17-next-slice-feasibility-15.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run a gate or test suite; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#171.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-17-next-slice-feasibility-15.md` (<=150 lines) with:

1. Short assessment of remaining bounded candidates and any new correctness findings.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `f0d44a2`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
