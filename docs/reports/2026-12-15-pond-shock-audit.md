# 2026-12-15: does the pond shock actually fire, and at the bundle's size?

Read-only audit. No source edits, captures, builds, commits or pushes. Claims below cite files and lines
read this turn; nothing was test-run because two PRs are in CI.

## Verdict

**Reachable and matching on the size formula.** The substitute path is live, fires a WaterShock at the
reference's own `lightning-water` row, and computes the magnitude with the bundle's exact round/clamp bounds.
No dead path, no wrong bounds, no missing sound.

Two things in row 86 need correcting, and one test gap needs naming:

1. The count is not "the pond's own cells". It is `WaterField::cells()`, the union of every water
   footprint on the map. With one pond the two agree; with two or more the magnitude is inflated toward
   the 40 cap. This is a stand-in, not a match of the bundle's per-pond count.
2. "the sound rides the gain with no rng" is wrong. The magnitude rides the gain, but the 3..8 layer
   count comes from the ring's seeded draw. The bundle derives its 3..8 count from the magnitude.
3. `audio/tests/shock_emit.rs` proves the route fires end to end, but it reads the emitted size back and
   checks gain against it, so it cannot fail if the cell-count formula changes. The formula is correct by
   inspection only.

## 1. The bundle's producer (`c3e6031.pretty.js`)

The only WaterShock emit is at `c3:19511`. Its producer is `J` (`c3:19497-19561`), the chain-lightning arm
of the Mage's **second** spell. The Mage's three spells are indexed at `c3:19122-19126` (`N=0` plasma magic
missile, `P=1` lightning, `I=2` third); the plasma shot is `c3:19278-19310`, and the chain is
`c3:19311-19376`. The water call is `c3:19372-19376`: for each target `s` already in the chain list, if
`t.water.wetAt(u, s)`, call `J(t, i, s, n, e)`.

Inside `J`:

- `c3:19500-19502`: `r = o.pondAt(u.x[s], u.y[s])`; skip if `r < 0` or that pond was already shocked.
  One shock per pond per chain.
- `c3:19506-19508`: collect every cell `t` with `r.pond[t] === e`, the target's pond. `c.length` is that
  one pond's cells, not the whole field.
- `c3:19510`: `h = Math.min($, Math.max(Q, Math.round(c.length / tt)))`; constants at `c3:19557-19561`
  are `Q=6`, `$=40`, `tt=24`. Cell tile is 8 px (`r.tile`). This is
  `min(40, max(6, round(cells/24)))`.
- `c3:19511`: `t.sounds.emit(L.d.WaterShock, n, o, h)` with `n = u.x[s]`, `o = u.y[s]`, `h` the magnitude.
  The `emit` signature (`c3:11660-11675`) is `emit(kind, x, y, size, who)`; no `who` is passed, so it
  defaults to `-1`.
- `c3:19512-19530`: `h` visual bolts (`t.bolts.add`), range `et=40`, delay up to `nt=0.25`; the first
  four start at the caster, the rest at random cells of that pond.
- `c3:19532-19554`: every live, non-prop body in the same pond within `X=220`, with conductivity
  falloff `V=0.35` and stun factor `Z=0.6`, takes the shock and a Spark puff.

The sound switch (`c3:7467-7482`) derives its layer count from the magnitude:
`c3:7468` `t = Math.min(8, 3 + Math.floor(n / 8))`, so a 6..7 cell pond gives 3 layers and a 40 cell
pond gives 8. `c3:7469` seeds the Park-Miller stream from the event's `Math.random()` draw; gains, rates
and delays come from that stream (`c3:7476-7478`). The name's own row is
`"lightning-water": v(0.2, 12, 7, 0.15), from: "lightning", burst: true` (`c3:7239-7243`).

## 2. Our substitute path, end to end

**Brush and attack.** The Mage is a paintable unit brush, id 18, category Mythical (`src/data.rs:153-160`).
Its stats carry a projectile block with `"plasma": true` (`assets/data/unit-stats.json:20`). Any brush with
a projectile block fights at range through `attack::attack` (`src/sim/attack.rs:56-60`), which calls
`attack_fire::fire`; that reads `p.plasma()` and puts `plasma` and `blast=30` on the `Projectile`
(`src/sim/attack_fire.rs:84-115`). The Mage's muzzle uses the hand height `-0.80`, not the orb's higher
position, so the bolt's path stays inside a target's hit circle (`src/sim/attack_fire.rs:153-167`).

**Burst.** `Battle::tick` calls `projectile_step::projectile_hits` (`src/sim/battle.rs:134`). A plasma
bolt bursts on a wall (`src/sim/projectile_step.rs:42-44`), on a body with its extra 4 px hit radius
(`src/sim/projectile_step.rs:111-117`, `src/sim/projectile_hit.rs:9-10`), or on expiry with `blast>0`
(`src/sim/projectile_expire.rs:55-56`). All three call `burst`, which builds a `Blast` with `plasma` copied
from the projectile and calls `explosion::explode` (`src/sim/projectile_expire.rs:78-91`).

**Condition and magnitude.** `explode` calls `water_fx::explosion` first, which for plasma only splats the
ripple (`src/sim/water_fx.rs:55-76`). It then emits the sound only when
`b.plasma && w.depth_at(center) >= WET_LEVEL` (`src/sim/explosion.rs:89`), with
`WET_LEVEL = 0.05` (`src/sim/terrain_mask.rs:30`). `World::depth_at` reads the water field's level and
returns zero if ice covers the cell (`src/sim/world_lattices.rs:56-65`). The magnitude is
`(w.water.cells() as f32 / 24.0).round().clamp(6.0, 40.0)` (`src/sim/explosion.rs:73-75`): the same
round and the same 6/40 bounds as the bundle. `WaterField::cells()` counts cells whose level is at least
`WET_LEVEL` (`src/sim/terrain_mask_field.rs:144-150`, `src/sim/terrain_mask_field_query.rs:17-19`);
`recount` in the bundle uses the same threshold (`c3:12091-12100`). The emitter writes `Who::NONE`,
matching the bundle's omitted `who` (`src/sim/explosion.rs:91-97`).

**Ring and route.** `emit_source` maps `Sfx::WaterShock` to `Event::WaterShock` (`src/audio/catalog.rs:120`)
and stores the raw magnitude plus one LCG draw in the ring (`src/audio/events.rs:92-110`). The drain passes
size and draw to the mixer (`src/audio/events.rs:122-139`, `src/audio/mixer/frame.rs:44-68`); the route
sends WaterShock to `shock::water_shock(random)` (`src/audio/route.rs:155`). That arm builds 3..8
`lightning-water` layers from the seeded draw, with the reference's gain, rate and delay ranges
(`src/audio/route/shock.rs:45-58`). The name's own row is volume 0.2, priority 7, 12 starts, burst
(`src/audio/names.rs:129-136`, `:179`), and the mixer's gain is
`row.volume * layer.gain * size * jitter * near` (`src/audio/mixer/play.rs:59-103`, `:155-159`). So the
magnitude reaches the gain, exactly as row 86 says, but the layer count does not come from it.

**What is missing relative to the bundle.** Our port adds none of the `h` visual bolts and applies none of
the chain's stun, damage or Spark puffs. Those belong to the absent chain spell and are already recorded
as the accepted divergence; they are not a missing sound.

## 3. Reachability and coverage

A plasma bolt is reachable from a painted Mage: brush exists, its stats set `plasma`, the ranged attack
reads that block, and `Battle::tick` drives the burst. The shock condition is met whenever the burst point
has water level at least 0.05. Real cases: a bolt hitting a target standing in a pond, a wall painted in
water, or a bolt running out of life over a pond (`expire` does not bounce a plasma bolt, so it bursts in
place). The test `a_bursting_bolt_ripples_the_surface` drives a plasma bolt expiring over a pond through a
full `Battle::tick` (`src/sim/battle_tests_splash.rs:56-92`), proving that burst path is live in battle,
though it checks the ripple and not the sound.

The sound itself is covered by `audio/tests/shock_emit.rs:41-86`, included at
`src/audio/tests.rs:165-166`. It constructs a Mage-shaped plasma bolt with `life=0.001` over a water
terrain, calls the real `projectile_step::projectile_hits` (`line 51`), asserts a sound was written
(`lines 52-55`), then drains the ring and checks that every started voice is `Voice::LightningWater` at
the `lightning-water` row's gain (`lines 59-85`). Because `explode` emits no other sound on a plasma
burst, `sounds.written() > before` is proof that WaterShock fired. The only thing it does not pin is the
size: line 59 reads `w.sounds.size(before)` back from the emitter, so any magnitude would satisfy the
gain assertion. No test names `water_shock_size` or asserts a size for a known cell count.

## 4. Proposed row 86 text

Replace the row 86 cell with:

> the bundle's only WaterShock producer is the Mage's chain spell (`c3:19311-19376`), which shock one pond per chain, emits at that pond's own 8 px cell count via `min(40, max(6, round(cells/24)))` (`c3:19506-19511`, constants `:19557-19561`), adds that many bolts and stuns wet bodies in the pond. This port has no chain spell, so a Mage plasma bolt bursting where water depth is at least 0.05 emits the same round/clamp magnitude over `WaterField::cells()`, the union of all water footprints rather than one pond; two or more ponds inflate it toward the 40 cap. The sound fires with no `who` at the `lightning-water` row, its magnitude riding the gain, but its 3..8 layer count comes from the ring's seeded draw, not the magnitude as in the bundle (`:7467-7482`), and no bolts or chain damage are added. The Frog prop stays absent. `audio/tests/shock_emit.rs` drives the real projectile step and proves every layer starts at the `lightning-water` row; no test pins the cell-count magnitude itself.

Two companion edits in the same document:

- Accepted-divergence note 159 (`PARITY.md:159`) should say "at the bundle's round/clamp magnitude over
  the union water field", not "at the bundle's cell-count size", which implies a per-pond count.
- Note 217 (`PARITY.md:217`) is correct about the bundle chain but should add that the port's substitute
  does fire, so a reader does not take it as a dead sound in this port.
