# 2026-12-16 — feasibility of row 58's three remaining deferred arms

Implementation of `docs/briefs/2026-12-16-row58-residuals-feasibility.md`. Bundle references are
line numbers in `docs/research/assets/c3e6031.pretty.js` (`c3`). Port references are current `src/`
lines at `86bd19b` (HEAD: `fix: Mine arming fuse and blast-driven chain-arm follow the bundle`).
Read-only: no source edits, no build, no captures, no commits, no pushes. House rules kept: `rg`,
`fd`, `read`, no `python3`, no sleep-and-wait on shells.

## Verdict at a glance

| Arm | Bundle | Port | Verdict |
|---|---|---|---|
| Barrel triggers | `c3:18086-18097`, `:18098-18154`, `:18155-18263` | `Terrain::hp = 45` present but unused; instant touch within 8 px and instant shot | **large/deferred** for the full trigger set; one bounded slice exists (fuse side table, clone of `mine_fuses`) |
| Blast-flung peels | `c3:11182`, module 1075 `:102-118` and `:46-99`, pool `:160-162`, `:208-277` | static Banana footprint, `afloat` flag, unit-on-peel slip only | **large/deferred** — needs a peel motion layer (position/velocity/spin/cool) and a draw path |
| Physical flying-hat pool | `c3:11160-11163`, `:11284-11312`, pool `:2556-2609`, draw `:27135-27193` | `Unit::hatless`, `HatOff`, `SnapMotion::hatless`, draw skip, corpse bit all live | **large/deferred** as a standalone arm — needs a sim effect pool plus a battle draw path; shares that missing infrastructure with the peel arm |

Two corrections to the brief's wording, both load-bearing for the verdicts:

1. `c3:11182` is not a blast that *slips units*. `Object(k.a)` is module 1075's export `a`, the
   function `j` at `c3:102-118`, and it **flings the peels themselves** away from the blast centre.
   The unit slip is the separate `E` pass at `c3:46-99`, which runs every tick on bodies standing
   on a peel. Implementing `k.a` therefore needs peel motion state, not a new slip trigger.
2. The brief's "2.1–4.9 s fuse" is not a literal roll. `S()` (`c3:18255-18263`) sets
   `aimY = t.time + 3.5`, a **fixed** 3.5 s. The `rng.range(0.6,1.4)` multiplier belongs to `A()`
   (`c3:18249-18254`): burn 1.3 → 0.78–1.82 s, damage 0.15 → 0.09–0.21 s, landing
   0.045 → 0.027–0.063 s. 2.1–4.9 is `3.5 × range(0.6,1.4)`, which the bundle never computes.

---

## 1. Barrel triggers

### Bundle behaviour, constants, state, timing and RNG

Descriptor and body (`c3:18086-18154`): `radius 70, damage 110, minFalloff 0.2, push 260,
stun 0.6, noiseRadius 480, tossUp 540, tossSpeed 230, tossFrom 0.3, hatChance 0.7`. The Barrel is
a **unit** with `maxHp 45`, `radius 9` (jitter 0.03), `mass 40`, `density 2`, `conductivity 2`,
`flammability 0.9`, `brushSpacing 19`, `prop: true`, `Mindless`, `subState` initialised to 0.

Four fuses arm it, all converging on `subState = 1` and `timer`:

| Trigger | Bundle line | Fuse |
|---|---|---|
| Burn (`burn > 0`) | `:18161` | `A(t,i,1.3)` = `1.3 × rng.range(0.6,1.4)` = **0.78–1.82 s** |
| Own speed `> 60` | `:18165-18166` | `S()` → `aimY = time + 3.5`, prone, `vx/vy = 110 × dir`, dust puff (`:18255-18263`) |
| Ram: closing `v × mass ≥ 420` ground, `≥ 150` air/stun | `:18178-18190` | `S()` → fixed **3.5 s** |
| Damage that would kill (`hp ≤ 0`) | `:18220-18223` | `hp = 1`, `A(t,i,0.15)` = **0.09–0.21 s** |
| Landing impact `> 200` | `:18245-18247` | `A(t,i,0.045)` = **0.027–0.063 s** |
| Punctured by shot / arrow | `:18235-18244` | `aimY = time + (penetrating ? 4.5 : 9)`, `aimX = 2 / 1` |

Ram detail (`c3:18167-18190`): grid query radius `9 + gridH + 2`, at most 16 results; skip self,
dead bodies and `z > 2.5 × 9 = 22.5 px`; `air = z > 0 || vz > 0 || stun > 0`; a prop that is not
airborne is skipped; touch gate `dist ≤ 9 + otherRadius + 2`; closing speed
`v = (vx·(barrelX−otherX) + vy·(barrelY−otherY)) / dist` must be positive and its momentum must
clear 420 (ground) or 150 (air/stun). `onPunctured(t,i,e,n)` receives `e = shot flag` and
`n = projectile penetration > armour at impact` (`c3:6362`, `:6377`): arrows (`e=false`) always
arm, shots only when `rng.next() < 0.6`, and only while `aimY ≤ time`. `A()` takes the *shorter*
of an existing and a new timer (`:18252-18253`).

While `time < aimY` the barrel leaks oil (`:18192-18209`): prone pours at
`x ± 9×1.4 + 2×rng.signed()`, `y + 2×rng.signed()`, quantity `40/3.5 × c.a`; upright pours at
`rng.next() × 2π`, offset `0.6 × 9`, `+0.3 × 9` in y, quantity `(40/9) × max(1,aimX) × c.a`.
Fuse expiry (`:18210`) sets `hp = 0`; `onDeath` (`:18224-18234`) pours 8 oil dots
(`angle = o/8 × 2π + 0.6 × rng.next()`, `r = 22 × rng.range(0.3,1)`, quantity `6/8`) and calls the
explosion with the descriptor above. There is no oil field in this port
(`docs/reports/2026-12-16-deferred-arms-feasibility.md` §6, `src/sim/motion.rs:172-174`), so all oil
arms are inert here.

### Port state and consumers

- `src/sim/terrain.rs:37-48` `Terrain { kind, pos, radius, hp, shape, afloat }`;
  `src/sim/terrain.rs:121-126` sets Barrel `maxHp = 45`; `src/sim/spawn.rs:356` writes it. Nothing
  in `src/sim` reads or decrements a terrain's `hp` (only two test files set it).
- `src/sim/blasts.rs:25-59` `apply_barrels`: detonates on the first pass when any `alive` unit with
  `!airborne()` (`src/sim/unit_impl.rs:34-36`: `z > 0 || vz > 0`) satisfies
  `contains_inflated(pos, 8.0)`, plus chained barrels within `BARREL_BLAST_RADIUS = 70`. No hp,
  burn, momentum, prone, `subState`, `timer` or `aimY`.
- `src/sim/projectile_step.rs:84-125` finds a barrel along the segment and
  `src/sim/blasts.rs:134-168` `apply_barrel_shot` detonates it immediately; no 60 % shot gate and
  no 4.5/9 s fuse.
- `src/sim/specials_blast.rs:104-120` already routes Barrel through `explosion::explode` with the
  exact descriptor, so the **blast** half is done. Only the trigger half is deferred.
- Adjacent state that would be reused: `src/sim/mine_state.rs:1-119` is the proven pattern for a
  side table keyed by prop centre (`World::mine_fuses`, `src/sim/world.rs:21-24,95`), with
  `arm`/`forget`/`prune`/`tick_fuses/nearest_unarmed` and `SIM_DT = 1/60`.

### State delta and consumer list

Full trigger parity needs, beyond a `barrel_fuses: Vec<(Vec2,f32)>` table:

- per-barrel `prone`, `heading`, `vx/vy` (the bundle slides a knocked barrel at 110 px/s), i.e.
  making a static terrain body movable;
- an hp write path from `damage::apply_blast` / melee / fire into `Terrain::hp`, and a burn flag on
  terrains (`src/sim/fire.rs` only burns units);
- projectile penetration and armour at impact (`src/sim/projectile_step.rs`, `src/sim/projectile.rs`);
- an oil field for leak/death/ignite arms (absent, inert).

Consumers: `src/sim/world.rs`, `src/sim/blasts.rs`, `src/sim/terrain.rs`, `src/sim/projectile_step.rs`,
`src/sim/damage.rs`, `src/sim/fire.rs`, `src/sim/snapshot_rebuild.rs`, and `src/sim/explosion.rs`.
That is a movable-prop model plus two new world fields, not a field addition.

### Reachability and size

Bounded by painted Barrel count: brush spacing 19 in the bundle (`:18131`), port stamp spacing
`2 × radius = 18` (`src/sim/terrain.rs:145`), so a 400 px stroke paints roughly 22 barrels. Each
ram query touches at most 16 bodies; each blast chains barrels within 70 px. A fuse table adds
one `(Vec2,f32)` per armed barrel, the same cost shape as `mine_fuses`. The behavioural delta on
the common path is 0.09–3.5 s of warning before a blast that is currently instantaneous; the
visual delta is a moving/leaking barrel, which the port cannot draw without new motion state.

### Verdict

**Large/deferred** for the full trigger set: missing state is named above (barrel position/velocity/
prone, terrain hp write path, terrain burn, projectile penetration, oil field). There is no single
unit bool that closes this arm, and the oil arms are inert.

Bounded first slice, if a partial improvement is wanted: replace instant touch with a fixed 3.5 s
fuse using a `barrel_fuses` table cloned from `mine_state.rs`, and keep shot detonation delayed by
the same table. Sketch:

1. `src/sim/world.rs:24` add `pub barrel_fuses: Vec<(Vec2,f32)>`, init at `:95`.
2. `src/sim/blasts.rs:25-59` gate the touch branch on `mine_state`-style `arm(w, c, 3.5)` and a
   `tick_fuses` step that removes the terrain and calls `specials_apply::barrel_death` only on
   expiry; keep the 70 px chain.
3. `src/sim/blasts.rs:134-168` route the shot through the same `arm` instead of an immediate call.
4. `src/sim/snapshot_rebuild.rs` drops the table on rebuild, as it does for `mine_fuses`.

Failing test (new `src/sim/barrel_fuse_tests.rs`, using `src/sim/mine_test_util.rs`): place one
Barrel terrain and one body at 8 px; call `apply_barrels(w)` once and assert the barrel is still
present with `fuse == Some(3.5)`; advance `w.time` by 3.5 s and assert the terrain is gone and one
blast/sound was recorded. The old code fails on the first assertion because it detonates on the
first pass. This slice changes timing only and does not claim trigger parity; the PARITY text
should stay `differs`.

---

## 2. Blast-flung peels (`c3:11182`)

### Bundle behaviour, constants, state, timing and RNG

`Q` calls `Object(k.a)(t, e, n, l.radius)` at `c3:11182` (inside the comma expression at
`:11180-11184`, so it runs for **every** blast, not only plasma ones) when `t.peels.count > 0`.
`k = n(1075)` (`c3:10973`), and `k.a` is `j` at `c3:102-118`:

- reach `c = blastRadius × 1.2` (`O = 1.2`, `:100`);
- for each alive peel at `(x,y)`, `d = hypot(x−blastX, y−blastY)`; when `d < c`, normalize away
  from the blast centre (`d < 0.001` → one `rng.next() × 2π`), then
  `fling(peel, dirX, dirY, 420 × (1 − d/c))` (`_ = 420`, `:101`).

Pool (`c3:160-162`, `:163-277`): capacity 1024, peel collision radius 6, spacing 40 × 34.64;
per-peel `x,y,vx,vy,angle,cool,afloat,alive`. `fling` (`:248-250`) adds `dir × speed` to velocity;
`step` (`:251-277`) damps velocity by `1 − 4 dt` dry and `1 − 12 dt` afloat (at 60 Hz: 0.933 and
0.8 per tick), clamps at walls (zeroing velocity), spins `angle += (speed/170) × 12 × dt`, and
 zeroes below `speed² < 25`. The flung peel can later slip a body via the `E` pass (`:46-99`):
speed ≥ 20, within peel radius + body radius, body grounded, not leaping/climbing, non-prop and
not aquatic in deep water; kick 170 px/s, `stun = 0.9`, `0.6 × rng.signed()` angle jitter, `Slip`
sound. The renderer takes the peel's `angle` as `v_extra` (`c3:22209`, `PEEL_HALF = 16`,
`PEEL_AFLOAT = 20`), so a flung peel visibly spins and mirrors as it lies.

### Port state and consumers

- `src/sim/terrain.rs:37-48` Banana terrain carries only `pos`, `radius 16`, `hp`, `shape` and
  `afloat`; `src/sim/terrain_peel.rs:1-33` models only the float transition and one splash.
  Its own comment: "The peel's own drift is not modelled - a Banana terrain body stays where it
  was painted."
- `src/sim/terrain_hazards.rs:123-131,174-177` checks bodies standing on a non-floating peel and
  calls `specials_apply::peel_slip` (`src/sim/specials_split.rs:108-...`, stun 0.9 + reverse). This
  is the `E` pass; it needs no motion state and is already present.
- `src/sim/explosion.rs:196-198` currently calls only `mine_state::chain_arm` after the unit loop;
  there is no peel call. Peels are also edited directly by editor strokes and rebuilt by
  `src/sim/snapshot_rebuild.rs`, so any motion state must be reconciled on those paths.

### State delta and consumer list

Needed: a peel motion layer over Banana terrains — `vx`, `vy`, `angle`, `cool` per peel, a per-tick
step that mutates `Terrain::pos`, damps by 0.933/0.8, clamps to solids and world bounds, and spins
`angle`; drawing must consume `angle` instead of the current static orientation. Call site: one
`fling_peels(w, center, radius)` in `explosion::explode` after `chain_arm`, with one RNG draw only
when a flung peel is exactly at the blast centre. Consumers: `src/sim/world.rs` or `terrain.rs`,
`src/sim/explosion.rs`, a new peel step (alongside `src/sim/terrain_peel.rs`),
`src/battle/terrain_layer_props.rs` / `src/battle/terrain_layer.rs`, `src/sim/snapshot_rebuild.rs`
and editor stroke paths. This is a new per-prop simulation with a render channel, not a bool.

### Reachability and size

Reach is `radius × 1.2`: Barrel 84 px, Mine 55.2 px, Grenadier 60 px. A peel at the centre gets
420 px/s, tapering to 0 at the reach; dry damping `e^{-4t}` gives about `420/4 ≈ 105 px` of dry
travel in the first second and an initial spin of `(420/170) × 12 ≈ 29.6 rad/s` (about 4.7 turns/s);
afloat damping `e^{-12t}` gives about 35 px. With our Banana stamp spacing `2 × 16 = 32`, a peel
stroke across a blast can put several peels inside 84 px, so the effect is visible whenever a
barrel/mine/grenade goes off near a peel. Cost is one small loop per blast plus one step per peel
per tick, capped by the number of painted peels (bundle cap 1024); the expensive part is the new
position/angle plumbing through sim, snapshot and draw.

### Verdict

**Large/deferred.** Missing state named: per-peel `vx,vy,angle,cool`, a step pass with wall clamp
and damping, an angle-bearing draw path, and snapshot/editor reconciliation. The arm cannot be
closed by a slip-trigger change because the bundle does not trigger a slip here — it flings the
peel; the existing `E` slip pass is already correct for a peel that reaches a body.

Note for scheduling: this arm and the flying-hat arm below need the *same* missing infrastructure
(a sim-side pool of moving prop/effect records published to a battle-side draw with an analytic
motion curve). One generic "flying props" pool would close both; two separate implementations
would duplicate it. They should be scheduled together, not taken as independent next steps.

---

## 3. Physical flying-hat pool (`c3:11299-11311`)

### Bundle behaviour, constants, state, timing and RNG

`At(t,e,n,o,r=1)` (`c3:11284-11312`): return unless `look.hat` is set and `hatless[e] !== 1`; set
`hatless = 1` and emit `HatOff` at volume `r`; then roll, in order,
`rng.range(0.7,1.3)` (scale `h = 110 × r × roll`), `0.5 × rng.signed()` (lateral `d`), one
`rng.next()` **only when** `|n| ≤ 0.2` (fallback direction), `rng.range(0.8,1.2)` (up velocity
`300 × √r`), `rng.range(0.6,1)` (spin `±14`). Horizontal velocity is
`m = (n − o·d)·h + 0.5·vx_e`, `y = (o + n·d)·h + 0.5·vy_e`; the spawn is
`hats.add(x_e, y_e, z_e + 2.2·radius, radius, m, y, 300·√r·rng(0.8,1.2), ±14·rng(0.6,1),
shape, color, time)`. Constants `yt = 110`, `wt = 300`, `xt = 14`, `kt = 2.2` at `:11280-11283`.
Pool (`c3:2556-2609`): fixed ring buffer, default capacity 256, fields
`x,y,z,size,vx,vy,vz,spin,shape,color,time`, no per-frame physics step.

Draw (`writeHats`, `c3:27135-27193`): lifetime 2 s, gravity `g = 900`, ground height `0.35 × size`;
`z(t) = z₀ + vz·t − 450·t²` until landing time `m = (vz + √(vz² + 2g(z₀−l)))/g`, then one bounce
with coefficient 0.3 over `2v/g`, then spin snaps to multiples of π over 0.12 s; alpha fades over
the last 0.6 s. Effect shape 15 (`c3:22209`) draws the headgear with `beanHeadgear` at
`HAT_C = (0,−2.2)`, quad `HAT_EXTENT = 1.8` body radii, `v_extra` = source unit shape, `v_color` =
palette colour; a shadow is pushed at ground level while airborne. `At` is also called on a Giant
hurl (`c3:21818`) and from the blast roll (`c3:11163`).

### Port state and consumers

Live: `src/sim/unit.rs:133-137` `hatless`, `src/sim/explosion.rs:179-194` the one RNG roll and
`Sfx::HatOff`, `src/sim/snapshot_motion.rs:40-43`, `src/battle/field.rs:166-169`,
`src/visuals/motion.rs:74-81`, `src/visuals/draw.rs:82-83`, `src/visuals/layer_rules.rs:35-36`,
and the corpse bit at `src/battle/effects/headgear.rs:105-124` / `src/battle/effects/draw.rs:154`.
`src/audio/{catalog.rs:29,route.rs:163}` already route `HatOff`. `explosion.rs:181-182` states the
gap explicitly: "only its state half is kept, the physical flying-hat pool (`t.hats`,
`:11299-11311`) has no counterpart." There is no `hats` record in `src/battle/effects/pool.rs` and
no flying-hat draw in `src/battle/effects/draw.rs`; the existing headgear art is in
`src/battle/effects/headgear.rs`.

### State delta and consumer list

Needed: a bounded ring pool of `(x,y,z,vx,vy,vz,spin,shape,color,time)` records fed by
`explosion::explode` (and optionally the Giant hurl path), advanced or evaluated analytically, plus
a draw call using existing `headgear::Gear` art and a ground shadow. Consumers: `src/sim/world.rs`
(or a parallel `World::hats` request pool like `dust`/`blasts`), `src/sim/explosion.rs`,
`src/battle/effects/spawn.rs` or `state.rs` (publish), `src/battle/effects/pool.rs` / `draw.rs`
(render), and `src/sim/snapshot_rebuild.rs` (clear on rebuild). No change to `Unit::hatless`, the
live draw skip, or the corpse bit: those are already correct.

### Reachability and size

The roll is one RNG draw per tossed or killed hatted body inside a blast, at 0.6 (grenade,
`c3:4891`), 0.7 (barrel, `:18096`), 0.2 (plasma kills, `:19134`) and 0.6 (mine, `:20051`). Eight
brushes declare a hat; boar fur uses the same bit. Each knock-off adds 4–5 more RNG draws and one
pool record. The hat leaves at 240–360 px/s upward and ~77–143 px/s horizontally, apex roughly
30–72 px above the 2.2-radius head height, lives 2 s, and fades in the last 0.6 s. Pool capacity
256; a single multi-kill blast can spawn a handful. Reach is therefore common in a fight, while
the cost is the new effect pool and draw path.

### Verdict

**Large/deferred** as a standalone arm: unlike the earlier hat *state* arm, this needs a new
sim→battle effect channel and a draw path. Once a generic flying-props pool exists (see arm 2), the
`At` call site is small (4–5 RNG draws plus one `add`) and the draw can reuse `headgear.rs` art;
the pool is the blocker, not the physics.

Failing test once the pool exists (extend `src/sim/barrel_mine_blast_tests.rs:56-79`): place a
hatted Soldier in a tossing blast with `hat_chance = 1.0`, call `explosion::explode`, and assert one
hat record with `vz > 0` and `shape` equal to the unit's shape, in addition to the existing
`hatless` and `HatOff` assertions; the old code fails on the record assertion because no pool
entry is created.

---

## PARITY text proposal (no status or count change)

Row 58 stays `differs` / accepted divergence; bucket 58 stays accepted divergence; no new row;
the summary counts stay 81 match / 36 differs / 1 missing / 6 invented. Only wording changes.
Current row 58 ends with "Still accepted divergence with lines: the physical flying-hat pool
`t.hats` ... `peel slip from blasts` ... stay deferred". Replace that trailing sentence with:

> Still accepted divergence with lines: the physical flying-hat pool `t.hats`
> (`c3:11284-11312`, `:2556-2609`, `:27135-27193`) has no counterpart; only the `hatless` bit,
> `HatOff` and the corpse ghost bit are live. The Barrel's self-speed, ram (closing momentum 420
> ground / 150 air-stun, `:18178-18191`), shot (`:18235-18244`, 4.5/9 s at 60 % for shots), burn
> (`:18161`) and hp/landing fuses are replaced by an instant `8 px` touch; `S()` sets a fixed 3.5 s
> (`:18255-18263`), not a 2.1–4.9 s roll, and `Terrain::hp = 45` is present but unused.
> Blast-flung peels (`c3:11182`, `:102-118`, reach `radius × 1.2`, speed 420) have no peel
> velocity/spin state, only the static Banana footprint and its `afloat` flag; the unit-on-peel
> slip pass is already live. All three stay deferred; bucket accepted divergence.

Replace the bucket 58 tail "Still deferred: the Barrel ram/shot/burn fuses behind the touch
trigger, peel slip from blasts and the flying-hat pool" with:

> Still deferred: the Barrel ram/shot/burn/hp fuses behind the instant touch trigger, blast-flung
> peels (no peel motion state) and the physical flying-hat pool (only the `hatless` bit is live).

## Closing notes

- No source file, brief, PARITY row or bucket was edited by this lane; nothing was built, captured,
  committed or pushed. This report is the only artefact.
- Scheduling summary: none of the three arms is a one-bit change like the earlier hat/eye-shot
  arms. The closest bounded next step is the Barrel fuse table (a direct clone of the proven
  `mine_fuses` pattern); the peel-fling and flying-hat arms share one missing effect-pool
  infrastructure and should be landed together if either is taken.
- The two brief-word corrections above (peel fling vs unit slip; fixed 3.5 s vs 2.1–4.9 s) are the
  only places where the brief's description differs from the bundle lines.
