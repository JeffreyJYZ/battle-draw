# Peel pool population & lifecycle audit (read-only)

Base `d3f06f7`. Bundle `docs/research/assets/c3e6031.pretty.js` read directly.

## 1. Bundle pool module 1076 (c3:125-278)

- Capacity `l=1024` (line 162); fields x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped (163-176).
- `paint(t,e,n,o,r,l)` (178-198): if `r<20` single add at (n,o) when not crowded and `l(n,o)`; else grid over `v in [floor((min(e,o)-r)/34.64) .. ceil((max(e,o)+r)/34.64)]`, `w in [floor((min(t,n)-r)/40)-1 .. ceil((max(t,n)+r)/40)+1]`, positions `(v+0.5*(k&1)+0.3*(2*d(v,k,1)-1))*40`, `(k+0.3*(2*d(v,k,2)-1))*34.64`, add if not crowded and `l(pos)` and distance `f(...) <= r`.
- `crowded` (199-207): any alive peel within squared dist < 256 (radius 16).
- `add` (208-226): slot = free.pop() else high++ if high<1024 else -1; reset vx/vy/cool/afloat, angle=`((0.618034*dropped++)%1)*2π`, alive=1, count++.
- `erase` (227-235): for each alive peel, if `f(x,y,...) <= r` kill, count--, free.push. Returns killed count.
- `clear` (236-241): alive.fill(0), free cleared, high=0, count=0. NOTE: `dropped` is NOT reset.
- `kick` (242-247): vx=170 cos(a), vy=170 sin(a), a=atan2(-n,-e)+r, cool=o.
- `fling` (248-250): vx += e*o; vy += n*o.
- `step` (251-277): dry damp max(0,1-4dt), afloat damp max(0,1-12dt); clamp x to [r,width-r], y to [r,height-r]; if solid at new pos zero velocity; spin angle += (hypot(vx,vy)/170)*12*dt; stop when squared speed <25.

## 2. Call sites in bundle

- 1075 module (line 33 `l=n(1076)`, `E` at 46-99): per-tick pass. step all peels (49); per alive peel skip if afloat or cool>0 (66); query units radius `l.a + c.h` = 6+1 (71); threshold `w = l.a + u.radius[r]*y` = 6 + radius*1 (90, y=1 line 39); speed gate `h < 20` (89); gates hp<=0, z>0, vz>0, leaping, climb>0, prop/aquatic (75-87); kick with reversed dir + `0.6*rng.signed()` angle jitter, cool=0.6 (93); stun unit 0.9 (122); break after first hit (95). Afloat transition (54-65): depthAt>=m.d and not frozen -> afloat=1, splash puff + sound on entry; leaving -> 0. `m=1.5`? line 306 `m=1.5`; depth threshold `m.d` is deep water; production DEEP_LEVEL=0.75 (verify mapping).
- fling caller `j` (102-118): reach radius*1.2, speed 420, normalize; zero-dist random angle; `fling(o,l,h,420*(1-d/c))`.
- init at line 6794 `dn(this,"peels",new ln.b())`.
- blast fling at 11182 `t.peels.count>0 && fling(t,e,n,l.radius)` (radius*1.2).
- clear at 7084 `this.peels.clear()`.
- erase at 7017 terrain? line 6992-7017 read.
- writePeels at 26945-26963: extrapolate x+vx*H*e, y+vy*H*e; angle mod 2π; push 16x16, shape Peel, color white, extra=angle+(afloat?20:0). No fade.

## 3. Population/lifecycle mapping to production

Production has no peel pool today; `TerrainKind::Banana` is a painted terrain body with `afloat` flag (terrain_peel.rs) and slip pass (terrain_hazards.rs). Bundle peel pool is a separate motion entity spawned by ??? The bundle `paint` is called from terrain stroke painting (brush 26 Banana) during map/level load and editor strokes. Production terrain Banana cells are the painted footprint; bundle peel pool entries are individual peel sprites placed along a stroke via `paint` grid. So mapping: one peel pool entry per grid point accepted by `paint` along a Banana brush stroke, position from grid formula, radius 16 (PEEL_HALF). Blast erase kills peels within radius of blast segment. Level clear clears pool. Capacity 1024 simultaneous; overflow returns -1 (no add). Free list reuses erased slots. `dropped` persists across clear (cumulative angle seed). `high` water mark resets on clear.

Production concrete minimal mapping: reuse existing Terrain Banana footprints? Not 1:1 (bundle has many peels per stroke). Better: add `PeelPool` struct mirroring hat_pool, populated at terrain load/stroke by sampling Banana brush strokes with bundle paint grid, and at map load. Editor snapshot rebuild/restore must serialize peels. Existing terrain_peel.rs stays for afloat splash only (or could be merged). Blast fling in explosion.rs. Collision in terrain_hazards apply between apply_solids and peel::apply.

## 4. Verified constants

- l.a=6, y=1 (lines 39, 71, 90). Collision reach `6 + unit.radius*1`, not *0.9. Kick cool=0.6 (A), stun 0.9 (k line 42). Speed gate 20 (v line 38). Query radius 6+1 (c.h=1). Fling reach radius*1.2, speed 420. Afloat threshold deep water m.d (production 0.75 mapping unverified mapping). Splash size S=0.35. Dry damp 0.933, afloat 0.8 at dt=1/30. Spin (hypot/170)*12*dt. Stop squared<25 (speed<5). Capacity 1024. Crowded radius 16 (squared 256).

## 5. Draw art mapping

Bundle writePeels: extrapolate x+vx*H*e, angle normalized, push 16x16, shape Peel, extra=angle+(afloat?20:0). extra=20 means afloat offset (PEEL_AFLOAT=20) rotates shape 20 rad? In shader v_extra drives PEEL_AFLOAT (20) "over the way it lies" (rotated 20). Production terrain peel drawing? Check src/battle/effects. Existing Peel shape likely in shader. Pool draw can reuse Peel shape with extra offset; afloat adds 20 to angle (not a separate flag). Accepted divergence: pool is motion entities vs terrain Banana static body.

## 6. Production edit list (estimates)

- src/sim/peel_pool.rs new (<=200) struct + tests file.
- src/sim/mod.rs add mod + tests.
- src/sim/world.rs add field + init.
- src/sim/explosion.rs add fling_all call.
- src/sim/terrain_hazards.rs apply insert peel_pool::apply.
- src/sim/snapshot.rs + snapshot_rebuild.rs.
- src/battle/effects/state.rs clone.
- src/battle/effects/peels.rs + draw.rs calls.
- tests/fail-on-old against d3f06f7.

## 7. Blockers

- Population source for peel pool entries from Banana strokes: need terrain stroke sampling (paint grid) at load and editor. Not currently stored as peel positions. Mapping must derive from terrain Banana footprints or stroke history; minimal approach: sample each Banana terrain's center as one peel? Bundle has many per stroke. Need decide. Risk: snapshot/editor reconciliation.
- Golden digest churn due to RNG signed in kick.
- Capacity 1024 vs terrain cell count; overflow silently drops.

## 8. Factual errors in prior reports

- Collision audit's uncertainty about y=0.9: bundle confirms y=1 (line 90 `u.radius[r]*y`, y=1). No 0.9.
- Collision audit said query radius `6 + unit.radius*1` (correct) but questioned; confirmed.
- Peel slip sound report constants (splash 0.35, speed gate 20) verified correct.
- PARITY row 58 says "blast-flung peels have no peel velocity/spin state" correct.
- No other factual errors found in peel recipe beyond noted misleading "terrain stroke paths needed".<|end|><|start|><|start|>assistant to=write<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="path">
docs/reports/2026-12-18-peel-pool-population-audit.md