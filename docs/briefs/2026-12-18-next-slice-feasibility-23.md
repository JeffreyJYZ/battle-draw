# Twenty-third residual slice feasibility

Read-only feasibility audit for the next bounded mismatch slice while PR #180 CI runs; production tree is PR #180 head `e7bed80`, merged main is `8ade039` before it.

## Scope

Inspect `docs/reports/2026-12-18-next-slice-feasibility-22.md`, prior feasibility/decomposition reports, current `PARITY.md`, recent reports, relevant production source, and local bundle data. PRs #163-#179 and PR #180 landed Roman block 0.65, arrow/bullet/flame/audio/morale/hat/name-row fixes including Boar Ignite gain and Boar/Rat rows. Identify the smallest remaining code-reachable bug/mismatch that can be implemented and verified next without weakening tests, inventing assets, or building unrelated infrastructure.

## Leads to verify (not presumed correct)

- Exhaustive audio inventory: systematically compare the complete bundle sound-name/voice/preset table against `audio/names.rs`, `voice.rs`, `route.rs` and combat arms. Prior passes found rows one or two at a time; list all remaining missing/mismatched rows or state explicitly that none remain.
- Remaining bounded simulation/data/audio/motion/effect correctness mismatches in projectile/material interactions, unit stats/flock/formation, terrain/water/ice/oil, explosions, morale, effect lifetimes, and bundle branches not yet compared.
- Known remaining larger leads: wall ricochet Spark (new effect channel/capture), Dragon/Giant deflect (report previously said `wild` on 63 Projectile literals), `flinchAt`/duck render consumer, full alight field/arrow kindled path, WaterShock accepted deviation (only propose if clearly justified).
- Remaining accepted divergence rows (4, 11, 28, 36, 44, 58, 75, 78, etc.). Distinguish correctness fixes from large infrastructure or missing art/render channels. Say plainly if no bounded slice remains; if none, rank the cheapest larger phase with concrete files/tests.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, or any existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-23.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.
- Verify every candidate against actual production code paths and bundle reference data (cite file:line). Only propose work the current code can reach.
- Do not propose cosmetic-only masking, hardcoded outputs, test resets, broad rewrites, or work already landed in PR #148-#180.
- State divergence counts accurately: PARITY has no "open" bucket; all 37 are accepted buckets (23 accepted divergence / 10 accepted by rule / 4 deliberate addition), with 36 differs and 1 missing rows total.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-23.md` (<=150 lines) with:

1. Short assessment of remaining bounded candidates and any new correctness findings.
2. Ranked next 3 candidate slices: exact bundle lines, exact production files/functions, expected live behavior change, tests needed, fail-on-old plan, and whether fail-on-old compiles against `e7bed80`.
3. One recommended next slice with file ownership, line-cap estimate, and proof requirements.
4. Any blockers or facts the coordinator must know before dispatching implementation; say plainly if no bounded slice remains.

Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
