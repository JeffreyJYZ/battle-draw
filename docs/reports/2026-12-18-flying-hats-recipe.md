# Flying hats exact recipe (read-only audit)

Bundle base `docs/research/assets/c3e6031.pretty.js`; production base HEAD `0feb841`/current. No code changed; only this report written.

## 1. Bundle `At` spawn `c3:11284-11312`

`At(t, e, n, o, r=1)`: returns early if `!c.hat || unit.hatless[e]==1`. Then sets `unit.hatless[e]=1`, emits `HatOff` at `(x,y)` with volume `r`, type. RNG draws in this order:
- `h = yt(110) * r * rng.range(0.7,1.3)` (xy speed scale)
- `d = 0.5 * rng.signed()`
- knock dir `(n,o)` rotated: `m = (n - o*d)*h + 0.5*vx[e]`; `y = (o + n*d)*h + 0.5*vy[e]`
- `w = |n|>0.2 ? sign(n) : (rng.next()<0.5 ? -1 : 1)` (spin sign; rng only in the fallback branch)
- `x = unit.radius[e]`

Then `t.hats.add(xpos, ypos, z + radius*kt(2.2), size=radius, vx=m, vy=y, vz=wt(300)*sqrt(r)*rng.range(0.8,1.2), spin=w*xt(14)*rng.range(0.6,1), shape=c.shape, color=c.color, time=t.time)`.

RNG cost: 3-5 draws (range, signed, optional next, range, range). `hat_chance` gate in production (`rng.next_f32() < b.hat_chance`) runs before this block and is an extra draw not in bundle At.

## 2. Pool `c3:2556-2609`

Class `f`, default capacity 256. Fields: `x,y,z,size,vx,vy,vz,spin,shape,color,time` as Float32/Uint arrays, plus `head,count`. `add(...)` writes at `head`, advances `head=(head+1)%cap`, increments `count` until cap. `slot(i)=(head-count+i+cap)%cap` (oldest-first). `clear()` resets head=count=0. No removal; ring overwrite oldest when full.

Step is in draw, not pool: gravity `g=900`, life 2 s. For each hat age `e=r-time`:
- skip if `e<0 || e>2`.
- `c=size (radius)`, `l=0.35*c` ground height, `h=vz`, `d=spin`, `f=max(0,z-l)`.
- `m=(h+sqrt(h*h+2*g*f))/g` (time to ground), `v=0.3*(g*m-h)` (bounce vel), `y=(2*v)/g` (bounce duration).
- Airborne `e<m`: `w=e`, `x=z+h*e-450*e*e`, `k=d*e`.
- Bounce `m<=e<m+y`: `b=e-m`, `w=m+0.4*b`, `x=l+v*b-450*b*b`, `k=d*(m+0.4*b)`.
- Rest `e>=m+y`: `w=m+0.4*y`, `x=l`, `k=round(d*w/PI)*PI + (d*w - that)*max(0,1-(e-m-y)/0.12)`.
- `A = x > l+0.5` (above ground).
- `S=xpos+vx*w`, `M=ypos+vy*w`.
- Fade `E=min(1,(2-e)/0.6)` (last 0.6 s).
- First pass `n=false`: draws shadow puff (Grenade sprite) at `(S,M,0)` size `0.7*c*tn*(1-min(0.5,x/(8*c)))`, alpha `255*E`, color alpha-packed, shape 1, only when... actually always in that pass.
- `if (A !== n) continue;` so pass1 (n=false) draws hat only when `A==false` (on ground); pass2 (n=true) draws hat only when `A==true` (in air), no shadow.
- Hat draw: size `1.8*c` square, color with alpha `((color>>>24)&255)*E`, rotation `k`, shape id from pool.

Fields: x,y,z,size,vx,vy,vz,spin,shape,color,time. z is height; x/y are ground plane; vx/vy are horizontal velocity (constant, no drag); vz vertical; spin angular. Pool is read-only in draw; motion is analytic from spawn time, no per-tick integration stored. Life 2s, fade last 0.6s, 0.3 restitution bounce, 450 = g/2.

## 3. Production edits (current line numbers)

- `src/sim/world.rs`: add `pub hats: super::hat_pool::HatPool` to `World` (after `blasts` line 51) and init `hats: super::hat_pool::HatPool::new()` (after line 116). New module `src/sim/hat_pool.rs` (mod declaration near other `super::` mods; check `sim/mod.rs`).
- `src/sim/hat_pool.rs` new: struct with capacity 256 ring (`head,count` and arrays or Vec), `new/add/slot/clear`, plus maybe `count()`. Reuse storage shape; analytic step not needed in sim (draw computes). Could store nothing extra.
- `src/sim/explosion.rs:183-194`: in the existing hat arm, after setting hatless + sound, call `w.hats.add(...)` with bundle arithmetic and the RNG draws in order, gated by the same `hat_chance` branch. Keep `hatless` set even if pool full (ring overwrites oldest). RNG draws must occur inside the branch to preserve determinism.
- `src/sim/snapshot_rebuild.rs:81`: serialize hat pool alongside hatless. Need inspect snapshot struct and serialization; add hat entries (position/velocity/spin/shape/color/time/size/z). Deserialization must reconstruct pool in spawn order or clear+re-add. Editor has no World; snapshot import rebuilds pool from saved entries.
- `src/battle/effects/draw.rs`: add `write_hats` equivalent called twice in the draw list (before units with n=false, after tongues with n=true) as bundle `:25486,:25491`. Needs access to `World`/sim hats; check how Effects gets world time and hats. Existing `behind_units`/`in_front` may need new entry points. Shadow pass draws Grenade sprite puffs.
- `src/battle/effects/headgear.rs`: shape id from pool maps to Gear for art; existing `Gear::of(shape)` covers 8 shapes; bundle draws `j.c.Hat` sprite with shape id, not Gear shapes. Existing headgear art reuse is partial: Gear shapes are procedural (helmet/hood/etc.), bundle uses a single Hat sprite with shape index. Need map shape->sprite/kit or reuse Gear::of for color; likely needs new art mapping. Capture required to verify.
- Tests: new `src/sim/hat_pool_tests.rs` (<=200 lines): blast knocks hat spawns one record with expected position/velocity/angle; ring capacity 256 overwrite; clear resets. Draw values if testable via pure function. Fail-on-old: compile against current base (new type missing) reds. Existing tests affected: explosion tests (RNG draw count changes), snapshot roundtrip tests.

## 4. Determinism/RNG

Hat spawn consumes RNG inside the hat_chance branch: `range(0.7,1.3)`, `signed()`, optional `next()`, `range(0.8,1.2)`, `range(0.6,1)`. Must execute in branch order. `hat_chance` draw precedes. Total draws per knocked hat increases by 3-5; explosion tests asserting RNG state will need updates (flag).

## 5. PARITY

Keep 124 rows, buckets 23/10/4=37 unchanged in this audit. Row 58 records flying-hat pool deferred; implementation PR updates row 58 to match/accepted divergence and counts then. No new row.

## 6. Risks/blockers

- Sim determinism: RNG draw order and branch gating.
- Snapshot/editor reconciliation: pool serialization format and editor import.
- Shared tree one-writer; cargo target 27GiB.
- Headgear art mapping: Gear procedural vs bundle Hat sprite; capture verification coordinator-only.
- Wall ricochet Spark being implemented in other files; base on committed main.

## 7. Factual errors found

- Prior decomposition report §2 calls `c3:11284-11312` the `At` spawn function (correct) but labels it "hat knock"; pool is `:2556-2609` (correctly noted). No new error.
- Brief says "sim/explosion.rs hat arm `:183-194`": accurate, but line 183 is the `hat_chance` gate, not bundle At; bundle At has no chance gate. Production gate is port-specific. Not an error, but implementation must not drop the gate.
- Brief asks "fail-on-old compiles against 0feb841": current HEAD may include Spark changes in other files; base assessment should be committed main `0feb841` per brief rule. If Spark work landed, rebase check needed.

Report path: `docs/reports/2026-12-18-flying-hats-recipe.md`. Summary: pinned bundle formulas (At spawn, 256 ring pool, writeHats two-pass) and production edit list; headgear art mapping and capture verification remain coordinator gates.