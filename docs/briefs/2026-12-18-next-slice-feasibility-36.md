# Thirty-sixth app-wide bad-behavior audit

Read-only audit while PR #197 water-life fix CI runs. Base merged main `f94895f` (PR #196) + PR #197 head `73d3c92` (water fix, tree clean). Hunt for concrete user-visible bad behaviors, defects, panics, leaks, stale state, or mismatches in areas not deeply audited recently, especially outside simulation parity rows.

## Scope

- Read `docs/reports/2026-12-18-water-life-fix.md`, `docs/reports/2026-12-18-next-slice-feasibility-35.md`, `PARITY.md` accepted divergence list, recent audit reports for gaps, production source/bundle `docs/research/assets/c3e6031.pretty.js` direct `read` line ranges as needed.
- Audit app-wide areas: UI/controls (editor, battle HUD, result card, pause/step/back, team counts, palette), snapshot/rebuild/restore/editor undo-redo paths, records/kills/stats rendering, audio event lifecycle/voice steals/loop stops/stale buffers, input/hit-test coordinates, canvas/window resize, persistence/loading, performance hot loops per frame/tick, panics/out-of-bounds/unwrap/NaN reachable from real interactions, resource leaks, stale timers, race/ordering anomalies.
- Verify PR #197 water fix exactness against `c3:856-884`: burning+kindled quench only burn puff, kindled-clear 0.8 puff, AntHill drown/splash every wet tick independent of burning, giant-deep exception, `HILL_SPLASH_TICKS`/rng order; check whether `water_life_regress_tests` really proves it and fail-on-old evidence is sound (checksum after fmt discrepancy noted).
- Also check remaining accepted divergence rows and owner-gated items; say plainly if only accepted/owner-gated remains. Do not re-report recorded accepted divergences unless implementation contradicts them or causes a runtime bug.
- Give concrete findings ranked by severity, exact file:line and bundle/reference citation, repro/test idea, bounded fix estimate; flag factual errors in prior reports. If no concrete defect found, say so plainly with areas verified/citations.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base `f94895f`/`73d3c92`; do not modify production/tests/data/PARITY/assets/briefs/reports.
- Write only `docs/reports/2026-12-18-next-slice-feasibility-36.md`.
- No commits, pushes, tags, PRs.
- Use `rg` not `grep`/`find`, `read` for files/bundle line ranges, no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-36.md` (<=150 lines) with findings first (evidence/citations/fix estimates), verified areas, report factual errors, recommended next action. Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
