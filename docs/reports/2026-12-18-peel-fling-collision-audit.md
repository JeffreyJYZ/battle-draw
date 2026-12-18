# Peel fling collision/tick exact audit (read-only)

Base `d7027ff` (HEAD `6462324` only adds docs); no production/test/data/PARITY touched. Bundle `c3` not in repo; citations below are the recipe report's pinned extraction, to be re-checked if the bundle is available.

## 1. Bundle semantics (module 1076 `c3:125-278`, caller `E` `c3:46-99`)
- Pool capacity `1024`; fields `x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped`.
- `add` (`:208-226`): slot from free list else `high++` if `<1024`, else `-1`; resets `vx/vy/cool/afloat`, `angle = ((0.618034*dropped++) % 1)*TAU`, `alive=1`, `count++`.
- `fling` (`:248-250`): `vx += e*o; vy += n*o` (additive).
- `step(dt,t,e,n)` (`:251-277`): dry damp `max(0,1-4*dt)` (0.933 at dt=1/30); afloat damp `max(0,1-12*dt)` (0.8); spin `angle += (hypot(vx,vy)/170)*12*dt`; clamp to `[r,t-r]`/`[r,e-r]`; if solid at new pos zero velocity; stop below speed 5 (squared <25).
- `E` (`:46-99`): step all peels, then per alive peel: skip if `afloat` or `cool>0`; query units within `6 + unit.radius*1` (recipe says `l.a=6`, `y=1`; verify against bundle); kick peel via `kick` (`vx/vy = 170 cos/sin` of reversed dir + `0.6*rng.signed()`), set `cool=0.6`; stun unit `0.9` via `T`; break after first hit per peel. Unit selection order as in bundle iteration; dead/submerged/airborne gates apply.
- Afloat transition (`:54-65`): water depth `>= m.d` (production `DEEP_LEVEL=0.75`) and not frozen -> `afloat=1`, splash puff + sound on entry; leaving water -> `afloat=0`. Afloat is sim state; snapshot must persist it.
- `writePeels` (`c3:26945-26963`): extrapolate `x+vx*H*e`, `y+vy*H*e` (`H` frame fraction); angle normalized mod 2pi; push 16x16, shape Peel, color white, `extra = angle + (afloat?20:0)`. No fade/alpha/life; peels persist until erased by blast radius or level clear.

## 2. Production wiring (current lines on `d7027ff`)
- `src/sim/mod.rs:45` `pub mod hat_pool;` -> add `pub mod peel_pool;` (and tests line ~197).
- `src/sim/world.rs:52` `pub hats` -> add `pub peels`; init at `:118`.
- `src/sim/explosion.rs:194-200`: after unit loop, before `chain_arm` (`:199`), add `peel_pool::fling_all(w, center, b.radius)` equivalent to bundle `j`: reach `radius*1.2`, speed 420, normalize (random angle if dist<0.001), `fling(o,l,h,420*(1-d/c))`; no RNG except zero-distance fallback.
- Collision pickup: run in `terrain_hazards::apply` after `apply_solids` (`:186`) and before/with `peel::apply` (`:187`), i.e. after unit movement and before terrain peel afloat. Exact insertion point: `src/sim/terrain_hazards.rs:185-192` (`apply`), call `super::peel_pool::apply(w)` between `apply_solids` and `peel::apply`.
- `src/sim/terrain_peel.rs`: remains terrain Banana float; do not conflate.
- `src/sim/snapshot.rs:147` add `pub peels: Vec<SnapPeel>` after hats; `src/sim/snapshot_rebuild.rs:160-174` add rebuild loop.
- `src/battle/effects/state.rs:40,72,130`: clone pool like hats.
- Draw: `src/battle/effects/hats.rs` pattern; add `src/battle/effects/peels.rs` writer with extrapolation/angle/afloat extra, call in `draw.rs:55/66` before/after.

## 3. Tests (new module <=200 lines)
- `src/sim/peel_pool_tests.rs`: blast fling within radius*1.2 and velocity vector; zero-distance random fallback; dry damp 0.933 and afloat 0.8; spin formula; clamp/solid stop; collision threshold/kick/stun/cooldown/first-hit break; afloat splash entry/leave; capacity/free reuse; snapshot roundtrip.
- Fail-on-old: compile against `d7027ff` (module absent -> compile fail); new assertions red on old base.
- Golden digest: new pool state/snapshot serialization changes digest; kick uses RNG signed (0.6*rng.signed()) so digest churn. Document expected re-baseline.

## 4. PARITY / capture
- Counts stay 124 rows / 81/36/1/6 and buckets 23/10/4=37 during audit; implementation PR updates row 58/flying props wording and counts later.
- Capture: rebuild before snap, check binary mtime; verify peel arcs, spin, afloat. Coordinator only.

## 5. Factual errors in peel recipe
- Recipe says peel fling operates on separate `t.peels` pool, not terrain Banana bodies: correct. Production needs new peel pool, not Banana velocity.
- Recipe's "terrain stroke paths only needed for peel slice" is misleading: peel fling does not need terrain stroke edits; collision uses existing terrain solids.
- Recipe's collision radius `6 + radius*1` must be verified against bundle `l.a=6`, `y=1`; value likely `6 + unit.radius`, not `6 + unit.radius*0.9`.
- Otherwise citations/counts verified.
