# Peel pool paint/edit integration (read-only)

Base `f1c621c`. Bundle `docs/research/assets/c3e6031.pretty.js`. Follow-up to mapping/population audits.

## Verdict

Paint-time population is feasible without storing strokes: `spawn_terrain` already walks every Banana stroke's points, so add a `PeelPool` pass at the same stroke loop, deriving grid positions from `stroke.points.first()/last()` + `terrain_stamp_radius(Banana, width)` (16 max 8). Persist pool in snapshot/editor via rebuild from strokes. No stroke history needed; terrain Banana bodies remain separate (slip/collision).

## Bundle paint (c3:6991-7015, 9577, 9643)

- `paintPeels(lastX,lastY,destX,destY,radius)` (9577 single click `n,o,n,o,radius`; 9643 move `lastX,lastY,e,n,radius`).
- `paint` grid rows `floor((min(e,o)-r)/34.64)..ceil((max(e,o)+r)/34.64)`, cols `floor((min(t,n)-r)/40)-1..ceil((max(t,n)+r)/40)+1`; pos `(col+0.5*(row&1)+0.3*(2*d(row,col,1)-1))*40`, `(row+0.3*(2*d(row,col,2)-1))*34.64`; add if `dist<=r`, not crowded (alive within 256 sq), predicate (in-bounds, !wall). Single point when `r<20`.
- `paintPeels` sets `afloat=1` for newly added peels with `depthAt>=K.d (0.75)` and not frozen (c3:7007-7013). Deep threshold production `DEEP_LEVEL=0.75` (terrain_mask.rs:34) matches.

## Production paint path

- `spawn::spawn_terrain` (spawn.rs:340-363): iterates `drawing.strokes`, for Banana kind stamps at spacing `terrain_radius*2=32` via `spacing_stamp_points`. Radius `stroke.width.max(8)`. No peel pool.
- `battle_setup::new_normal` (battle_setup.rs:19-20) calls `spawn_terrain` then `rebuild_water`. Add `w.peels.paint_stroke(first,last,radius)` per Banana stroke before rebuild (afloat needs water depth; water rebuilt after, so afloat pass must run after `rebuild_water` or use terrain water cells). Actually paint's afloat check uses `water.depthAt`; production water field built by `rebuild_water`. So: spawn terrains, populate peels (positions only), rebuild water, then run afloat transition on peels. Split into `paint_positions` + `apply_afloat` or call full paint after rebuild_water with stored stroke endpoints. Minimal: store stroke endpoints in a temporary vec during spawn, then after rebuild_water call `peels.paint(lastX,lastY,destX,destY,radius)` which includes afloat. But paint needs live water; keep a `Vec<(Vec2,Vec2,f32)>` of banana strokes in World? Better: add `World::paint_banana_strokes(&mut self, strokes)` called after rebuild_water in battle_setup, iterating strokes again. Or move population into a `World::populate_peels(&mut self, &Drawing)` method.

## Edit recipe (files/functions)

1. New `src/sim/peel_pool.rs` (<=200): struct fields x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped; capacity 1024; methods `new`, `paint(last,dest,radius,pred) -> usize` (grid+single+crowded+add+afloat handled by caller or internal water ref), `erase`, `clear`, `kick`, `fling`, `step`, `apply_afloat(w)`. Mirror hat_pool.rs.
2. `world.rs`: add `pub peels: PeelPool`, init in `World::new`.
3. `battle_setup.rs`: after terrains+rebuild_water, populate peels from both drawings' Banana strokes: `w.peels.paint_bananas(left,right)` or loop strokes calling `w.peels.paint(...)`. Need water depth available (rebuild_water done). Good.
4. `snapshot.rs`/`snapshot_rebuild.rs`: add `SnapPeel` (x,y,vx,vy,angle,cool,afloat) and `Snapshot.peels: Vec<SnapPeel>`; rebuild populates from `w.peels`; restore writes back. Editor snapshot path (`canvas.rs` snap_terrain) doesn't need peels (world rebuild from strokes covers it).
5. `src/battle/effects/state.rs`: clone peels in state (mirror hats).
6. `terrain_hazards.rs`/`terrain_peel.rs`: peel_pool::apply (collision kick + afloat splash) called in hazards apply; keep terrain_peel for terrain Banana bodies OR gate terrain_peel splash to non-pool. Recommendation: pool owns afloat splash; terrain_peel retained for terrain Banana bodies until merge (avoid double splash by having terrain_peel skip Banana stamps that have a pool entry? Simpler: keep both; terrain_peel only splashes terrain bodies, pool splashes pool entries; double possible only if same location, acceptable as documented divergence or gate terrain_peel to stamps without pool). Owner gate.
7. `explosion.rs`: after unit loop, call `peels.fling_all(center, radius*1.2, 420*(1-d/c))` (all peels within reach) — bundle blast fling (c3:11182). No erase on blast (fling only).
8. Erase editor: `canvas`/editor erase path calls `peels.erase(last,dest,radius)`? Editor has no world; but strokes rebuild world on battle start. Editor-level peel erase only matters for preview; defer. Level clear/restart calls `peels.clear()` (dropped persists, high resets).
9. Draw: new `src/battle/effects/peels.rs` (or extend draw.rs) using Peel shape (need add shape variant or reuse existing shape id 49) with extra=angle+(afloat?20:0), extrapolate x+vx*H*e. No Peel shape exists in production (verified grep): add shape variant `Peel` to visuals shape enum OR reuse shader shape 49. Need shader support; if shader lacks shape 49, add. Capture check: 1280x720 downscale, units/PAUSED badge, peel sprites visible at grid positions.

## Afloat splash constants

- `PEEL_SPLASH_SIZE = 0.35` (terrain_consts.rs:23). Sound `Sfx::Splash` at size. Deep threshold 0.75. Avoid double: pool owns afloat splash; terrain_peel retained for terrain bodies.

## Blast erase/clear

- Bundle erase (c3:9666, 7016-7018) is editor eraser `erasePeels`, not blast. Blast (c3:11182) flings all peels within reach*1.2, speed 420*(1-d/c), no erase.
- Clear (c3:7084) `peels.clear()` resets alive/free/high/count; dropped persists.
- Production: explosion.rs no peel handling today; add fling. Clear on level restart: `w.peels.clear()`.

## Tests (<=200-line module peel_pool_tests.rs)

- paint grid spawn count/positions/cap/crowded/dropped angles, erase/clear/free reuse, snapshot roundtrip, blast fling, collision kick/stun thresholds (6+radius, speed gate 20, cool 0.6, stun 0.9), step damp/spin/clamp/solid stop, afloat splash. Fail-on-old against f1c621c. Golden digest/RNG impact: kick uses rng.signed() (0.6*rng.signed()) -> golden churn.

## File ownership/estimates

- peel_pool.rs ~180, peel_pool_tests.rs ~200, world.rs +5, battle_setup.rs +8, snapshot.rs +6, snapshot_rebuild.rs +12, state.rs +3, terrain_hazards +4, terrain_peel +2, explosion.rs +6, draw.rs/peels.rs ~40. Total ~470 across files, each <=200.

## Blockers/owner gates

- Snapshot format change (add peels vec) breaks old snapshots; migration or version bump.
- RNG impact (kick uses rng.signed()) changes golden digest.
- Draw needs shader shape 49 (Peel) support; check visuals shader. If absent, add shape variant.
- Editor preview of peels optional (defer).
- Capacity 1024 vs terrain cell count; overflow silently drops (bundle behavior).

## Factual errors in prior reports

- Population audit base `d3f06f7` vs mapping `f1c621c` (minor).
- Population audit section 4 cited `m.d=1.5` (c3:306) for deep threshold; mapping audit corrected to `K.d=0.75` (c3:6988) and production `DEEP_LEVEL=0.75` (terrain_mask.rs:34). Prior report section 4's `m=1.5?` uncertainty resolved.
- Population audit section 3/7 "terrain stroke paths needed" / "sample each Banana terrain center" misleading; exact mapping needs stroke endpoints but production has them at paint time (spawn_terrain walks strokes), so population at paint time is feasible. Center-sampling is a divergence, not equivalence.
- Collision audit y=0.9 uncertainty corrected to y=1 (c3:90 `u.radius[r]*y`, y=1 line 39).
- Mapping audit's "no concrete deterministic mapping from existing production terrain data" is correct for post-hoc reconstruction, but paint-time population is feasible (this report).

## PARITY row 58 wording

Row 58 counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37. Peel pool population audit should note row 58 "blast-flung peels have no peel velocity/spin state" — after implementation, update to "peel pool motion state (vx/vy/angle/cool/afloat) implemented; blast fling wired".

## Capture plan

- `--snap-state` peel grid scene; capture 2560x1440, downscale 1280x720; verify peel sprites at grid positions, afloat peels show +20 angle offset; PAUSED badge present; no GUI launch (use window capture inactive).

Report path: docs/reports/2026-12-18-peel-pool-paint-integration.md