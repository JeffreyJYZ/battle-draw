# 2026-12-18: peel fling exact recipe (read-only)

Read-only audit for dispatch after flying-hats. HEAD `ec61a99`; hat-pool work is uncommitted in tree (explosion/world/mod/snapshot/state/hat_pool). No production files touched; this report only.

## 1. Bundle citations

- Blast entry `c3:11180-11182`: `t.mines.count > 0 && mineArm(...)` then `t.peels.count > 0 && k.a(t,e,n,l.radius)` (peel fling `j`), then splat/noise; `j` at module 1075 `:102-118`.
- `j(t,e,n,o)`: reach `c = radius * O`, `O=1.2`; speed `_=420`; for each alive peel with distance `d < c` (note `!(d >= c)`), normalize vector (random angle if `d < 0.001`), call `r.fling(o, l, h, _*(1-d/c))`. No RNG except the zero-distance fallback.
- Pool module 1076 `:125-278`: capacity `l=1024` (`:162`,`:212`); fields x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped; `add/erase/clear/kick/fling/step/crowded/paint`.
- `add` (`:208-226`): slot from free or `high++` if `<1024`, else `-1`; resets vx/vy/cool/afloat, angle from golden ratio `((0.618034*dropped++)%1)*TAU`, alive=1, count++.
- `fling` (`:248-250`): `vx += e*o; vy += n*o` (additive).
- `step(dt,t,e,n)` (`:251-277`): dry damp `max(0,1-4*dt)=0.933`; afloat damp `max(0,1-12*dt)=0.8`; spin `angle += (hypot(vx,vy)/170)*12*dt`; clamp position to `[r, t-r]`/`[r, e-r]`; if solid at new pos, zero velocity; stop below speed 5 (squared <25).
- `E` (`:46-99`): step peels, then for each alive peel query units within `6 + unit.radius*0.9`? Actually `l.a + u.radius*y` with `l.a=6`, `y=1` => `6 + radius`; kick peel via `kick` (vx/vy = 170 cos/sin of reversed dir + 0.6*signed rng, cool=o=0.6? wait kick cool=o param from `kick(o, ..., A, 0.6*rng.signed())` with A=0.6, so cool=0.6); stun unit 0.9 via T; break after first hit per peel. Afloat or cool>0 peels skip pickup.
- Afloat transition (`:54-65`): water depth >= `m.d` and not frozen => afloat=1, splash puff + sound on entry; leaving water sets afloat=0.
- Draw `writePeels` (`:26945-26963`): extrapolate `x+vx*H*e`, `y+vy*H*e` with `H` frame fraction; angle normalized mod 2pi; push 16x16, shape Peel, color white, `extra = angle + (afloat?20:0)`. No fade/alpha/life; peels persist until erased by blast radius or level clear.

## 2. Production state

- `src/sim/world.rs`: add `peels: PeelPool` field + init (hat pattern).
- `src/sim/mod.rs`: register module.
- New `src/sim/peel_pool.rs` mirroring `hat_pool.rs` (capacity 1024, ring) but storing analytic motion (x,y,vx,vy,angle,cool,afloat,alive) and a `step` method with solid predicate + water depth/afloat handling, plus `fling` additive and `kick`.
- `src/sim/explosion.rs::explode`: after unit loop and before/with `chain_arm`, call `peel_pool::fling_all(w, center, b.radius)` equivalent to `j` (iterates pool, flings within radius*1.2). Does not call rng except zero-distance fallback.
- Collision pickup: integrate into terrain hazards tick (or a new `peel_pool::apply`) using bundle E, including afloat entry splash/sound, cooldown, stun 0.9, kick peel, break per peel. Must run in tick ordering; likely after unit movement, before/after terrain_peel.
- `src/sim/terrain_peel.rs`: remains terrain Banana float/splash; peel pool afloat handled in pool apply. Do not conflate.
- `src/sim/snapshot_rebuild.rs`: serialize peels like hats (add SnapPeel + field).
- `src/battle/effects/state.rs`: clone pool into Effects; draw writer in battle effects (new `write_peels` or reuse) using extrapolation/angle/afloat extra.
- Editor: no stroke change needed; peel pool is sim state rebuilt from snapshot; editor may need serialize if editor snapshots world (check).

## 3. Slice size / split

- Full peel slice: ~180-260 lines across 7-9 files (pool ~70, step/collision ~60, explosion call ~5, world/snapshot ~20, effects draw ~30, tests ~120). Larger than hat-only because pool has motion+collision, not spawn records only.
- Can split: Lane A sim pool/step/collision + world; Lane B snapshot/effects draw; Lane C tests. But repo rule: one writer at a time; dispatch sequentially or disjoint files then gate merged tree. No worktree.
- Reuse `Pool<T,N>`? Bundle pool is ring with motion; `battle/effects/pool.rs` is presentation-only. Better new sim pool mirroring hat_pool to match snapshot/draw, not reuse effect Pool.

## 4. Tests (new module <=200 lines)

- `src/sim/peel_pool_tests.rs`: blast flings peels within radius*1.2 with expected velocity vector `_*(1-d/c)`; zero-distance random fallback; dry damp 0.933 and afloat 0.8; spin formula; step clamp/solid stop; collision threshold and kick/stun; afloat splash entry; clear/erase.
- Fail-on-old: compile against `ec61a99` (new module absent -> compile fail or assertion fail); new assertions red on old base. Note current tree has hat pool but peel pool not yet; base for fail-on-old should be `ec61a99` or a peel-less commit.
- Golden digest: new pool state + snapshot serialization changes digest; collision RNG? kick uses rng signed (0.6*rng.signed()) so digest churn. Document expected re-baseline, not silent.

## 5. PARITY / capture

- PARITY counts stay 124 rows / 81/36/1/6 and buckets 23/10/4=37 during audit; implementation PR updates row 58/flying props wording and counts later.
- Capture: rebuild before snap, check binary mtime; verify peel arcs, spin, afloat sink/bob? Bundle draw has no fade; capture should show spinning peels and kick slip. Coordinator only (no agent GUI).
- Risks: tick ordering for collision; deterministic RNG draw order in blast (peel fling no rng except fallback); snapshot/editor reconciliation if editor serializes world; golden digest re-baseline. No owner gate: accepted divergence.

## 6. Factual errors in flying-props decomposition

- Report says "Peel-only is larger because Banana bodies need velocity/spin state" (`docs/reports/...` section 2). Partially wrong: bundle peel fling operates on a separate `t.peels` pool, not terrain Banana bodies; production needs a new peel pool, not velocity on Banana terrain. Corrected above.
- Report's "terrain stroke paths only needed for peel slice" is misleading: peel fling does not need terrain stroke edits; collision uses existing terrain solids.
- Otherwise citations/counts verified.

Report path: `docs/reports/2026-12-18-peel-fling-recipe.md`. Summary: exact bundle formulas pinned; production needs new 1024-capacity peel pool with analytic step/collision, not Banana body velocity; ~180-260 lines over 7-9 files; tests and golden re-baseline specified.