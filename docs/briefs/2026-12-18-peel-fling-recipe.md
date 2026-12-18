# Peel fling exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-flying-props-decomposition.md` section 2/3. Pin the exact bundle formulas and production edit recipe for the peel fling half of the shared flying-props pool, so the coordinator can dispatch it after the flying-hats slice if bounded.

## Required findings

- Verify exact bundle code: blast-flung peels `c3:11182` and module 1075 `j` `:102-118` (reach `radius*1.2`, speed 420, `fling(o,l,h,_*(1-d/c))`), pool `:145-278` capacity 1024 (`:162`,`:212`), `add/step/slot/clear` semantics, damp dry `max(0,1-4*dt)=0.933` / afloat `max(0,1-12*dt)=0.8`, spin `hypot/170*12*dt` (`:267-268`). Quote exact spawn coordinates/angle/velocity, which terrain/banana entities are flung, chain/explosion call sites, collision/pickup/landing/removal behavior, draw pass (`writePeels` or equivalent) coordinates/rotation/scale/fade/shadow, and how afloat vs dry differs.
- Exact current production paths: `sim/explosion.rs::explode`/`chain_arm`, `sim/terrain_peel.rs`, `sim/terrain.rs` banana body state, `sim/terrain_hazards.rs`/tick ordering, new pool extension from flying hats (if hat pool landed or committed main lacks it, state expected interface without touching transient files), `sim/world.rs`, `sim/snapshot_rebuild.rs`, `battle/effects/{draw,headgear/peel art}.rs`, `sim/snapshot_rebuild`, editor paths. Verify all line numbers; reuse existing pool/infra where exact; do not invent art.
- Does peel fling need new sim body velocity/spin state or can it reuse the hat pool structure with per-prop physics? State minimal bounded slice or full slice size honestly (~lines/files), whether it can split into disjoint lanes, snapshot/editor reconciliation, RNG draw order/determinism/golden digest impact.
- Exact tests (new <=200-line module): blast flings peels up to radius*1.2 with expected spawn list/velocity/spin, damp afloat/dry, step/landing/life/fade; fail-on-old compiles against current merged base `ec61a99` (or note expected base) and reds on new assertions; existing tests/golden affected.
- PARITY rows affected (wording only; counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37), risks/blockers/owner gates, capture need. Flag any factual error in flying-props decomposition report or assumptions.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Flying-hats work may be mid-edit in other files; do not touch or report transient state there; base assessment on committed main `ec61a99` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-peel-fling-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-peel-fling-recipe.md` (<=150 lines) with exact bundle citations, formulas, production file/function edits, constants, tests/fail-on-old/golden/capture plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
