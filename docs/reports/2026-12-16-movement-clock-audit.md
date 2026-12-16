# 2026-12-16 — PARITY rows 23-30: evade hop, height axis, airborne gate, holding, clock, motion, team split

Read-only audit of `PARITY.md` rows 23 through 30. No source edit, no capture, no `cargo`, no build, no
commit, no push. The working tree carries other sessions' changes (`src/sim/ai_flock_tests.rs`,
`src/sim/battle_tests_damage.rs`, `src/sim/colony_defend.rs`, `src/sim/colony_pour.rs` and new test
files); none were read as evidence for these rows and none were touched. Sources: bundle
`docs/research/assets/c3e6031.pretty.js` (`c3`) and `docs/research/assets/1ba73cf.js` (`1b`), ours
`src/`, stats `assets/data/unit-stats.json`. Method: read each row's claim, every cited bundle range
and every cited source range line by line, then follow the helper functions each range calls.
"Match" means every item named in the claim agrees; differences in the same code that the sentence
does not name are listed separately.

## Verdict summary

| Row | Claim items | Extra findings | Verdict |
|---|---|---|---|
| 23 | ten directions, shared 6 s, puffs, Teleport | D() query padding 46 px, Mage-blink blasts copied onto the evade | claim matches; 2 minor unrecorded differences |
| 24 | 900 gravity, landing sound, puff gate, fall damage | landing horizontal damping absent; `step.rs:30-43` citation stale | claimed items match; 1 unrecorded mismatch, 1 stale citation |
| 25 | airborne skipped by melee, projectile, terrain | both "Ours" citations point away from the guards; mine gate slightly stricter | claim matches; 2 stale citations, 1 minor difference |
| 26 | hold only in team mode; normal runs on Startless; red Start pill | "held at the midline" false here; team-side clamp absent; win watch ungated by mode | hold/pill match; 1 stale claim, 2 unrecorded mismatches |
| 27 | 1/60, 0.25, 4 | `h.a` citation stale (loop uses `B.a` and `z`); accumulator capping order differs | numbers match; 1 stale citation, 1 minor difference |
| 28 | sqrt(mass) scaling | **bundle locomotion has no mass term at all**; vehicle turn falloff and friction absent; holonomic clamp shape differs | **unrecorded mismatch, largest in this block** |
| 29 | centroid x vs mid | bundle uses the stroke's **start** x via `teamAt`, not centroid; both citations stale | unrecorded mismatch |
| 30 | toggle routed | win watch, kill ring and sim clear are team-gated in bundle, not here; "Ours" citation stale | unrecorded mismatches |

---

## Row 23 — Necromancer evade hop

### Bundle

Constants `c3:18301-18305`: `x = 300` (enemy scan / push-away ramp), `S = 260` (hop length), `M =
[0, 0.5, -0.5, 1, -1, 1.6, -1.6, 2.3, -2.3, Math.PI]` (the ten offsets). The evade arm
`c3:18374-18395`:

- `e = D(t, i, x[i], y[i], 300)`, `n = state === Flee` (`:18374-18375`).
- Trigger `e >= 0 && (n || dist(enemy,self) < 150) && time - hopStart >= 6` (`:18377-18379`).
- Candidate directions: `n = atan2(y[i]-y[e], x[i]-x[e])`, trial at `x + cos(n+off)*S`,
  `y + sin(n+off)*S` over `M` (`:18381-18385`).
- Accept when `!(D(t,i,cx,cy,120) >= 0) && P(t,i,cx,cy, radius[i]+30)` (`:18386-18389`).
- Success clears `subState` and returns (`:18395`).

`D` (`c3:18655-18668`) calls `grid.queryRadius(u, x, y, o + r.h, ..., 64)` and picks the nearest
live non-prop enemy; the query radius is the requested `o` **plus `r.h`**, and `r.h` is the 46 px
constant the same module uses as the raised-radius cap `Math.min(r.h, e.size[b])` (`c3:18442`). So
the scan reaches 300 + 46 = 346 px and the landing clearance reaches 120 + 46 = 166 px.

`P` (`c3:18611-18630`) rejects a landing inside `radius+30` of any field edge or in a solid wall
(`:18614-18620`), then sets position, zeroes velocity, stamps `hopStart = time`, calls `I` at both
ends (`:18621`, `:18626`) and emits `Teleport` at the landing (`:18627`). `I` is six puffs at
`(k/6)*2π`, size 0.7 (`:18631-18634`). The corpse hop shares the same `P` and the same 6 s
`hopStart` gate (`c3:18527-18536`, `init` stamps `hopStart = -6` at `:18362`).

### Ours

`src/sim/necromancer_consts.rs:29-62`: `HOP_COOLDOWN 6.0`, `HOP_GAP 28`, `HOP_CLEAR 120`,
`EVADE_DISTANCE 260`, `EVADE_CLEAR 120`, `EVADE_TRIGGER 150`, `EVADE_PAD 30`, `EVADE_ANGLES` the
same ten values in the same order.

`src/sim/necromancer.rs:104-120` scans `nearest_enemy(pos, 300)`, takes `fleeing = state == FLEE`,
and on `(fleeing || d < 150) && time - hop_start >= 6` calls `seek::evade_hop` and returns.
`src/sim/necromancer_seek.rs:53-77` computes the away angle, tries the ten offsets at 260 px,
rejects a candidate with an enemy within 120, and calls `teleport` with clearance `radius + 30`.
`teleport` (`:84-99`) checks edges and walls, puffs at both ends, zeroes velocity, stamps
`hop_start`, emits `Teleport`. `puffs` (`:103-109`) is six 0.7 puffs at `(k/6)*2π`. The corpse hop
uses the same `teleport` and 6 s gate (`necromancer.rs:159-165`).

### Per-item comparison

- **Ten directions:** match. `EVADE_ANGLES` equals `M` value for value, PI included.
- **Shared 6 s:** match. Both arms read `HOP_COOLDOWN` and both land through `teleport`, which is the
  only place `hop_start` is written.
- **Puffs and Teleport:** match. Six 0.7 puffs at each end and one `Teleport` at the landing.
- **Trigger, away vector, 260 px, 120 px clearance, radius+30 field test, early return:** match.

### Unrecorded differences (both minor)

1. **D() padding.** Bundle `D` searches `o + 46` (`c3:18658`); ours searches exactly `o`
   (`necromancer_seek.rs:21-35`). An enemy 120-166 px from a candidate landing blocks the bundle
   hop but not ours; the evade trigger sees enemies out to 346 px in the bundle and 300 px here.
   Normal path: every evade decision (`necromancer.rs:106,113`). Size: a near miss at 130-166 px
   can pick a landing the bundle rejects; the body teleports into a closer enemy than the reference
   allows. No 46 px constant exists in this port.
2. **Blasts copied from another unit's hop.** `evade_hop` calls `water_fx::blast` at both ends with
   radius 18, kind 2 (`necromancer_seek.rs:69-72`, `HOP_BLAST` at `:16`). Those lines are transcribed
   from `c3:19241,19245`, which belong to the Mage's flee blink (`spellReady[i*y.b+H]` 10 s arm,
   seven offsets `[0,0.5,-0.5,1,-1,1.5,-1.5]` at `c3:19184-19229`), not to the Necromancer evade
   or corpse hop. `P` (`c3:18611-18630`) raises no blast. Reachability: `water_fx::blast` splats only
   when the point is at least `DEEP_LEVEL` wet (`water_fx.rs:32-38`), so this is inert on dry ground.
   Size: one extra ripple at each end of a hop over deep water; our port draws no visual blast ring
   for kind 2, so no visible extra mark.

### Verdict and proposed text

The claim's four items are correct. Keep row 23 as **match** with the D() padding caveat recorded if
the 46 px query pad matters to a later wave. No replacement text required for the claim itself.

### Test assertion that would fail on today's value

For the padding: seed an enemy 150 px from the only legal candidate landing, put a Necromancer in
Flee with `hop_start = time - 6`, and assert `evade_hop` returns false. Today `nearest_enemy(at,120)`
finds nothing at 150 px and the hop succeeds.

---

## Row 24 — Height axis, toss, gravity, damage

### Bundle

Constants `c3:11267-11283`: heavy threshold `ot = 8`, heavy shove `ct = 0.5`, gravity `lt = 900`,
perch heights `ht = 26` / `ft = 23`, climb factor `ut = 1.2`; landing stun `mt = 0.3`, fall damage
`gt = 8`, fall reference speed `vt = 400`, landing damping `bt = 0.35`.

`Ot` (`c3:11325-11351`): `l = 1/sqrt(max(1, mass))` (`:11327`); mass ≥ 8 and not a prop, or
`untossable`, gets only the `0.5` shove (`:11329-11335`); otherwise `vx = dirX*tossSpeed*l + 0.3*vx`,
`vy` likewise (`:11338-11339`), `vz = tossUp*l` (`:11343`), spin and `thrownAt` set, and
`stun = max(stun, airtime + 0.3)` (`:11346-11350`).

Tick `c3:17029-17034`: while `z > 0 || vz > 0`, `vz -= g*dt`, `z += vz*dt`, and on `z <= 0` call the
landing with `-vz` as impact.

`_t` landing (`c3:11352-11436`): zero z/vz/spin, **`vx *= 0.35`, `vy *= 0.35`**
(`:11358-11359`); `stun = max(stun, 0.3)` (`:11360`); `d = water.cells > 0 && water.depthAt >=
y.d` with `y.d = 0.75` (`c3:11955`) and `depthAt` zero under live ice (`c3:12002-12009`) (`:11361`);
sound aquatic/deep ternary and size `min(2, impact/400) * radius/v.b` with `v.b = 9`
(`:11362-11374`); puff is Splash size `0.5 + radius/16` at `-π/2` when deep, else Dust size
`radius/8.63` at 0 (`:11375-11391`); hurled-body collision `min(3,sqrt(mass)) * min(1.5,impact/400)`
times 30 damage and 240 push inside `radius + their radius + 6` (`:11392-11421`, constants at
`:11437-11439`); fall damage `(gt*impact)/vt` with `harmCause = Thrown` (`:11434-11435`).

### Ours

`src/sim/toss.rs:37-48`: `GRAVITY 900`, `HEAVY_MASS 8`, `HEAVY_SHOVE 0.5`, `LAND_STUN 0.3`,
`FALL_DAMAGE 8`, `FALL_REF_SPEED 400`. `toss` (`:55-74`) uses `1/mass.sqrt().max` shove and
airtime `2*vz/g`. `integrate` (`:79-152`) does the tick law, zeroes z/vz, takes `held` radius back
(`:99-103`), applies stun (`:104`), hurled collision (`:115-117`, `:162-192`), fall damage
(`:118-126`), sound (`:127-138`), and `dust::landing` (`:145`). `dust.rs:106-118` is the exact
Splash/Dust ternary. `DEEP_LEVEL 0.75` (`terrain_mask.rs:34`), `World::depth_at` ice-aware
(`world_lattices.rs:56-65`). Piranha is the bundle's only `aquatic: !0` def (`c3:5185`), so the
hardcoded aquatic name at `toss.rs:130` is correct.

### Per-item comparison

Every item named in the claim matches: 900 gravity, stun 0.3, fall damage 8/400, sound ternary and
size, puff ternary and size, the 0.75 deep gate and its ice awareness, heavy shove, light
`1/sqrt(mass)`, and the tick law.

### Unrecorded mismatch: landing horizontal damping absent

Bundle `_t` multiplies both horizontal velocity components by `bt = 0.35` at landing
(`c3:11358-11359`). Ours zeroes only z and vz (`toss.rs:97-98`); `step_move::integrate`
(`step_move.rs:382-391`) then advances position at the full remaining velocity. The only other
velocity multipliers are ice friction (`terrain_hazards.rs:171-172`), banana slip
(`specials_split.rs:60-61`), trample slowdown (`trample.rs:159-160`) and the Dragon's own landing
(`dragon_landing.rs:69-70`), none of which is the generic toss landing.

Normal path: `step.rs:54-56` calls `toss::integrate` every tick for every unit; `z` crossing zero
enters the landing block for any body tossed by a trample, Giant hurl or Alligator toss. Size: a
body tossed at 200 px/s keeps 200 px/s through the 0.3 s stun and travels about 60 px, against the
bundle's 70 px/s and about 21 px, roughly 39 px of extra slide into whatever it landed beside.
Reachable on every normal toss landing.

### Stale citation

The row cites `step.rs:30-43` for the height axis. That range is the `engage_range` doc comment and
the prop early-out. The z integration is `toss.rs:79-152`, called at `step.rs:54-56`.

### Verdict and proposed text

**differs** (was "match"). Replace the row with:

> | 24 | Height axis, toss, gravity, damage | differs | `sim/toss.rs:32-152`, `step.rs:54-56` | `c3:11267-11383`, `:17029-17034`, `:11434-11435` | 900 gravity, `1/sqrt(mass)` toss, 8 mass heavy shove 0.5, 0.3 s landing stun, 8·impact/400 fall damage, and the sound/puff ternary at depth 0.75 with live-ice `depthAt` all match. Audited 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`): the bundle also damps horizontal velocity to `bt = 0.35` at landing (`c3:11358-11359`); ours zeroes only z/vz, so a body tossed at 200 px/s slides about 60 px during its 0.3 s stun against the bundle's 21 px. |

### Test assertion that would fail on today's value

Toss a Soldier with horizontal velocity 200 px/s and `vz = 180`, step until it lands, and assert
`vel.x <= 70.0` (bundle `0.35 * 200`). Today it stays 200.

---

## Row 25 — Airborne excluded from ground hits

### Bundle

`Et(u,i)` is `u.z[i] > 0 || u.vz[i] > 0` (`c3:11322`). Representative guards: melee/contact
`u.z[r] > 0 || u.vz[r] > 0 || leaping || climb > 0` (`c3:74-81`); mine
`hp <= 0 || l > reach || z[n] > 0` (`:1679`); contact `z[n] > 0` (`:1894`); self-heal
`hp <= 0 || z > 0 || vz > 0` (`:5269`); marching `z > 0 || climb > 0` (`:8412`). The Boar/Cavalry
trample (`c3:307-364`) skips dead and `climb > 0` (`:325`) but does **not** skip `z > 0`, so trample
is the one ground attack that still hits an airborne body in the reference.

### Ours

`Unit::airborne()` is `z > 0 || vz > 0` (`unit_impl.rs:32-36`). Melee guard `attack.rs:30-34`;
projectile guard `projectile_hit.rs:25`; terrain/water `terrain_hazards.rs:66,121,140,152`; mine
and blast triggers `blasts.rs:26,55-60`; impact collision `toss.rs:170`. Trample runs before the
melee guard (`attack.rs:24-27`) and `trample.rs:107-113` skips `climb > 0` but not airborne, matching
the bundle's trample.

### Per-item comparison

- **Melee:** match for the ordinary melee dispatch; the trample exception is the same in both.
- **Projectile:** match.
- **Terrain:** match, including water, wake and mine/blast triggers.

### Stale citations and one minor difference

Both "Ours" citations are wrong for the claim: `attack.rs:16-19` is just the def/cd/base lookup,
and `combat.rs:99-105` is inside the `#[cfg(test)]` module. The guards actually live at
`attack.rs:32-34`, `projectile_hit.rs:25`, `terrain_hazards.rs:66,121,140`, `blasts.rs:26,60` and
`unit_impl.rs:34-36`. Flag both citations as stale.

Minor difference: the mine-trigger guard in ours is `!u.airborne()` (`blasts.rs:26,60`), which also
skips a body with `z == 0 && vz > 0` (just starting a hop). The bundle's mine guard checks only
`z[n] > 0` (`c3:1679`). A body in the first tick of an upward hop cannot trigger a mine here; in the
bundle it can. The window is one tick and the effect is an edge case of a hop that began on the mine.

### Verdict and proposed text

Keep **match** for the claim. Update only the "Ours" cell to the real guard locations:

> | 25 | Airborne excluded from ground hits | match | `sim/attack.rs:30-34`, `sim/projectile_hit.rs:25`, `sim/terrain_hazards.rs:66,140`, `sim/blasts.rs:26,60`, `sim/unit_impl.rs:34-36` | `c3:11322`, `:74-81`, `:1679`, `:1894`, `:5269` | `Et` is `z>0 || vz>0` on both sides; ordinary melee, projectile and terrain/water/mine passes skip airborne bodies. The trample is the shared exception: bundle `c3:325` and ours `trample.rs:111` skip only climbing, so a mount can still hit a hopping body. |

### Test assertion that would fail on today's value

For the mine edge case: put a body at `z = 0, vz = 100` on a mine and step one tick; assert the mine
triggers. Today `blasts.rs:26` excludes it via `airborne()`.

---

## Row 26 — Holding gate + red Start pill

### Bundle

`sim.holding` and `sim.teams` both start false (`c3:6802-6803`). `setTeams(t)` sets teams, clears
the sim when `t`, sets `kills.enabled = t`, and calls `setHolding(t)` (`c3:10410-10414`).
`setHolding(t)` writes the flag and resets `fielded[0] = fielded[1] = false` when `t`
(`:10422-10425`). `startRound()` acts only while holding, clearing it, starting the record,
unpausing and playing the click (`:10427-10432`). `clear()` re-holds only in team mode
(`:10434-10436`). The Start button renders only while `t.holding` (`1b` render `t.holding ? ...`,
CSS `#start`, `.big-button`). While held, the tick loop clamps each body to its team half:
`TeamLeft` x is capped at `width/2 - radius`, `TeamRight` x floored at `width/2 + radius`
(`c3:17044-17049` inside the same per-body loop that applies `z`/`vz` at `:17029-17034`).
`watchRound` only resolves a win when `t.teams && !t.holding` (`c3:10446`).

### Ours

`start_battle` (`app.rs:100-131`) builds `new_team` or `new_normal` from the toggle (`:101-107`)
and sets `started = !teams` (`:113`), so a normal round begins running the moment units appear and
a team round is held. `start_round` (`:66-76`) no-ops when already started and unpauses/plays the
click on release. The Start pill renders while `holding` (`battle/view.rs:86-88`), and its shape,
fill, ink and placement are `chrome.rs:21-70` (`START_W 133`, `START_H 44`, `START_BOTTOM 120`,
`#f74444`, radius `START_H/2`). While `!started`, `battle::tick` returns before touching the world
(`battle.rs:53-56`) and `run::poll` freezes the clock (`run.rs:45-54`). `check_win` gates only on
`started` (`battle_watch.rs:32-35`).

### Per-item comparison

- **Hold is team mode only:** match. Bundle `holding` starts false and is set by `setTeams(true)`;
  ours `started = !teams` gives the same split.
- **Normal round already running when units appear:** match.
- **Red Start pill while held:** match, including `Start (Enter)` and the click path.
- **"Held at the midline":** **stale claim.** The bundle actively clamps held bodies to their team
  half (`c3:17044-17049`); ours returns from `tick` before any movement or clamp
  (`battle.rs:53-56`), so bodies stay wherever the placement search put them. The split is by
  stroke centroid (`app_geometry.rs:15`), so a stroke whose stamps cross the midline can be held on
  the wrong side.

### Unrecorded mismatch: win watch not gated by mode

Bundle `watchRound` requires `t.teams && !t.holding` (`c3:10446`), so a non-team round never has a
winner. Ours `check_win` requires only `started` (`battle_watch.rs:33`) and runs in both modes
(`battle.rs:159`). This is the same root as row 30 and is quantified there.

### Verdict and proposed text

**differs** (was "match"), because of the stale midline phrase and the mode gate. Replace with:

> | 26 | Holding gate + red Start pill | differs | `app.rs:66-76`, `:100-131`, `battle/view.rs:86-88`, `battle/chrome.rs:21-70`, `sim/battle.rs:53-56` | `c3:6802-6803`, `:10410-10446`, `:17044-17049`, `1b` `#start` | Hold is team-mode only on both sides: `holding` starts false, `setTeams(true)` sets it, Start clears it, and the red pill shows only while held. Audited 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`): the bundle's "held at the midline" is an active per-tick clamp of each body to its team half (`c3:17044-17049`); ours freezes the world with no clamp, so centroid-split units can be held on the wrong side. The bundle's win watch also requires `teams`, ours only `started` (row 30). |

### Test assertion that would fail on today's value

Create a team battle whose left-drawn stroke places a stamp at x = 700 (which `split_at_midline`
still assigns left by centroid), tick once while `started == false`, and assert the unit's x is at
most `640 - radius`. Today it stays 700.

---

## Row 27 — 60 Hz clock, dt cap, catch-up

### Bundle

Loop class `c3:8707-8738`: `z = 0.25` (`:8706`), `acc` and `last` start 0/-1 (`:8712-8713`).
Frame: `dt = last < 0 ? 0 : min((t-last)/1000, z)` (`:8721`); `acc += dt` only when not paused
(`:8724`); `for (; acc >= B.a && e < 4;) { tick(); acc -= B.a; e++ }` (`:8727-8728`); after the loop
`acc > z && (acc = z)` (`:8732`). `B = n(380)` (`:8678`) and module 380 exports `a = 1/60`
(`c3:10858`), so the fixed step is 1/60. `stepOnce()` ticks exactly once (`:8749-8751`).

### Ours

`src/sim/clock.rs:17-37`: `dt = 1/60` (`:20`), `cap = 0.25` (`:22`), `max_ticks = 4` (`:23`);
`advance` caps `accumulator + frame_dt` at `cap` (`:28`), then loops while `n < max_ticks &&
accumulator >= dt` (`:30-34`). `run::poll` clamps the frame delta at 0.25 (`run.rs:34-37`), skips
accumulation while paused/held (`:42-67`), calls `advance` and caps the returned count at 4
(`:68-76`).

### Per-item comparison

- **1/60:** match (`B.a` and `Clock::dt`).
- **0.25:** match (`z` and `cap`).
- **4:** match (`e < 4` and `max_ticks`).

Minor difference: the bundle caps the *per-frame dt* at 0.25 before adding it to `acc` and caps
`acc` again after the loop (`c3:8721,8732`); ours caps `acc + frame_dt` once before the loop
(`clock.rs:28`). After a long frame with a partly-filled accumulator, the bundle can carry up to
0.25 s into the next frame, ours at most 0.25 - 4/60 ≈ 0.183 s. Both run four ticks on that frame,
so the divergence shows up only in the following frames' catch-up.

### Stale citation

The row cites "c3 loop `h.a`". The loop at `c3:8717-8735` uses `B.a` and `z`; there is no `h.a` in
it. The nearest `h.a` in the file (`c3:895`) is a state enum member, unrelated to the clock.

### Verdict and proposed text

Keep **match** for the three numbers; correct the citation. Proposed "Bundle" cell:

> `c3:8706-8735` (`z = 0.25`, `B.a = 1/60` from `:8678`/`:10858`, `e < 4`, post-loop acc cap), `c3:8749-8751`

No test change required for the three named numbers.

---

## Row 28 — Movement accel/decel/turn/mass

This is the largest finding in the block. The row's "sqrt(mass) scaling" is a property of **our
code only**; the bundle ranges it cites contain no mass term in locomotion.

### Bundle

The holonomic steer `tt` (`c3:17097-17141`): goal clamped to `maxSpeed` (`:17102`);
`dv = goal - vel` (`:17103-17104`); `v = (stun > 0 ? min(accel, K) : accel) * dt` (`:17106`); if
the goal is slower than a reference speed `o` and current speed > 1, along-velocity `dv` is clamped
to `v*o` forward or `-v*c` backward and the across component to `v*c` (`:17108-17119`), otherwise
the whole `dv` is clamped to `v*o` (`:17119`); heading turns by `turnRate * dt` toward face, or the
goal/velocity direction when no face (`:17122-17140`). The vehicle steer `et` (`c3:17142-17173`):
turn rate is `turnRate / (1 + speed / turnSpeedFalloff)` (`:17154`), forward speed approaches
`min(goal, maxSpeed) * cos²(angle error)` (`:17156-17157`), `k += S>0 ? min(S, accel*o*dt) :
max(S, -decel*c*dt)` where `o = he` and `c = de` are the oil/ice grip factors passed from
`c3:17005-17017`, and the lateral component decays by `max(0, 1 - 8*dt*(c<o ? c/o : 1))`
(`:17168-17169`). **Neither `tt` nor `et` reads `mass`.** Mass appears in the height axis only:
`toss` light `1/sqrt(max(1,mass))` (`c3:11327`) and hurled impact `min(3, sqrt(mass))`
(`c3:11399`). `turnSpeedFalloff` is infinite for every holonomic def but finite for the vehicles:
Cavalry 70 (`c3:15627`), Boar 56.25 (`c3:22487`), Cheetah 110 (`c3:23133`, holonomic here and so
inert).

### Ours

`src/sim/motion.rs`: `motion_for` (`:48-61`) reads `accel`, `decel`, `turn_rate`, `mass`,
`max_speed` from `unit-stats.json` with defaults 600/600/6/1/120 and sets `vehicle` for Boar and
Cavalry. `steer` (`:68-94`) clamps the goal to `max_speed`, computes `dv`, chooses `base = stun>0 ?
min(accel, 120) : accel`, then **`scale = 1/sqrt(mass.max(0.1))` and `max_dv = base * scale * dt`**
(`:85-86`), clamping the whole `dv` to that (`:87-93`). `steer_vehicle` (`:98-120`) turns at a
constant `turn_rate * dt` (`:107-108`), uses bare `m.accel`/`m.decel` (`:113-116`), and decays the
lateral component by `max(0, 1 - 8*dt)` (`:117`). `Motion` has no `turn_speed_falloff` field and no
grip factors. `apply` (`:136-143`) selects vehicle vs holonomic. Normal path: `step_move.rs:37`
calls `motion::apply` every tick for every steered unit; `necromancer_seek.rs:178-181` calls it too.

### Unrecorded mismatch 1: `1/sqrt(mass)` applied to holonomic acceleration

Bundle locomotion never divides by mass. Ours divides every holonomic unit's acceleration by
`sqrt(mass)`. From `unit-stats.json`:

| Def | mass | accel | our effective accel | bundle | factor |
|---|---|---|---|---|---|
| Giant | 12 | 220 | 63.5 | 220 | 0.29x |
| Dragon | 14 | 260 | 69.5 | 260 | 0.27x |
| Alligator | 3 | 700 | 404.1 | 700 | 0.58x |
| Ape | 2.2 | 900 | 606.9 | 900 | 0.67x |
| Slime | 2 | 1400 | 989.9 | 1400 | 0.71x |
| Cheetah | 1.6 | 950 | 750.8 | 950 | 0.79x |
| Rat | 0.3 | 700 | 1278.3 | 700 | 1.83x |
| Ninja | 0.85 | 1200 | 1301.6 | 1200 | 1.09x |

Soldier, Sniper, Grenadier, Archer, Mage, Zombie, Necromancer (mass 1) and the two vehicles (which
do not call `steer`) are unchanged. Reachability: every approach, retreat and direction change of
every holonomic unit with mass ≠ 1, every tick. Size: a Giant reaches its 90 px/s top speed in
about 1.42 s here against the bundle's 0.41 s (3.5x slower); a Dragon 160 px/s in 2.30 s against
0.62 s; a Rat is 1.8x quicker to its goal. This changes how fast heavy lines close and how far
light ones overshoot, across the whole battle.

### Unrecorded mismatch 2: vehicle turn falloff and grip scaling absent

Bundle vehicle turn is `turnRate / (1 + speed/turnSpeedFalloff)` (`c3:17154`); ours is constant
`turn_rate * dt` (`motion.rs:107-108`) with no falloff field. At 150 px/s a Boar turns at
`6/(1+150/56.25) = 1.64` rad/s in the bundle and 6 rad/s here, 3.7x faster; a Cavalry at 150 px/s
turns at `3/(1+150/70) = 0.96` rad/s in the bundle and 3 rad/s here. Both vehicles routinely move
at 130-150 px/s (`unit-stats.json` runSpeed 150), so this is on the normal path.

Bundle `et` also scales acceleration by `he` and deceleration by `de`, the oil/water and ice grip
factors computed at `c3:17005-17017` and passed at `:17017`; ours feeds bare `m.accel`/`m.decel`
(`motion.rs:113-116`). Water and ice reach vehicles through `water_pace` in `step_move::integrate`
(`step_move.rs:384-388`), which scales displacement, not the acceleration/deceleration split, so a
vehicle on ice still brakes at the dry rate here.

### Unrecorded mismatch 3: holonomic `dv` clamp shape

Bundle `tt` clamps the along-velocity component at `v*o` forward but `-v*c` backward and the
across component at `v*c` (`c3:17111-17119`), where `c` is the slower-speed reference. Ours clamps
the combined `dv` vector uniformly at `base*scale*dt` (`motion.rs:86-93`). Braking and lateral
changes therefore take different limits in the two; in a turn the bundle's lateral component can be
up to the forward limit while ours shares one budget. Every holonomic steer is affected; size is a
few px/s per tick around a direction change, accumulating over an approach.

### Verdict and proposed text

**differs** (was "match"). Replace with:

> | 28 | Movement accel/decel/turn/mass | differs | `sim/motion.rs:48-143`, `sim/step_move.rs:37` | `c3:17097-17173`, `:17154`, `:11327`, `:11399` | The per-def accel/decel/turn/maxSpeed tables agree. Audited 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`): the bundle's `tt`/`et` steer contains no mass term; mass enters only the toss (`1/sqrt(mass)` at `:11327`, impact `sqrt(mass)` at `:11399`). Ours divides every holonomic unit's acceleration by `sqrt(mass)` (`motion.rs:85-86`): a Giant accelerates at 63.5 instead of 220 px/s² (3.5x slower to top speed), a Rat at 1278 instead of 700 (1.8x faster). Vehicle turn also lacks the bundle's `turnRate/(1+speed/turnSpeedFalloff)` (`:17154`): a Boar at 150 px/s turns at 6 instead of 1.64 rad/s, and the oil/ice grip factors that scale bundle accel/decel are absent. This is a port choice, not a read of the cited range; record it as a divergence or remove the divisor. |

### Test assertions that would fail on today's value

- `motion_for` Giant, then `steer` a unit at rest toward a 200 px/s goal for one 1/60 tick: assert
  the new speed is `220/60 = 3.667` px/s. Today it is `63.5/60 = 1.06`.
- Vehicle turn: set a Boar at 150 px/s, goal 90 degrees off, one tick; assert the heading change is
  `6/(1+150/56.25)/60 = 0.0273` rad. Today it is `6/60 = 0.1`.

---

## Row 29 — Team split at midline

### Bundle

`teamAt(t)` is `t < this.width / 2 ? TeamLeft : TeamRight` (`c3:6884-6886`). It is called with the
**stroke's start x** at paint time: `createGroup(r.type, this.sim.teams ? this.sim.teamAt(n) : -1)`
where `n` is the first pointer position (`c3:9579-9582`, `pos(t)` at `:9693-9699`); again in
`strokeHeading` with the stroke's start x (`c3:9682-9684`); and in `spawnUnit` with the stamp's x
when no team was passed (`c3:6916-6918`). `createGroup` uses that team as the group's faction for
teamable brushes (`c3:6876-6882`). `spawnUnit` clamps the stamp x into
`[radius, width - radius]` (`c3:6925-6926`). So the bundle splits by **start x of each stroke**,
per stamp at spawn, not by centroid.

### Ours

`MIDLINE_X = CANVAS_W * 0.5 = 640` (`app.rs:12`, `theme.rs:13`). `split_at_midline`
(`app_geometry.rs:7-24`) computes each stroke's mean point x (`:15`) and sends the whole stroke left
when `cx < 640`, right otherwise. It is called once when a battle is built (`app.rs:102`).
`battle_setup.rs:19-28` then spawns the two drawings into their teams; `spawn_place.rs` clamps a
placed stamp to the field but not to a team half.

### Per-item comparison and mismatch

**Unrecorded mismatch.** The row's "centroid x vs mid" describes our code, not the bundle. The
cited bundle lines are call sites of `teamAt(start x)`, not a centroid. A stroke drawn from x=0 to
x=1280 has start x 0 (bundle TeamLeft) and centroid 640 (ours Right, because `640 < 640` is false).
A stroke that starts left of 640 but lies mostly right flips sides in ours. Because the whole
stroke is assigned as a unit, every stamp in it flips with it, so a cross-midline army can be
mirror-imaged between the two games at battle start. Normal path: every team battle via
`app.rs:102`. Note the boundary itself agrees: an x of exactly 640 is TeamRight in both.

### Stale citations

`c3:9581` and `:9684` are `teamAt(n)` / `teamAt(e)` call sites, not the definition; the rule is at
`c3:6884-6886`. Our `app.rs:124` is `self.last_time = None`, unrelated to splitting; the split is
`app.rs:102` and `app_geometry.rs:7-24`.

### Verdict and proposed text

**differs** (was "match"). Replace with:

> | 29 | Team split at midline | differs | `app_geometry.rs:7-24`, `app.rs:12`, `:102` | `c3:6884-6886`, `:9579-9582`, `:9682-9684`, `:6916-6918` | Both split at width/2 and give the exact-boundary x to the right team. Audited 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`): the bundle assigns each stroke by its **start x** via `teamAt` at paint time (`c3:9581`, `:9684`) and again per stamp at spawn (`c3:6917`); ours assigns by stroke centroid (`app_geometry.rs:15`) once at battle start. A stroke from x=0 to x=1280 is left in the bundle, right here, so a cross-midline drawing can put the whole army on the opposite side. |

### Test assertion that would fail on today's value

`split_at_midline` on a single stroke with points `(0, 300)` and `(1280, 300)`: assert the left
drawing has one stroke and the right none (bundle `teamAt(0) == TeamLeft`). Today the centroid is
640 and the stroke goes right.

---

## Row 30 — Normal and team modes

### Bundle

`setTeams(t)` (`c3:10410-10414`): `sim.teams = t`; when `t`, `sim.clear()`; `sim.kills.enabled = t`;
`setHolding(t)`. `clear()` re-holds only when teams is on (`:10434-10436`). `watchRound` reads a
winner only inside `if (t.teams && !t.holding)` (`:10446`), and resets `overSince = -1` otherwise
(`:10456`). The UI toggle is `#teams` with `aria-checked` (`1b`, `#teams` CSS and render).

### Ours

`editor.team_battle` defaults false (`editor/mod.rs:94`); it is flipped by the `T` key
(`editor/keys.rs:41`) and the pill (`ui/pills.rs:69`). `sync_team_mode` (`app.rs:87-92`) only records
`team_applied` and does not clear the sim, change `kills.enabled`, or hold anything at toggle time.
`start_battle` (`app.rs:100-131`) chooses `new_normal`/`new_team` (`:103-107`), sets
`b.started = !teams` (`:113`), and sets `b.world.records.kills.enabled = true` **unconditionally**
(`:111`). `check_win` (`battle_watch.rs:32-59`) gates only on `started` and runs in both modes.

### Unrecorded mismatches

1. **Normal mode ends with a winner here; in the bundle it cannot.** Bundle `watchRound` requires
   `teams` (`c3:10446`); a normal round has `teams = false` from `c3:6802` and produces no result.
   Ours ends a normal round with `done = true`, a winner and a result screen (`battle.rs:159`,
   `battle_watch.rs:44-55`, `app.rs:138-161`). Reachability: the default mode is normal, so every
   default battle. Size: the whole outcome path, result card and band differ in the common mode.
2. **Kill ring enabled in normal mode.** Bundle sets `kills.enabled = t`, so it is false in a normal
   round (the `KillLog` default is disabled, `kill_log.rs:13-14,134`). Ours sets it true for both
   modes (`app.rs:111`), so the normal round's result highlights can read deaths the reference never
   records.
3. **Toggle does not clear or hold at switch time.** `setTeams(true)` clears the sim and re-holds
   (`c3:10412-10414`); `sync_team_mode` only records the applied value (`app.rs:91`). Our editor has
   no spawned sim to clear, so the clear step is inert here, but the batch of side effects is not
   mirrored.

### Stale citation

The row's "Ours" cell cites `battle_setup.rs:78-82`, which is the `started: false` initializer, and
`sim/battle.rs` generally. The toggle path is `app.rs:87-92` and `app.rs:100-131`, with the pill at
`ui/pills.rs:69` and `editor/keys.rs:41`.

### Verdict and proposed text

**differs** (was "match"). Replace with:

> | 30 | Normal and team modes | differs | `app.rs:87-131`, `sim/battle_watch.rs:32-59`, `sim/battle.rs:159`, `ui/pills.rs:69`, `editor/keys.rs:41` | `c3:10410-10446`, `:6802-6803`, `1b` `#teams` | The toggle selects the mode and only team mode is held until Start, as in the reference. Audited 2026-12-16 (`docs/reports/2026-12-16-movement-clock-audit.md`): the bundle also clears the sim and sets `kills.enabled = t` in `setTeams(t)` (`:10412-10413`) and resolves a winner only when `teams && !holding` (`:10446`). Ours leaves the kill ring enabled in normal mode (`app.rs:111`) and `check_win` gates only on `started` (`battle_watch.rs:33`), so a default normal round ends with a result card where the reference declares no winner. |

### Test assertion that would fail on today's value

Build a normal battle (`team_battle = false`), set `started = true`, reduce one side to zero with the
other alive and both `fielded`, tick once past the 1.2 s grace, and assert `done == false`. Today
`battle_watch.rs:44-55` sets `done = true` and a winner.

---

## Priority order for a fixing wave

1. **Row 28 mass divisor** (`motion.rs:85-86`): affects every holonomic brush with mass ≠ 1 on every
   tick; 0.27x to 1.83x acceleration error.
2. **Row 30 mode gate** (`battle_watch.rs:33`, `app.rs:111`): the default mode ends differently and
   records kills the reference does not.
3. **Row 29 split basis** (`app_geometry.rs:15`): cross-midline strokes can land the whole army on
   the opposite side.
4. **Row 24 landing damping** (`toss.rs:94-113`): every toss slide is about three times too long.
5. **Row 26 midline clamp** (`battle.rs:53-56`): held team units can sit on the wrong side.
6. **Row 23 D() padding and borrowed blasts**, **row 25 mine rising-body gate** and **row 27
   accumulator capping order**: minor, can be batched or recorded as accepted divergences.

## Scope limits

No build, no test run, no GUI launch, no capture and no commit. Every claim above is a reading of
bundle and source lines; the accelerations, turn rates, slide distances and stroke flips are
arithmetic on the extracted constants and the code paths named, not measured in play. Rows 23, 24,
25 and 27 have their named claim items confirmed; the proposed row text for 24, 26, 28, 29 and 30
is a rewrite of the PARITY cell only, not a source change. The 46 px D() pad is inferred from
`r.h` being the same module's 46 px risen-radius cap (`c3:18442,10883-10885`); if that constant is
resolved differently, re-check before acting on finding 23.1.
