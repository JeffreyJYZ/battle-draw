# 2026-12-16 — feasibility of the remaining deferred arms (read-only)

Implementation of `docs/briefs/2026-12-16-deferred-arms-feasibility.md`. Bundle references are
line numbers in `docs/research/assets/c3e6031.pretty.js` (`c3`). Port references are current
`src/` lines on branch `fix/chip-eye-dart` at `2b3c933`. No source edits, no build, no captures, no
commits, no pushes.

## Verdict at a glance

| Arm | Bundle | Port | Verdict |
|---|---|---|---|
| Hat knock-off (row 58) | `c3:11160-11163`, `:11284-11312` | `hat_chance` descriptor only; no unit bit | **bounded — implement next** (one unit bool + one blast roll + one draw skip; flying hat deferred) |
| Live meat ramp (row 44) | `c3:13959`, `:15502`, `:27633-27636` | `Corpse::meat` exists; banked 1→0 in one step | **large/deferred** (rat-bite feeding loop and held corpse lifetime are missing) |
| Arrow perch redirect | `c3:3857-3860` | 0.6 roll consumed, no target | **large/deferred** (unit-valued perch host + tree damage target missing) |
| Arrow eye-shot blind | `c3:3885-3894`, consumers `:6056-6059`, `:21612-21621`, `:21847-21853`, `:16992`, `:6676` | damage + target clear only; no blind state | **bounded — implement next** (one unit bool + sight gate + no-target wander; cosmetic marker optional) |
| Stuck-arrow decal | `c3:3911`, `:26966-26994` | none | **large/deferred** (new decal pool + arrow art + draw path) |
| Oil ignition | `c3:3581-3586`, `:3913` | none; `motion.rs:172-174` says no oil field | **large/deferred/inert** (no oil field to ignite) |
| Flame cell padding | `c3:3612`, `:3642` | `projectile_flame.rs:24`, `:45-47`, `projectile_hit.rs:57-84` | **inert — already implemented** |
| Alight flip | `c3:1986`, `:22397`, `:3644-3661`, `:12708`, `:28130` | flame push uses target `burning`; damage zeroed | **large/deferred** (projectile `alight` and unit `kindled` flags missing) |

---

## 1. Row 58 — hat knock-off

### Bundle behaviour and state (`c3:11103-11205`, `:11284-11312`)

`Q` is the shared blast applier. For each live body inside `radius + bodyRadius`, after `T()`
(harm), after the toss-or-shove arm, and after the possible zero-distance direction roll, it
evaluates at `c3:11160-11163`:

```text
if (tossed || victim.hp <= 0)
    && rng.next() < (blast.hatChance ?? 0)
    then At(t, victim, dirX, dirY, 0.6 + falloff)
```

`A` (tossed) is `tossUp !== undefined && falloff * shieldMult >= (tossFrom ?? 0)` (`:11147-11149`),
so the roll fires on a toss **or** on a corpse, never on a plain push of a living body. The roll is
one `rng.next()` per eligible victim, after the harm and movement RNG. `At` (`:11284-11312`) then:

- returns unless `def.look.hat` is truthy and `unit.hatless[e] !== 1` (`:11289`);
- sets `hatless[e] = 1` and emits `HatOff` (`:11290-11291`);
- consumes `rng.range(0.7,1.3)`, `rng.signed()`, then `rng.range(0.8,1.2)` and `rng.range(0.6,1)`,
  plus one more `rng.next()` only when `|dirX| <= 0.2` (`:11292-11307`);
- pushes a physical hat into the `hats` pool with position, velocity, spin, shape id and palette
  colour (`:11299-11311`).

Descriptors carrying `hatChance`: Grenadier grenade `Ee` 0.6 (`c3:4881-4892`), Barrel 0.7
(`:18086-18097`), Mage plasma `F` 0.2 (`:19127-19136`, no `tossUp`, so the roll is corpse-only),
Mine 0.6 (`:20041-20052`).

Consumers of `hatless`: the live shader packs `shape + 64` into `v_shape`
(`:22209`, comment "Shape id (0..63) + 64: it's lost its hat") and `bean()` suppresses headgear;
the ghost snapshot at `:15487` carries `hatless` into the ghost record and `:27239` packs
`shape + (hatless ? 64 : 0)`; the knocked-off hat is drawn as effect shape 15 (`:22209`,
`beanHeadgear`), and the ghost shape-16 branch hides its hat on `(kind & 64) != 0`.

### What the port has

- `Blast::hat_chance` (`src/sim/explosion.rs:47-49`) is carried but never read; the toss arm at
  `explosion.rs:153-168` deliberately says "the hat roll is deferred: no hat state exists here".
- `GRENADE_HAT_CHANCE = 0.6` (`src/sim/specials.rs:92`, pinned at `:160`); the descriptor built at
  `src/sim/projectile_expire.rs:105-109` gives the grenade 0.6 and plasma **0.0** (bundle plasma is
  0.2). `ProjectileDef::hat_chance` (`src/sim/projectile_def.rs:46-49`) is an extracted key only;
  its Mage value 0.2 is pinned at `src/sim/attack_fire_flame_tests.rs:32-35`.
- Barrel and Mine blasts do not use `explode` at all: `src/sim/specials_blast.rs:105-132` (`blast`
  with no toss/hat) and `src/sim/blasts.rs:67-79` (mine damage loop). So neither 0.7 nor 0.6 is
  reachable today.
- No per-unit hat bit. `Unit` (`src/sim/unit.rs:60-174`) has no `hatless`/`singed`. The renderer's
  live headgear comes from catalogue layers; `src/visuals/draw.rs:102-118` skips layers only for
  skeletal/undead/point cases, never for headgear. `src/battle/field.rs:166-168` sets
  `naked: false`, and `src/visuals/motion.rs:74-77` documents the unpublished fur/hat bit. The
  corpse path has a *substitute*: `src/battle/effects/headgear.rs:105-124` maps `kind | 64` from
  `burning > 0.0` only, and `src/battle/effects/draw.rs:154` feeds it that value. `HatOff` already
  exists in the audio catalog and is routed (`src/audio/catalog.rs:29`, `:76`;
  `src/audio/route.rs:163`).

### State delta and every consumer

Add one `Unit::hatless: bool` (init in `src/sim/unit_mk.rs:41` area and `src/sim/spawn_unit.rs:45`
area). Consumers that must change: `explosion::explode` (set + sound), `SnapMotion`
(`src/sim/snapshot_motion.rs:17-72`) plus its builder `src/sim/snapshot_rebuild.rs:72-104`,
`src/battle/field.rs:148-168` (publish into `visuals::Motion`, which needs a new field beside
`naked` at `src/visuals/motion.rs:74-77`), `src/visuals/draw.rs:102-118` (skip `Hat`/`HatCone`
layers, tags named in `src/visuals/desc.rs:30-56`), and
`src/battle/effects/headgear.rs:116-123` / `src/battle/effects/draw.rs:154` (OR the bit into the
corpse's kind). The physical flying hat pool (`t.hats`) has no counterpart and is the one piece
that stays deferred.

### Reachability and behavioural size

The roll is 1 RNG call per tossed or killed victim inside the blast; the natural rates are 0.6
(grenade, `:4891`), 0.7 (barrel, `:18096`), 0.2 (plasma kills, `:19134`), 0.6 (mine, `:20051`).
A Grenadier's death drop itself is only a 25% roll (`src/sim/specials_blast.rs:23`), so a
Grenadier death yields a hat roll with probability ~0.25 × the chance of an eligible victim.
Eight brushes declare a hat (Soldier, Grenadier, Roman, Sniper, Archer, Mage, Knight, Ninja —
`src/battle/effects/headgear.rs:113-115`); a boar's "hat" is fur, so the same bit strips it. The
minimal implementation adds one RNG call per eligible victim and one sound; the bundle's `At`
adds 4–5 more RNG calls and one pooled entity.

### Verdict: bounded — implement next

Sketch (small state, no new system):

1. `src/sim/unit.rs` near `:132`: `pub hatless: bool`; init false in `unit_mk.rs` and spawn path.
2. `src/sim/explosion.rs:153-168`: after the toss/knockback arm, replicate
   `(tossed || !w.units[k].alive) && w.rng.next_f32() < b.hat_chance`, set `hatless = true`, emit
   `Sfx::HatOff` via `w.sounds.emit_source` at the unit position (catalog entry already exists).
   Keep the RNG call after movement so the order matches `c3:11160-11163`.
3. Publish: `SnapMotion::hatless` (`src/sim/snapshot_motion.rs`), set it at
   `src/sim/snapshot_rebuild.rs:72-104`, copy at `src/battle/field.rs:148-168` into a new
   `visuals::Motion::hatless` beside `naked` (`src/visuals/motion.rs:74-77`).
4. Draw: in `src/visuals/draw.rs:102-118`, skip `PartKind::Hat | PartKind::HatCone` layers when the
   flag is set. In `src/battle/effects/headgear.rs:116-123`, accept the bit (or pass `hatless ||
   burning > 0.0`) so a hatted death after a knock-off draws bare.
5. Small follow-on, not part of the first wave: route Barrel/Mine through `explosion::explode`
   with descriptors carrying 0.7/0.6, and give plasma its bundle 0.2 at
   `src/sim/projectile_expire.rs:105-109`.

Failing test (extend `src/sim/specials_blast_fix_tests.rs:42-85`): place a Soldier within reach of
a tossing `Blast { hat_chance: 1.0, .. }`, call `explosion::explode`, and assert `w.units[0].hatless`
is true, that the last `w.sounds` record is `Sfx::HatOff`, and that `specials_blast_fix_tests.rs`'s
existing near/far split still tosses only the near body. A draw test in
`src/visuals/tests/` should assert the Hat layers disappear while body/eye layers remain. The old
code fails on the first assertion because the field and the roll do not exist.

---

## 2. Row 44 — live meat ramp

### Bundle behaviour and state

- Ghost pool stores the meat counter: `meat[v] = c * size²` with `c = 0.3`
  (`c3:15396`, `:15502`), so a Soldier's `r = 8.63` starts at `0.3 × 74.5 ≈ 22.3` meat units.
- The Rat brain bites at `c3:13959`: `meat[s] -= 1`, and `meat[s] <= 0` sets `eaten[s] = 1`.
  It also heals the eater by `+1.5` HP (`:13960`) and arms a cooldown
  `M × rng.range(0.8,1.25)` with `M = 0.35` (`:13821`), i.e. **0.28–0.44 s per bite**, and emits
  a `Strike` sound on 25% of bites (`:13963-13970`). The same condition `meat > 0 && !eaten &&
  !raised && colony == 0 && (scavenged || kept)` gates whether the corpse is food (`:14119-14127`).
- Renderer at `c3:27632-27636`: `I = c × size²`, `H = I > 0 ? min(1, meat/I) : 1`, and
  `C = (1 - max(0,(e - 0.75)/0.35)) × (0.3 + 0.7H)`. `Zt = 1.1 s`, `Jt = 0.35 s` (`:25036-25038`).
- A claimed/kept/scavenged corpse is drawn indefinitely and its time term is frozen at `e = 0.75`
  (`c3:27205-27219`), so **H alone** sets its alpha while it is being eaten. Colony bank
  (`se`, `:4419-4428`) sets `eaten = 1` but does not rewrite `meat`, so a colony-claimed body
  leaves H at whatever the rats left it; a banked ghost stops drawing at `:27210`.

Consumers: `meat` is read by `R()` (`:14121`) and `writeBody` (`:27633`); `eaten` by the bank
(`:4425`), the rat bite (`:13959`) and the draw gate (`:27210`).

### What the port has

`Corpse::meat` and `meat_fraction()` (`src/sim/corpse.rs:14-18`, `:54-63`) and the exact fade law
`0.3 + 0.7H` (`src/battle/effects/body.rs:163-173`, constants at `:167-168`) already exist, with
pins at `src/battle/effects/body_tests.rs:132-148` and `src/sim/colony_carry_tests.rs:46-62`.
The effect refreshes `H` from the sim every frame (`src/battle/effects/state.rs:114-122`; field at
`src/battle/effects/kinds.rs:96-103`; death publish at `src/battle/effects/spawn.rs:128-139`). But
`bank()` writes `meat = remaining_meat(worth, worth) = 0` and `eaten = true` in **one step**
(`src/sim/colony_carry.rs:92-106`, reached from `:50-51` once the full hauler crew arrives). There
is no bite-in-place loop, no `+1.5` HP heal, and no rat/scavenger meat consumer anywhere in
`src/sim`. The death-effect pool is a fixed 512 slab with `ttl = 1.55 s`
(`src/battle/effects/pool.rs:14-18`), and `fade` returns 0 by `age = 1.1 s`
(`src/battle/effects/body.rs:59`), so a corpse has no held, H-only visible phase at all.

### State delta and every consumer

Full parity needs: a rat/scavenger "food" brain path that decrements a per-ghost meat counter and
heals the eater on a 0.28–0.44 s cooldown; a claim/kept/scavenged state that keeps the corpse
visible with the time term clamped; and the removal of the one-step `meat = 0` write on colony
bank. Consumers: `src/sim/corpse.rs`, `src/sim/colony_carry.rs:92-106`, the ant and rat brains,
`src/battle/effects/spawn.rs:128-139`, `src/battle/effects/state.rs:114-122`,
`src/battle/effects/body.rs:170-173`, and the pool TTL at `src/battle/effects/pool.rs:18`. That is
a food-model change plus a presentation-lifetime change, not a field addition.

### Reachability and behavioural size

With the bundle numbers: a Soldier body needs ~22 bites; one rat empties it in ~6.2–9.8 s, but a
non-claimed corpse is drawn for only `1.1 s`, during which at most ~2.5–4 bites land and H falls
to about 0.84–0.89, moving alpha from 1.0 to only ~0.89–0.92. The dramatic `0.3` floor is only
seen on a claimed/kept corpse whose time fade is frozen; the port has neither that state nor the
lifetime, and its colony bank empties the body immediately. So the visible ramp the bundle shows
is small in a normal fight and the supporting machinery is large.

### Verdict: large/deferred

Missing state named: (a) a rat/scavenger bite loop with per-ghost meat decrement and `+1.5` heal
on a `0.35 × range(0.8,1.25)` s cooldown; (b) a held-corpse flag keeping the effect alive and
pinning its age at `0.75 s`; (c) removal of the one-step bank's `meat = 0`. A time-based cosmetic
ramp would be easy but would not be the bundle's H, so it would create a new divergence rather
than close this one.

---

## 3. Row 4 — arrow perch redirect

### Bundle

At `c3:3857-3860`, after choosing the nearest body at the arrow's end point: if that body has
`climb > 0.5` and `rng.next() < 0.6`, compute `t = perch[l] - 1` and, when
`isCurrent(t, perchGen[l])`, replace the victim with `t`. The perch slot is a **unit** index
(the tree unit) with a generation guard, so the arrow hits the tree the climber is holding, not the
climber. `perch` is cleared on dismount/transfer (`c3:11313-11321`) and the tree's `onPunctured`
runs when a prop is struck (`:3864-3877`).

### Port

`src/sim/projectile_arrow.rs:41-64` resolves `at_point` and immediately applies damage; the roll
is already burned at `:45-46` as `_perch_roll` (`climb > 0.5 && perch > 0 && rng < 0.6`) so the
RNG order matches, but the result is discarded because `src/sim/stance.rs:38-42` defines `perch`
as a **terrain index + 1**, not a unit. A missed arrow that lands on a Tree/Barrel terrain takes
the prop arm at `src/sim/projectile_arrow.rs:79-84`; trees are `TerrainKind::Tree` with no HP and
no `onPunctured`.

### State delta, reach, verdict

Missing state: a unit-valued perch host (plus host generation/`isCurrent`) or a parallel map from
terrain tree to a damageable host, and a damage target for that host. Consumers would be
`src/sim/stance.rs`, `src/sim/stance_perch.rs:67-169`, `src/sim/projectile_arrow.rs`, and the
damage/prop path. Rate: 60% of arrows that actually hit a live climber with a current perch; no
effect on arrows that miss and already hit the tree terrain. **Large/deferred**: a new
cross-reference and a damageable-tree model, not a small state change.

---

## 4. Row 4 — arrow eye-shot blind status

### Bundle

At `c3:3885-3894`: `eye = look.eyeShot ?? 0`; if `eye > 0 && blind[l] === 0 &&
dot(facing, arrowDir)/|v| < -0.8 && rng.next() < eye`, set `blind[l] = 1`, clear
`target[l] = -1`, deal `damage + 60`, increment `hits`, and remove the projectile without the
ordinary hit. `eyeShot` is declared once: the Giant's `0.015` (`c3:21384`; mirrored at
`src/sim/defs_flags.rs:82-86`). `blind` is reset only on slot reuse (`c3:13556-13573`, the
`resettable` arrays), never by time or treatment — permanent for that body's life.

Blind consumers: sight radius drops to 55 px (`c3:6056-6059`, ahead of the alert/climb factors);
with no target the body charges/advances along `wander` at `runSpeed` or `0.6 × walkSpeed`,
changing `wander` by `0.9 × rng.signed() × 2` on a `rng.next() < 0.02` tick
(`:21612-21621`); `awayFromFire`
avoidance is disabled while blind (`:16992`); `onDamaged` while blind and idle re-aims wander at
the attacker and sets `timer = time + 2.5` (`:21847-21853`); a death snapshot carries a `Blind`
marker (`:6676`, flag 8 at `:15401`); the renderer publishes it in its packed `more` channel
(`:26329`). Copy/spawn carries the flag (`:17987`, `:18008`).

### Port

The damage half is already implemented: `src/sim/projectile_arrow.rs:49-61` computes `behind`
(dot of `facing` and velocity < -0.8), gates on `target.is_none()` as a stand-in for `blind == 0`,
applies `p.damage + EYE_SHOT_BONUS` (60, `:22`), clears `target`, increments `hits`, removes the
shot. There is no `blind` field in `Unit`, so no persistent blindness: `ai.rs:12-13` names the
55 px rule but `sight_for` (`ai.rs:40-54`) never reads it; `acquire` (`src/sim/step.rs:228-236`)
reacquires normally; `step_move.rs:167-230` has burn wander only; `src/sim/unit.rs` has no blind
flag and `SnapMotion` no blind channel. The gate differs from the bundle: a Giant with an existing
target cannot be blinded here at all, whereas the bundle only requires `blind == 0`.

### State delta, reach, verdict

Add `Unit::blind: bool` (self-clearing only via the constructors), set it in
`projectile_arrow.rs:56-61` and replace the `target.is_none()` gate with `!blind`. Consumers to
wire: `src/sim/ai.rs:40-54` (55 px), `src/sim/step.rs:228-236` or `src/sim/step_move.rs:167-230`
(no-target wander), `src/sim/step_move.rs:167-230` (skip fire avoidance), optionally
`src/sim/snapshot_motion.rs` + ghost/corpse marker for the visual marker. Rate: 1.5% only, and
only on an arrow reaching a Giant from behind while that Giant's last target is gone. This is one
bool plus a handful of gates, so **bounded — implement next** for the behaviour; the cosmetic
marker is a bounded follow-on, not a blocker.

Sketch: `src/sim/unit.rs` near `:132` + `unit_mk.rs` init; `projectile_arrow.rs:49-61` set and
gate; `ai.rs:48` `let base = if blind { 55.0 } else { d.sight(alert) };`; a `blind && target.none()`
goal override in `src/sim/step.rs:222` before `move_by_state`, reusing `Unit::wander` and the
`0.02` re-roll.

Failing test (new `src/sim/ai_bundle_tests.rs` case): build a Giant with `blind = true`, a normal
enemy at 200 px, and assert `sight_for(&w, i) == 55.0` where the old code gives the declared
`alertSightRange`; a second test fires the eye-shot path at a Giant with a live target and asserts
`blind` becomes true (old code refuses because `target.is_some()`).

---

## 5. Row 4 — stuck-arrow decal

### Bundle

On a landing with no body and no water, `c3:3911` calls `stuckArrows.add(x, y, atan2(vy,vx), time)`
(and `Object(U.a)`), while water landings get a splash puff. The pool is drawn at
`c3:26966-26994` for `age <= 5 s`, with alpha `255 × min(1, 5 - age)` (full for 4 s, fading in
the last second), an Arrow shape plus its shadow. The pool is cleared at `:7076` and counted at
`:25475`.

### Port

`src/sim/projectile_arrow.rs:92-102` keeps only the landing sound; the comment at `:77-78` and
`:93` names the missing decal. There is no arrow geometry in `src/visuals/` or
`src/battle/effects/` (a `rg` for "arrow" there finds only unrelated narrow/narrowest words), no
decal pool, and in-flight arrows are drawn as streaks in `src/battle/field.rs:55-74`, not as shapes.

### Verdict: large/deferred

Missing state: a fixed decal pool with `(x, y, angle, time)` plus a rotation-capable arrow shape
and a draw call in `src/battle/effects/draw.rs`, and a sim→effect publish at the landing branch.
That is a new presentation system spanning three layers, not a small state delta. Reach: every
arrow that lands on dry ground; visually it lasts 5 s, so it is common, but the cost is the new
system. No failing test can be written against existing state.

---

## 6. Row 4 — oil ignition

### Bundle

Two paths: a flaming projectile touching a cell calls `oil.ignite(x, y,
(1 - life/maxLife) × scale)` (`c3:3581-3586`), and an alight arrow landing on ground calls
`oil.ignite(x, y, D.a)` (`:3913`). Water depth and `oil.slickAt(x, y) == 0` also shorten flame
life and make steam (`:3596-3603`), so the oil field is both a grip modifier and an ignition
target.

### Port

No oil field exists: `src/sim/motion.rs:172-174` states that the port has live ice but no oil and
that the grip factor stays 1. `src/sim/projectile_flame.rs` has no oil call; the arrow landing
branch `src/sim/projectile_arrow.rs:92-102` has none either.

### Verdict: large/deferred / inert

Missing state: a world oil-cell field with `ignite`, `slickAt`, its own decay/rendering, and the
grip coupling in `motion.rs`. The two call sites are one-liners once that field exists, but there
is nothing to ignite, so the arm is inert in this port and is not a bounded next step.

---

## 7. Row 4 — flame cell padding (already implemented)

Bundle: `j = (1 - life/maxLife) × scale` (`:3612`), query pad `T = hitPad + j + 5`
(`:3613`) and collision radius `M = unitRadius + j` (`:3642`). Port:
`src/sim/projectile_flame.rs:23-25` pins `QUERY_PAD = 5`, and `:45-47` computes
`extra = age × p.scale + QUERY_PAD` and passes it to `first_flammable_hit`;
`src/sim/projectile_hit.rs:57-84` adds that same `extra` to each body's radius (`:80`). So both
the cell-query padding and the per-body padding are live.

**Verdict: inert — no work.** Do not re-implement.

---

## 8. Row 4 — alight projectile flag

### Bundle

`alight` is a projectile byte initialized 0 at spawn (`c3:12708`), set to 1 on the Flamethrower's
flame (`:1986`) and copied from `u.kindled[i]` on an Archer's arrow (`:22397`). It has four
consumers: on a flammable body hit, an alight shot adds an extra `0.35 × damage` push and a longer
ignite (`B.j(..., 1.6×dt, 2.5)` vs `B.j(..., dt, 1)`, `:3644-3656`); after any hit, damage becomes
`0.5 × damage` when alight, otherwise 0 (`:3661`); an alight arrow ignites the body it hits
(`B.m(t, l, W.a)`, `:3863`) and oil on the ground (`:3913`); the renderer draws a flame on a stuck
alight arrow (`:28130`). `kindled` is a separate unit byte set when a tree burns (`:11069`,
`:21957`), carried in unit snapshots (`:17991`, `:18018`), and read by the renderer
(`:26327`, `:26397`).

### Port

`src/sim/projectile.rs:29-72` has no `alight` field, and there is no `kindled` field in `Unit`.
`src/sim/projectile_flame.rs:49-69` substitutes the target's `burning > 0` for the push-alight arm
and explicitly documents it at `:55-57`; `:83-86` zeroes flame damage after the first body instead
of halving it. Arrows never ignite the struck body or the ground. `src/sim/fire.rs:104-122`
provides `kindle`, but it writes `burning`, not a separate kindled flag.

### Verdict: large/deferred

Missing state named: a projectile `alight: bool` (one field plus ~8 exhaustive `Projectile {}`
literals in `src/sim`, easy) **and** a unit `kindled: bool` distinct from `burning` to decide which
archer arrows are alight, plus the renderer's stuck-arrow flame path. Without `kindled`, the
alight arrow arm cannot be reached at all; with it, the flame damage and ignite-strength changes
are small. So the whole arm is cross-cutting, not a bounded next step; the flame damage half could
be taken alone as a cosmetic change, but it would still lack the flag that distinguishes alight
shots.

---

## Closing notes

- Nothing here was edited, built or captured. The only tool slip in this lane was a blocked
  `sed -n` attempt (the shell refused it); the line was then read with the `read` tool and no file
  changed.
- Bounded next steps, in order: hat knock-off (one unit bit, blast roll, renderer skip, HatOff),
  then eye-shot blind status (one unit bit, sight/wander gates). Both are fail-on-old with tests
  named above.
- Everything else lacks a named piece of state (per-ghost rat-bite counter and held corpse
  lifetime; unit-valued perch host and damageable tree; decal pool and arrow art; oil field;
  projectile alight + unit kindled flags) and should stay deferred.
