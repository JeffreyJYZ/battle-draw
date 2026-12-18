# Peel pool population concrete mapping audit (read-only)

Base `f1c621c`. Bundle `docs/research/assets/c3e6031.pretty.js`. Follow-up to `docs/reports/2026-12-18-peel-pool-population-audit.md`.

## Verdict

No concrete deterministic mapping from existing production terrain data. Blocked on missing stroke history. Production Banana terrain cells are a different entity from bundle peel-pool entries; the bundle's `paintPeels` is invoked with live stroke endpoints `(lastX,lastY,e,n,radius)` and generates candidate points via grid formula. Production stores only raster terrain stamps (one `Terrain` per stamp at `stamp_spacing=32`), not stroke segments or peel points. Cannot reconstruct bundle grid exactly. Need capture stroke history at paint time or store peel positions.

## Bundle paint mapping (c3:178-198, 6991-7015)

- `paint(t,e,n,o,r,l)` args: `t=lastX, e=lastY, n=destX, o=destY, r=radius, l=pos predicate`.
- Single point if `r<20`: add at `(n,o)` if not crowded and `l(n,o)`.
- Else grid: `k` (row) in `[floor((min(e,o)-r)/34.64), ceil((max(e,o)+r)/34.64)]`, `v` (col) in `[floor((min(t,n)-r)/40)-1, ceil((max(t,n)+r)/40)+1]`.
- Position `(v+0.5*(k&1)+0.3*(2*d(v,k,1)-1))*40`, `(k+0.3*(2*d(v,k,2)-1))*34.64`. Add if `f(pos,stroke)<=r`, not crowded, `l(pos)` true.
- `crowded`: any alive peel within squared dist < 256 (radius 16).
- `l` predicate (c3:6999-7005): in-bounds and `!walls.isSolidAt`.
- `paintPeels` (c3:6991-7015) signature `paintPeels(lastX,lastY,destX,destY,radius)` calls `peels.paint(...)` with that predicate. After adds, sets `afloat=1` for newly added peels whose `depthAt>=K.d (0.75)` and not frozen.

Call sites: c3:9577 single click `paintPeels(n,o,n,o,radius)`; c3:9643 stroke move `paintPeels(lastX,lastY,e,n,radius)`. Erase: c3:9666 `erasePeels(t,e,n,o,radius)`; c3:7016-7018 `peels.erase` kills within radius r of segment. Clear: c3:7084 `peels.clear()`.

## Production today

- `TerrainKind::Banana` is a painted terrain body (footprint radius 16) per stamp; `terrain_peel.rs` only handles afloat splash. No peel motion pool, no peel positions, no stroke segments.
- Editor strokes store `points: Vec<Vec2>` + `width`; `draw_stroke` (canvas.rs:157-215) uses `spawn::spacing_stamp_points` spacing 32, not bundle grid. Production stamps terrain at spacing 32 (terrain_radius*2), not bundle peel grid.
- Snapshot (snapshot_rebuild.rs:114-147) serializes Terrain footprints only; no peel pool field. World (world.rs) has `hats: HatPool` but no peels field.
- Therefore production terrain cells preserve only center pos/kind/radius/afloat, losing stroke endpoints, radius-at-paint, grid phase, crowded dedup state, and peel motion (vx/vy/angle/cool/afloat).

## Deterministic equivalent?

No. Could derive candidate points from cell centers (one peel per Banana terrain stamp) but that changes count/positions vs bundle and is not bundle-exact. Exact parity requires either (a) store peel positions at paint time, or (b) store stroke segments and replay bundle paint at load. Option (b) still needs radius and stroke endpoints; editor has points+width, but map load from snapshot lacks strokes. So minimal acceptable: store PeelPool positions (and motion state) in snapshot/editor, populate at paint time using bundle paint algorithm. Keep terrain Banana body for slip/collision separate or merge later.

## Untouched questions verified

- Deep water threshold: bundle water module `d=0.75` (c3:11955), production `DEEP_LEVEL=0.75` (terrain_mask.rs:34). Prior report's "m.d=1.5" (c3:306) is a different module's const (terrain collision waterPace?); production mapping is correct. Factual error in prior report section 4.
- Draw Peel shape art path: production has no peel-pool draw; only terrain Banana stamp drawn as terrain. Need implement `peels` draw in battle effects reusing Peel shape (c3 shader shape 49) with v_extra angle+20 if afloat.
- Blast erase c3:6992-7017 is editor eraser (`erasePeels`), not blast. Blast at c3:11182 calls fling (Object(k.a)) on all peels within reach, speed 420*(1-d/c), not erase. Production explosion.rs has no peel handling today.
- Level clear c3:7084 calls `peels.clear()` (resets alive/free/high/count; dropped persists).
- Pool integration with terrain_peel afloat/splash: keep terrain_peel for slip splash; peel pool afloat transition should also splash once. Avoid double splash by either merging or gating terrain_peel splash to non-pool? Since terrain Banana and pool are separate entities, splash only from pool entries that become afloat; terrain_peel splash on terrain body may duplicate. Recommend pool owns afloat splash, terrain_peel retained for terrain Banana bodies until merge.

## Blockers / factual errors in reports

- Prior report section 3/7 said "terrain stroke paths needed" and "minimal approach sample each Banana terrain's center as one peel" — misleading; exact mapping impossible without stroke history; center-sampling is a deliberate divergence, not equivalence.
- Prior report section 4 cited `m.d=1.5` for deep threshold — wrong; bundle water deep threshold is 0.75.
- Collision audit y=0.9 uncertainty already corrected to y=1 (c3:90).

## Minimal acceptable design choices (owner-gated)

1. Add `PeelPool` struct (capacity 1024, fields x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped) mirroring hat_pool, with paint/erase/clear/kick/fling/step.
2. Populate at paint time in editor and at map load from stored stroke segments; persist pool in snapshot/editor (serialize positions + motion). If only terrain cells available, fall back to one peel per Banana stamp center (documented divergence).
3. Integrate afloat splash in peel_pool::apply; keep terrain_peel for terrain bodies or merge later.
4. Add blast fling in explosion path (all peels within reach*1.2).
5. Draw via Peel shape shader with v_extra angle+20 when afloat.

Owner gates: exact bundle parity vs accepted center-sampling divergence; snapshot format change; RNG impact (dropped persists across clear).

Report path: docs/reports/2026-12-18-peel-pool-mapping-audit.md