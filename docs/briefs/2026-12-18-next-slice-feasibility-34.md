# Thirty-fourth recent-slice correctness audit

Read-only audit while full alight is implemented in the same tree (units/projectiles/fire/render files may be mid-edit; do not touch or report transient state there). Base merged main `62aaead` (PR #194) / docs commit `882ef57`. Audit recent slices PRs #191-#194 (flying hats, flinch/duck + eye-close, peel pool) for concrete correctness bugs, performance regressions, determinism risks, resource leaks, or false claims vs bundle, so any defect can be fixed in follow-up.

## Scope

- Inspect `docs/reports/2026-12-18-flying-hats.md`, `docs/reports/2026-12-18-flinch-duck.md`, `docs/reports/2026-12-18-duck-eye-close.md`, `docs/reports/2026-12-18-peel-pool.md`, their source changes (`src/sim/hat_pool.rs`, `src/battle/effects/hats.rs`, `src/sim/peel_pool*.rs`, `src/battle/effects/peels.rs`, `src/visuals/eye_close.rs`, `src/visuals/draw.rs`, `src/sim/explosion.rs`, `src/sim/terrain_hazards.rs`, `src/sim/battle_setup.rs`, snapshots/state) and bundle `docs/research/assets/c3e6031.pretty.js` direct `read` line ranges where behavior must be checked.
- Look specifically for: wrong RNG draw order/branching (hat spawn vs hat_chance, peel kick), wrong pool indexing/ring order/alive/free semantics, missing/incorrect afloat or splash double emission, collision radius/stun/elevation gates, draw math/extrapolation/angle/unit/colour mismatches, snapshot rebuild omissions or stale state, effect clone/perf hot loops over capacity, dead peels drawn or live peels skipped, division by zero/NaN/unwrap panic reachable in gameplay, line-cap/report false claims, PARITY count drift, tests that are tautological or don't prove behavior.
- Verify production files compile paths and actual line numbers on base `62aaead` or untouched files; note full alight may be mid-edit in `unit.rs`/`projectile.rs`/`attack_fire.rs`/`fire.rs`.
- If a concrete defect found, give exact production file/function/line, bundle citation, repro/test idea, severity and bounded fix estimate; rank top 3 findings. If none, say plainly verified specific high-risk areas with evidence. Also flag any factual errors in those recent reports.
- Do not re-report already-recorded accepted divergences (hat quad art, peel quad art/no extrapolation, eye-close daze/hacking/sickly absent, terrain_peel splash) as new bugs unless their implementation contradicts its recorded divergence or causes a real runtime bug.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `62aaead`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-next-slice-feasibility-34.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep`/`find`), `read` for files/bundle ranges, no `python3`, no `sed -n`, no `tail` piping tests, no `|| true`/bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-next-slice-feasibility-34.md` (<=150 lines) with concrete findings first (evidence/citations/fix estimates), then verified clean areas, report factual errors, recommended next action if any. Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch independent calls, chain dependent steps, never yield between them.
