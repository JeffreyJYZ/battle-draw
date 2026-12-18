# Peel fling collision and tick exact audit

Read-only follow-up to `docs/reports/2026-12-18-peel-fling-recipe.md` while flinchAt/duck is implemented in other files. Pin the remaining uncertain pieces of the peel pool slice so an implementation lane can execute without guessing: collision/kick/stun ticks, exact tick ordering, RNG draws, pool integration/draw/snapshot details.

## Required findings

- Exact bundle module 1076 (`c3:125-278`) and caller `E` (`c3:46-99`): quote exact `add`/`step`/`kick`/`fling`/`erase`/`crowded`/`paint` semantics, fields, capacity/free-list behavior, initial golden-ratio angle formula (`0.618034`), `dropped` counter persistence/reset, `alive`/`high`/`free` handling. Verify `kick` signature/arguments (`A`, cool, random), collision radius `l.a + u.radius*y` exact values (`6`, `1`, verify), stun 0.9 mechanism, cooldown, break after first hit per peel, unit selection order, dead/submerged/airborne gates, and exact RNG draw order (`kick` uses `0.6*rng.signed()`? confirm all draws and branch conditions).
- Exact `step(dt,t,e,n)` update formula/damp (`4*dt`, `12*dt`), spin `(hypot/170)*12*dt`, position clamp to terrain bounds, solid collision behavior (does it zero velocity and keep position? which world API), speed stop threshold (<5 squared <25), whether `step` runs every tick, and where in the bundle tick order `E` runs relative to unit movement, projectiles, terrain hazards, explosions. Map to production tick order in `src/sim/battle.rs`/`terrain_hazards.rs`/`projectile_step.rs`; state exact insertion point.
- Afloat transition (`c3:54-65`): water depth threshold/frozen check, splash puff/sound identity, leaving water reset; relation to production `WaterField`/`terrain_peel.rs`/ice field; avoid conflating terrain Banana bodies. Is `afloat` persisted in snapshot?
- Draw `writePeels` (`c3:26945-26963`): exact extrapolation/angle normalization, Peel art lookup in production (`battle/effects/...` existing peel draw? `body`/terrain peel layer?), how existing terrain peels are drawn today and whether pool peels can reuse art/shape; afloat extra angle 20 effect; capture needs.
- Production wiring details and file/line ownership: new `src/sim/peel_pool.rs` (~lines), `world.rs` field/init, `explosion.rs` fling call placement relative to `chain_arm`, collision call in tick, snapshot fields (`SnapPeel` + rebuild; restore direction if exists), `battle/effects/state.rs`/`draw.rs` or new writer, editor snapshot paths. Verify current line numbers on merged base `d7027ff`.
- Tests (new <=200-line module): blast fling reach/velocity vector, zero-distance fallback RNG, dry/afloat damp, spin, clamp/solid stop, collision kick/stun/cooldown/first-hit break, afloat splash entry/leave, pool capacity/free reuse, snapshot roundtrip; exact fail-on-old plan compiling against `d7027ff` (new module absent -> compile fail or assertion fail), existing tests/golden digest impact (does fling/collision consume RNG in deterministic scenarios? measure expectation).
- PARITY rows/wording (124 rows, 81/36/1/6, buckets 23/10/4 = 37), estimate, blockers/owner gates, capture plan. Flag any factual error in peel recipe/decomposition.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. FlinchAt/duck may be mid-edit in other files; do not touch or report transient state there; base assessment on committed main `d7027ff` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-peel-fling-collision-audit.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-peel-fling-collision-audit.md` (<=150 lines) with exact bundle citations, formulas, production edit recipe with current lines, tests/fail-on-old/golden/capture plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
