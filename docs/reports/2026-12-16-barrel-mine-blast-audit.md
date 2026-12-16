# 2026-12-16 — Barrel and Mine blast paths against the bundle (read-only)

Implementation of `docs/briefs/2026-12-16-barrel-mine-blast-audit.md`. Bundle references are line
numbers in `docs/research/assets/c3e6031.pretty.js` (`c3`). Port references are current `src/` lines
on the working tree at the time of the audit. No source edits, no captures, no `cargo`, no build, no
commits, no pushes.

## Verdict at a glance

| Finding | Bundle | Port | Class |
|---|---|---|---|
| One blast applier for every explosive | `Q` `c3:11103-11205`, exported module 399 `i` (`c3:10904-10906`), called by grenade, Barrel `:18233`, Mine `:20065` | two appliers: `explosion::explode` (grenade/plasma) and `specials_blast::blast` (Barrel), plus a bare damage loop (Mine) | root cause |
| Barrel blast fields | r70 dmg110 floor0.2 push260 stun0.6 noise480 toss540/230/0.3 hat0.7 (`c3:18086-18097`) | r70 dmg110 floor0.2 only; everything else absent (`specials_blast.rs:105-133`) | unrecorded mismatch (umbrella documented in PARITY 58) |
| Mine blast fields | r46 dmg130 floor0.2 push220 stun0.5 noise380 toss520/150/0.35 hat0.6 (`c3:20041-20052`) | r9.45 (trigger radius), flat dmg110, no falloff/push/stun/toss/hat/noise (`blasts.rs:67-79`) | unrecorded mismatch, larger than Barrel |
| Barrel/Mine hatChance 0.7 / 0.6 reachable | one roll per tossed or killed victim (`c3:11160-11163`) | never consumed: neither prop goes through `explode` | documented (PARITY 58, bucket 58, deferred-arms report) |
| Mine arming fuse + blast chain-arm | 0.4 s arm fuse (`c3:20059-20066`, `m = 0.4` at `:20037`); every blast arms mines within `radius*1.25` at `0.15 +/- 0.08` s (`:20104-20108`, called at `:11181`) | instant detonation on contact; no fuse, no blast-driven arming | larger/no-state arm |
| Barrel trigger | ram momentum >=420 ground / >=150 air-stun with 2.1-4.9 s fuse, or shot 4.5/9 s oil fuse, or burn (`c3:18163-18191`, `:18210`, `:18235-18247`, `:18249-18254`) | any live, non-airborne body within 8 px, instant (`blasts.rs:22-38`) | unrecorded mismatch (timing + who can trigger) |

---

## 1. Bundle — the complete paths

### 1.1 The shared applier `Q` (`c3:11103-11205`)

`Q(t, e, n, l, d)` is module 399's export `i` (`c3:10904-10906`). Every explosive calls it with a
descriptor `l` and an owner `d`; `f` defaults to `l.damage` (`:11104-11107`). Barrel's death calls
`Object(r.i)(t, e, n, x, -1)` (`c3:18233`, `r = n(399)` at `:18080`) and Mine's fuse expiry calls
`Object(o.i)(t, c, l, x, -1)` (`c3:20065`, `o = n(399)` at `:20030`). Grenade and plasma use the
same `i`.

Per mechanic, in execution order:

- **Water factor** (`:11109-11119`): `m = !l.plasma && isDeepAt(e,n)`. When true, `f *= Y = 0.4`,
  `push *= W = 0.4`, and the tossed fields are rewritten: `tossUp = (tossUp ?? push) * K = 1.4`,
  `tossSpeed = (tossSpeed ?? 0) * X = 0.3`, `tossFrom = 0`. Barrel and Mine declare no `plasma`
  key (`:18086-18097`, `:20041-20052`), so wet Barrel/Mine blasts take all four rewrites.
- **Sound** (`:11120`): `sounds.emit(Explosion, e, n, l.radius / v.a)` once per blast.
- **Noise** (`:11121`, `:11183`): `Object(A.b)(t,e,n,l.noiseRadius)` plus
  `fields.splat(c.b, e, n, 1.2, l.noiseRadius)` — amount 1.2 over `noiseRadius`.
- **Ice** (`:11122`): `ice.cells > 0` then `ice.harm(e, n, l.radius * V = 1.1, Z = 1.6, J = 0.25)`.
- **Splash sound** (`:11123`): `m && sounds.emit(Splash, e, n, 2)`.
- **Unit loop** (`:11124-11164`): grid query padded by `o.h`; skip `hp <= 0`, skip `d > radius +
  unit.radius`, skip when walls exist and `lineOfSight` fails (`:11135`). `falloff = max(minFalloff,
  1 - d/(radius + unit.radius))` (`:11137`). `w = T(t, r, f*falloff, d, e, n)` (`:11138`); `T`
  returns the shield multiplier `m = 1 - R(...)` with `R` evaluated at the *blast centre* `e,n`
  even when the owner `d = -1` (`:10990-11040`, especially `:10996-10998`). Cause is stamped
  `Blast` (`:11139`). Direction is the unit vector, random angle when `d <= 0.001` (`:11142-11146`).
  Toss gate `A = tossUp !== undefined && falloff*w >= (tossFrom ?? 0)` (`:11147-11149`); if `A &&
  hp > 0` then `Ot(..., tossSpeed*falloff*w, tossUp*falloff*w)` (`:11150-11158`), else
  `et(..., push*falloff*w, stun*falloff*w)` (`:11159`). `et` divides push by `max(0.25, mass)` and
  raises stun to `max` (`:11236-11243`). Hat roll `(A || hp <= 0) && rng.next() < (hatChance ?? 0)`
  then `At(..., 0.6 + falloff)` (`:11160-11163`); `At` sets the hat bit and emits `HatOff`
  (`:11284-11312`).
- **Walls** (`:11165-11179`): `walls.blast(e,n,radius*G=0.7,f*B=2.5)` and dust puffs.
- **Chain to mines and peels** (`:11181-11182`): `mines.count>0 && Object(x.b)(t,e,n,radius)`
  (module 615 export `b` = `T` at `:20104-20108`, arming mines within `radius*1.25` at `0.15 +
  rng.signed()*0.08`); `peels.count>0 && Object(k.a)(t,e,n,radius)`.
- **Water FX** (`:11183-11204`): noise splat already listed; when wet, 8 `Splash` puffs at
  `radius*0.3 / radius*0.2` (`:11186-11195`) and a kind-3 blast at `0.8*radius` (`:11198`);
  otherwise `oil.ignite(e,n,radius*z=0.6)` and a kind-0 blast, kind-1 for plasma (`:11202-11204`).

### 1.2 Barrel

Descriptor `x` at `c3:18086-18097`: `radius 70, damage 110, minFalloff 0.2, push 260, stun 0.6,
noiseRadius 480, tossUp 540, tossSpeed 230, tossFrom 0.3, hatChance 0.7`. No `plasma` key.

- Trigger is HP death, not proximity. The barrel's brain's ram helper `S` (`:18255-18263`) sets
  `prone = 1`, heading toward the impact, velocity `110*dir`, and `timer = time + 3.5 *
  rng.range(0.6,1.4)` = 2.1-4.9 s; the brain's collision scan requires `v*mass >= 420` on the
  ground or `>= 150` when the other body is airborne/stunned/slowed (`:18178-18190`). The brain
  kills the barrel at `1 === prone && time >= timer` (`:18210`). `onPunctured` (`:18235-18243`)
  opens a 4.5 s (with oil source) or 9 s leak; the brain pours oil while `time < aimY`
  (`:18192-18209`) and `onLanded` (`:18245-18247`) can shorten it to `0.045` on a hard landing.
  Burning is a third route through the prone timer.
- `onDeath` (`:18224-18234`) pours 8 oil puffs, then calls the shared `Q` with descriptor `x` and
  owner `-1`. Barrel-to-barrel chaining is therefore blast damage killing the neighbouring barrel
  (`maxHp 45`, `:18111`, against `110 * falloff`), not a separate chain list. The blast also arms
  mines through `Q` (`:11181`).

### 1.3 Mine

Descriptor `x` at `c3:20041-20052`: `radius 46, damage 130, minFalloff 0.2, push 220, stun 0.5,
noiseRadius 380, tossUp 520, tossSpeed 150, tossFrom 0.35, hatChance 0.6`. No `plasma` key.
Auxiliary constants (`:20036-20054`): `f = 0.7` mass threshold, `m = 0.4` arm fuse, `v = 1.25`
chain-arm radius multiplier, `y = 0.15, w = 0.08` chain-arm fuse jitter, `k = 3` external arm
radius, `A = 0.5` external arm chance.

- Arming `E` (`:20080-20087`): nearest mine within `radius + c.b` (`c = n(526)`) is armed with a
  0.4 s fuse and emits `MineArm`. The body scan `M` (`:20067-20079`) requires alive, `hp > 0`,
  `z <= 0`, `vz <= 0`, not leaping, not climbing, `mass >= 0.7`, not the `d.b` case, not a prop,
  then calls `E` at the body radius (`:14370-14372` gives `MINE_R 9.45` and `+4` = 13.45 pad).
- Detonation (`:20059-20066`): armed mines decrement the fuse by the tick, and on expiry call the
  shared `Q` with descriptor `x` and owner `-1`.
- Chain: every blast arms nearby mines through `Q` (`:11181`, module 615 `T` at `:20104-20108`);
  external arms use radius 3 (`:20088-20090`) or 50% chance at `c.b` (`:20098-20103`).

---

## 2. Ours

- `src/sim/specials_blast.rs:105-122` `blast`: `water_fx::explosion(center, radius, false)` then a
  flat O(n) loop; `fall = max(0.2, 1 - d/radius)` with **no** `+unit.radius` reach, `apply_cause(...,
  base*fall, owner, CAUSE_BLAST)`. No water factor, noise, ice, push, stun, toss, hat, shield use,
  chain or Explosion sound.
- `src/sim/specials_blast.rs:125-133` `barrel_death`: calls `blast` with radius 70, damage 110,
  owner `-1`. No descriptor, no hat chance.
- `src/sim/blasts.rs:13-47` `apply_barrels`: triggers when any alive, non-airborne body is within
  `contains_inflated(pos, 8.0)`, or when another exploded barrel is within 70 px; then `barrel_death`
  and removes the terrain. HP, ram momentum, fuses, punctures and burn are not consulted.
- `src/sim/blasts.rs:85-119` `apply_barrel_shot`: same path for a shot barrel, chained at radius 70.
- `src/sim/blasts.rs:49-83` `apply_mines`: triggers when any alive body has `z <= 0` and
  `contains_inflated(pos, MINE_RADIUS)`; then for every alive body inside that same radius calls
  `damage::apply_cause(w, k, MINE_DAMAGE=110, -1, CAUSE_BLAST)` — flat damage, no falloff, no water
  FX, no push/stun/toss/hat/noise/ice/chain. No armed/fuse state exists.
- `src/sim/terrain_consts.rs:24-35`: `MINE_RADIUS 9.45` (trigger), `MINE_PLATE 5.46`,
  `MINE_DAMAGE 110` (comment says barrel-class `:18086-18095`), `BARREL_RADIUS 70`,
  `BARREL_DAMAGE 110`, `BARREL_MIN_FALLOFF 0.2`. `src/sim/specials.rs:67-68` repeats 110/70.
- `src/sim/explosion.rs:90-189` `explode` is the full `Q` port: water damage/push 0.4 (`:27-28`),
  noise 1.2 (`:30`), ice (`:20,125-130`), `radius + unit.radius` reach and falloff (`:139-143`),
  shield multiplier via `apply_cause` (`:144`), toss/knockback (`:157-171`), hat (`:176-187`),
  water FX (`:96`). It is called only from `projectile_expire.rs:117` and tests. It does **not**
  apply the wet toss rewrites (`c3:11116-11118`), emit an Explosion sound (`:11120`), chain-arm
  mines or slip peels (`:11181-11182`), or give a shield multiplier to an owner `-1` blast
  (`apply_cause` returns `m = 1` when `attacker < 0`, `damage.rs:85-93`).
- `src/sim/water_fx.rs:59-77` `explosion` is the port of `:11180-11204` and is the one part the
  Barrel path already shares with `explode`.
- `src/audio/catalog.rs:35` carries `Sfx::Explosion` and `route.rs:190` routes it, but no sim code
  ever emits it (`rg Sfx::Explosion` in `src/sim` finds none).

---

## 3. Per-mechanic comparison

Legend: **match**, **documented** (already in PARITY or a dated report), **unrecorded** (no row
carries this specific delta). Reachability is how often the mechanic fires; size is the behavioural
magnitude.

| Mechanic | Bundle value (`c3`) | Ours (Barrel / Mine) | Class | Reachability and size |
|---|---|---|---|---|
| Shared applier | one `Q` for all explosives (`:18233`, `:20065`, `:10904`) | two appliers + one bare loop | **documented** umbrella, **unrecorded** specifics | every Barrel and every Mine detonation; this is the root of every row below |
| Blast radius | Barrel 70 (`:18087`), Mine 46 (`:20042`) | Barrel 70 / Mine 9.45 (trigger radius) | Barrel **match**; Mine **unrecorded** | Barrel reach equal; Mine reach `9.45` vs `46 + bodyRadius` — about 4.9x radius, about 24x affected area. At 40 px a Soldier (r 8.63) takes ~34.8 bundle damage and 0 ours |
| Reach padding | `radius + unit.radius` (`:11133`) | Barrel `d <= radius` (`specials_blast.rs:117`); Mine inflated terrain footprint | **unrecorded** | Barrel loses the 70..78.63 px shell (Soldier r 8.63), ~4026 px2 or ~17.6% of affected area |
| Damage | Barrel 110 / Mine 130 (`:18088`, `:20043`) | Barrel 110 / Mine 110 (`terrain_consts.rs:30`) | Barrel **match**; Mine **unrecorded** | Mine 110 vs 130 at centre (1.18x), and 110 vs ~35 at 40 px (3.1x) |
| Falloff floor | `max(0.2, 1-d/reach)` (`:11137`) | Barrel `max(0.2, 1-d/70)`; Mine none (flat 110) | Barrel **match** on floor, **unrecorded** on reach; Mine **unrecorded** | Mine has no falloff at all: every body inside 9.45 takes the full 110 |
| Push / knockback | Barrel 260 / Mine 220, divided by `max(0.25, mass)` (`:18090`, `:20045`, `:11236-11243`) | 0 / 0 | **unrecorded** | every victim inside reach; a Soldier (mass from `motion_for`) gets zero velocity where the bundle adds up to 260/220 * falloff |
| Stun | Barrel 0.6 / Mine 0.5, `max` into `Unit::stun` (`:18091`, `:20046`, `:11242`) | 0 / 0 (Mine body keeps whatever stun it had) | **unrecorded** | every victim inside reach; up to 0.6/0.5 s of missing control lock |
| Toss fields | Barrel 540/230/0.3, Mine 520/150/0.35 (`:18093-18095`, `:20048-20050`); gate `falloff*shield >= tossFrom` (`:11147-11158`) | absent in both | **unrecorded** | a close living victim inside reach is shoved nowhere and never leaves the ground where the bundle tosses it |
| Hat chance | Barrel 0.7 (`:18096`), Mine 0.6 (`:20051`); one roll when tossed or killed (`:11160-11163`) | `hat_chance` exists only in `explode`, unreachable for these props | **documented** (PARITY 58 + bucket, deferred-arms report) | one RNG call and one `HatOff` per tossed/killed victim; 0.7/0.6 never consumed today |
| Noise splat | amount 1.2 over radius 480 Barrel / 380 Mine (`:11183`, `:18092`, `:20047`) | none | **unrecorded** | no fear splat at either detonation; affects morale of bodies within 480/380 px |
| Ice harm | `radius*1.1, 1.6, 0.25` (`:11122`, constants `:11091-11102`) | none | **unrecorded** | any ice sheet under the blast is never cracked by Barrel/Mine |
| Water damage/push factor | `0.4` for non-plasma in deep water, plus toss rewrites `tossUp*1.4`, `tossSpeed*0.3`, `tossFrom=0` (`:11109-11119`) | none for Barrel/Mine | **unrecorded** | wet blasts deal 2.5x too much damage and push, and miss the wet toss boost |
| Shield multiplier | `m = 1 - R(blastCentre)` even for owner `-1` (`:10996-10998`, `:11138`) | `apply_cause` returns `m = 1` when attacker `-1` (`damage.rs:85-93`) | **unrecorded** | a shielded body facing the blast centre takes full damage where the bundle blocks `r.block`; also true for `explode` with owner `-1` |
| Explosion sound | `emit(Explosion, radius/v.a)` (`:11120`) | never emitted (`Sfx::Explosion` unused in sim) | **unrecorded** | silent detonation for Barrel, Mine and grenade alike |
| MineArm sound | `emit(MineArm)` when a mine arms (`:20085`) | no arming event | **unrecorded** | no audible warning before the 0.4 s fuse |
| Mine arm fuse | 0.4 s, mass/airborne/prop gates (`:20037`, `:20067-20079`) | instant, only `alive && z<=0` (`blasts.rs:58-62`) | **documented** for the `z` guard (PARITY 25), **unrecorded** for fuse/gates | mine detonates on the contact tick, not 0.4 s later; a light or prop body can arm it |
| Blast chain-arm of mines | every blast arms mines within `radius*1.25` at `0.15 +/- 0.08` s (`:11181`, `:20104-20108`) | no chain-arm; only Barrel-to-Barrel at 70 px | **unrecorded** | a grenade or barrel near a mine never arms it here |
| Barrel trigger | ram momentum 420/150 with 2.1-4.9 s fuse, shot 4.5/9 s, burn (`:18178-18263`) | any live non-airborne body within 8 px, instant (`blasts.rs:22-38`) | **unrecorded** | a unit merely brushing a barrel sets it off on that tick; the bundle needs a hard ram or a shot/burn and a fuse |
| Peel slip from blast | `peels.count>0 && k.a(...)` (`:11182`) | none | **unrecorded** | nearby banana peels are never slipped by a blast |

PARITY 58, bucket 58 and the deferred-arms report all state the thin version "barrel 0.7 / mine
0.6 do not go through `explode`"; none enumerates the fields, the Mine radius/damage, the triggers,
the chain-arm or the sound rows above.

---

## 4. Bounded fix sketch and fail-on-old tests

### Bounded arm — route both props through `explosion::explode`

This is the exact, small fix. It closes the whole `Q` table for both props without new state.

1. Add to `src/sim/specials.rs` the missing descriptors as constants, transcribed from the bundle:
   `BARREL_PUSH 260`, `BARREL_STUN 0.6`, `BARREL_NOISE_RADIUS 480`, `BARREL_TOSS_UP 540`,
   `BARREL_TOSS_SPEED 230`, `BARREL_TOSS_FROM 0.3`, `BARREL_HAT_CHANCE 0.7`; and
   `MINE_BLAST_RADIUS 46`, `MINE_BLAST_DAMAGE 130`, `MINE_MIN_FALLOFF 0.2`, `MINE_PUSH 220`,
   `MINE_STUN 0.5`, `MINE_NOISE_RADIUS 380`, `MINE_TOSS_UP 520`, `MINE_TOSS_SPEED 150`,
   `MINE_TOSS_FROM 0.35`, `MINE_HAT_CHANCE 0.6`. Keep `MINE_RADIUS 9.45` as the *trigger* radius,
   separate from `MINE_BLAST_RADIUS 46`.
2. Replace `specials_blast::barrel_death` (`src/sim/specials_blast.rs:125-133`) with a `Blast` build
   (radius 70, floor 0.2, damage 110, push 260, stun 0.6, noise 480, toss 540/230/0.3, hat 0.7,
   `plasma: false`, `owner: -1`) and one `explosion::explode(w, pos, &b)` call. Delete
   `specials_blast::blast` (`:105-122`) once no caller remains, so there is one applier again.
3. In `src/sim/blasts.rs:67-79`, replace the flat `apply_cause` loop with one `explosion::explode`
   call per detonating mine using the Mine descriptor above. Keep the contact trigger and terrain
   removal as they are, so this step is a pure blast-path change.
4. Keep the existing barrel chain at radius 70 and the water FX share; `explode` already calls
   `water_fx::explosion` with the same false plasma flag, so the ripple is unchanged.

Three small follow-ons inside the same wave if the owner wants full `Q`: add the wet toss rewrites
(`explode.rs:111-117`, multiply `toss_up` by 1.4, `toss_speed` by 0.3, zero `toss_from` when wet);
emit `Sfx::Explosion` once per `explode` at `radius / EXPLOSION_SOUND_SCALE`; and let `apply_cause`
accept an explicit origin so an owner `-1` blast still gets `1 - shield_block(target, centre)`
(`damage.rs:85-93`). The second touches the shared audio path (also fixes the silent grenade); the
third touches a shared damage function, so gate both with the existing damage tests.

### Fail-on-old tests

All are written against the current public entry points, compile on the old tree and fail there:

- `barrel_blast_pushes_and_stuns_within_the_padded_reach`: place a Soldier at centre+`70+8.63-1` px
  with high HP, call `barrel_death`, assert HP fell, `|vel| > 0` and `stun >= 0`. Old: zero damage
  at that distance, zero velocity, zero stun.
- `barrel_blast_noise_and_ice`: paint water ice cells under the barrel, call `barrel_death`, assert
  the ice cell HP dropped and a `splat_noise` record at radius 480 appeared. Old: both untouched.
- `a_barrel_tossed_victim_loses_its_hat`: put a Soldier inside the toss threshold, force the RNG so
  the 0.7 roll succeeds, call `barrel_death`, assert `unit.hatless` and the last sound `HatOff`.
  Old path never calls `explode`, so no roll and no flag.
- `mine_blast_reaches_46_not_9_45`: place a triggering body on the mine and a victim 40 px away;
  call `apply_mines`; assert the victim lost `130 * max(0.2, 1 - 40/(46 + r))` HP (within a small
  tolerance), has nonzero velocity and nonzero stun. Old: victim outside 9.45, no damage at all.
- `wet_barrel_blast_is_damped`: cover the blast centre with a water terrain of at least the deep
  level, call `barrel_death`, assert the victim's damage equals `110 * 0.4 * falloff`. Old: `110 *
  falloff`.

A descriptor pin test (asserting the new constants equal the bundle values) is useful but does not
fail on old code by itself, so keep it as a companion to the behavioural tests.

### Larger / no-state arm — mine arming state and blast chain-arm

Implementing the trigger and chain halves needs state the port does not have: an `armed` flag and
`fuse` per mine terrain entry, the external arm entry points at `c3:20088-20108`, and a per-blast
loop that arms mines within `radius*1.25` at `0.15 +/- 0.08` s. That is a terrain-model change
across `blasts.rs`, the terrain type and the step pass, not a descriptor swap; keep it deferred and
record it as accepted divergence. The same bucket holds peel slip from blasts (`c3:11182`), which
needs a blast-to-peel loop, and the physical flying-hat pool (`c3:11299-11311`), already deferred.

Barrel's ram/shot/burn trigger is also a larger arm: it needs HP on the barrel terrain entry (the
port has no barrel unit with `maxHp 45`), momentum tracking and two fuses. The touch trigger stays
as the documented simplification until that state exists.

---

## 5. PARITY decision and proposed text

**Recommendation: record this in row 58 and its bucket line 155, not in row 25 or 86, and do not
add a new row yet.** Row 58 is the Grenadier death-drop row but already carries the "barrel 0.7 /
mine 0.6 bypass `explode`" note; the bucket 58 line repeats it. Row 25 covers only the mine's `z`
arming guard and row 86 covers pond electric shock, so neither owns the blast mechanics. A new row
would duplicate the same deferred statement in two places. If the owner prefers a standalone row,
use number 122 with the text below.

Proposed replacement for the trailing sentence of row 58 (after the hat paragraph):

> Still accepted divergence with lines: the physical flying-hat pool `t.hats` (`:11299-11311`) has
> no counterpart. Audited 2026-12-16 (`docs/reports/2026-12-16-barrel-mine-blast-audit.md`): the
> bundle's Barrel (`c3:18086-18097`) and Mine (`:20041-20052`) call the same `Q` (`:11103-11205`,
> module 399 `i`) as the grenade; ours routes Barrel through `specials_blast::blast`
> (`src/sim/specials_blast.rs:105-133`) and Mine through a flat damage loop (`src/sim/blasts.rs:67-79`),
> so r70/dmg110/floor0.2 is a Barrel match but push 260, stun 0.6, noise 480, toss 540/230/0.3 and
> hat 0.7 are absent, and Mine's r46/dmg130/floor0.2/push220/stun0.5/noise380/toss520/150/0.35/
> hat0.6 is replaced by r9.45 (the trigger radius) and a flat 110. Neither path applies the deep-water
> 0.4 factor or toss rewrites, ice harm, the blast-centre shield multiplier, the `Explosion`/`MineArm`
> sounds, or the blast-driven mine chain-arm (`:11181`, `:20104-20108`). Barrel's touch trigger
> (`blasts.rs:22-38`) stands in for the bundle's ram 420/150 and 4.5/9 s fuses (`:18178-18263`).
> The descriptor routing is bounded; the mine arming/fuse state and blast chain-arm stay deferred.
> Bucket accepted divergence.

Proposed replacement for the bucket 58 line (line 155):

> | 58 | differs | accepted divergence | after the 2026-12-16 fixes the death gate, damage jitter, dodge warning, `onDeath` and the toss agree; the hat arm (`Unit::hatless`, `HatOff`, the draw skip and the corpse bit) now matches too. `docs/reports/2026-12-16-barrel-mine-blast-audit.md` audits the remaining bypass: Barrel/Mine descriptors 0.7/0.6 never reach `explode`, Mine uses the 9.45 trigger radius and flat 110 instead of r46/dmg130, and both miss push, stun, toss, noise, ice, water factor, shield multiplier, sounds and blast-driven mine arming. Routing both through `explode` is bounded; the mine fuse/arming state and blast chain-arm, the Barrel ram/shot/burn fuses, the flying-hat pool and peel slip from blasts stay deferred |

If a new row is chosen instead, row 122 text:

> | 122 | Barrel and Mine blast paths | differs | `sim/specials_blast.rs:105-133`, `sim/blasts.rs:13-119`, `sim/explosion.rs:90-189`, `sim/terrain_consts.rs:24-35` | `c3:18086-18097`, `:18224-18234`, `:20041-20052`, `:20059-20079`, `:11103-11205` | the bundle's Barrel and Mine call the one blast applier `Q` with full descriptors; ours applies only a radius falloff to Barrel (r70/dmg110/floor0.2 match) and a flat 110 inside the 9.45 trigger radius to Mine. Unrecorded until this audit: missing push 260/220, stun 0.6/0.5, toss 540/230/0.3 and 520/150/0.35, hat 0.7/0.6 reachability, noise 480/380, ice harm, deep-water 0.4 and toss rewrites, blast-centre shield multiplier, Explosion/MineArm sounds and blast-driven mine arming; Mine radius 46/damage 130 becomes 9.45/110. Bounded fix: route both through `explosion::explode` with the bundle descriptors (`docs/reports/2026-12-16-barrel-mine-blast-audit.md`); mine fuse/arming state and Barrel's ram/shot/burn triggers stay deferred |

---

## 6. Reachability and size numbers

- Barrel blast fires for every detonating Barrel; the current touch trigger makes it reachable by
  any unit brushing within 8 px, where the bundle needs ram momentum `>= 420` (ground) or `>= 150`
  (air/stun) plus a 2.1-4.9 s fuse, or a shot with a 4.5/9 s fuse, or burn.
- Barrel r70/dmg110/floor0.2 match. The missing `+bodyRadius` reach costs a Soldier the 70..78.63 px
  shell, about 4026 px2, 17.6% of the affected area. Push 260 and stun 0.6 are absent for every
  victim inside reach.
- Mine blast fires on contact now instead of after a 0.4 s arm fuse. Radius 9.45 vs 46 is ~4.9x and
  ~24x area; damage 110 flat vs 130 with falloff. At 40 px a Soldier should take ~34.8 and takes 0.
- Hat rolls: 0.7 Barrel / 0.6 Mine, one RNG call and one `HatOff` per tossed or killed victim, both
  at zero reachability today. Eight brushes declare a hat; a boar's "hat" is fur (deferred-arms
  report:96-99).
- Noise splats cover 480 px (Barrel) and 380 px (Mine) at amount 1.2, both absent.
- Ice harm covers `radius*1.1` (77 px Barrel, 50.6 px Mine) at 1.6/0.25, both absent.
- Deep water cuts damage and push to 0.4 and rewrites the toss fields; neither prop blast does this
  today, so wet damage is 2.5x too high.

## Closing notes

Nothing was edited, built, captured or committed. All bundle line numbers were read from
`docs/research/assets/c3e6031.pretty.js` in this session; all port line numbers from the current
`src/` tree. The `explode` hat arm described as deferred in
`2026-12-16-deferred-arms-feasibility.md:60-68` is already live at `src/sim/explosion.rs:176-187`;
only its Barrel/Mine reachability remains, which is what this audit establishes.
