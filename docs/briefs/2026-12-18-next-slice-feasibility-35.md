# Thirty-fifth full-alight and recent-fix correctness audit

Read-only audit while PR #196 CI runs. Base merged main `9c4764a` (PR #195) + PR #196 head `c8fb565` (audit-34 fixes; tree clean). Audit the full-alight slice (PR #195) and audit-34 fixes for concrete correctness bugs, missing exact bundle behavior, determinism/regression risks, or false report claims.

## Scope

- Read `docs/reports/2026-12-18-full-alight.md`, `docs/reports/2026-12-18-audit34-fixes.md`, `docs/reports/2026-12-18-next-slice-feasibility-34.md`, source changes in `src/sim/attack_fire.rs`, `fire.rs`, `water_life.rs`, `projectile.rs`, `projectile_arrow.rs`, `specials_blast.rs`, `unit.rs`, `unit_mk.rs`, `spawn_unit.rs`, `alight_tests.rs`, plus audit fixes in `peel_pool_runtime.rs`, `battle/effects/hats.rs`, `visuals/eye_close.rs`, `peel_pool_integration_tests.rs`.
- Verify against actual bundle `docs/research/assets/c3e6031.pretty.js` with direct `read` line ranges: `c3:1986` alight flags, `c3:22397` Archer copy, `c3:3644-3661` flame hit, `c3:3863` arrow ignite condition/order/seconds, `c3:11062-11083` kindle/`kindled` semantics, `c3:870-884` water reset condition/Giant deep/burning/0.8 Steam puff, `c3:21956-21957` uproot kindled, `c3:119-123` toss args/order, `c3:27166-27170,:27188` hat draw/shadow, `c3:22213` eye stroke.
- Look for concrete bugs: wrong shooter def detection in `attack_fire.rs` (e.g. `def` vs `p` source/target, unit index), arrow ignite gate `l >= 0`/alive/target/owner semantics, whether `fire::kindle` returning false on wet still sets kindled per bundle, Giant deepen condition sign/meaning, steam puff should be 0.8 with exact origin/velocity/scale/sound, `kindled` clearing/reset lifecycle, unit field growth/line caps, missing `SnapProjectile` alight effect on snapshot tests/determinism, report overclaims, test gaps/tautologies.
- Also scan PR #195/#196 diffs for regressions/panics/perf/unwrap and check any remaining earlier accepted divergence rows if a small bounded exact defect exists.
- Report concrete findings ranked by severity with file:line, bundle citation, repro/test, bounded fix estimate; then verified clean areas and factual errors. If no concrete defects, say so plainly with evidence and note remaining accepted/owner-gated items.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base `9c4764a`/`c8fb565`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-35.md`.
- No commits, pushes, tags, PRs.
- `rg` not `grep`/`find`; `read` for files/bundle line ranges; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-35.md` (<=150 lines) with findings first (evidence/citations/fix estimates), verified clean areas, report factual errors, recommended next action. Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
