# 2026-12-16 - PARITY rows 1 through 8, read against the bundle

Read-only. No source edits, no build, no test run, no capture, no commit. Every citation below was read
this turn. Bundle file: `docs/research/assets/c3e6031.pretty.js` (`c3`). Helper modules:
`docs/research/assets/module466.txt` (`m466`) and `docs/research/data/unit_archer.js`. Extracted
bundle data: `docs/research/data/unit-stats.json`. Ours: `src/` at this checkout.

## Verdict summary

| Row | Claim | Verdict |
|---|---|---|
| 1 | 29-brush catalogue (8/8/6/7) | names and counts match; bundle citation stale |
| 2 | Per-unit base stats | 20 of 22 defs fully read through; two speed fields missing; three unrecorded mismatches including two live speed fallbacks |
| 3 | Per-def projectile block | most constants match; two unrecorded mismatches (Sniper aim tolerance, Flame speed and life); one inert declared key |
| 4 | Projectile hit resolution and causes | causes, penetration formula and dead-owner credit match; three unrecorded mismatches (per-unit density, Flame path, Arrow path) |
| 5 | Shield arc block | match |
| 6 | Plague carrier, 4 s onset, 0.7 mult | constants and onset match; three unrecorded mismatches (carrier spread, morale-drain gate, cough infection burst) |
| 7 | Morale formula, break/rally | formula and guards match; fear scale divergence documented only in row 9; missing breakable unit blocks are unrecorded |
| 8 | Cohort casualty ratio | formula and bookkeeping match; source citation stale |

## Row 1 - 29-brush catalogue (8/8/6/7)

**Bundle.** The palette is built at `c3:9726-9789`: tabs `Army`, `Animals`, `Mythical`, hidden
`Bosses`, `Terrain` (`c3:9727-9731`); defs are filtered by `risenFrom` and `unpaintable`
(`c3:9736-9737`), five terrain tools are added by hand (Wall, Water, Ice, Mines, Banana Peel,
`c3:9752-9781`), and prop defs map to terrain through `t.prop ? "terrain" : "army"`
(`c3:9743-9748`). Counting the visible defs gives 8 Army (Soldier, Flamethrower, Sniper, Roman,
Grenadier, Archer, Cavalry, Ninja), 8 Animals (Boar, Rat, Ant, Ape, Alligator, Piranha, Snake,
Cheetah; `Ape Cavalry` is `unpaintable: !0` at `c3:16162`), 6 Mythical (Zombie, Slime, Mage,
Giant, Dragon, Necromancer) and 7 Terrain (the five tools plus Barrel `prop: !0` at `c3:18105`
and Tree `prop: !0` at `c3:23493`). Total 29.

**Ours.** `src/data.rs:5-242`: Army ids 0-7 (`:7-70`), Animals ids 8-15 (`:72-135`), Mythical
ids 16-21 (`:137-184`), Terrain ids 22-28 (`:186-241`). Names and counts agree exactly.

**Stale citation.** The row cites `c3:10500-10754`. That range is the tail of module 364 plus the
faction/unit/projectile enum id tables in modules 365, 367 and 372 (`c3:10529-10541`,
`c3:10565-10611`, `c3:10651-10754`). It contains no brush names or categories. Replace with
`c3:9726-9789` and, for the two prop classifications, `c3:18100-18106` and `c3:23488-23494`.

**Verdict:** match on behaviour, stale bundle citation. No code mismatch.

**Proposed row text:**

```
| 1 | 29-brush catalogue (8/8/6/7) | match | `src/data.rs:5-242` | `c3:9726-9789`, `:16162`, `:18105`, `:23493` | 8 Army, 8 Animals, 6 Mythical, 7 Terrain; hidden Boss tab and unpaintable Ape Cavalry excluded on both sides |
```

## Row 2 - Per-unit base stats

**Bundle.** A script read each def block around its `name:` line and extracted `radius`, `mass`,
`maxHp`, `walkSpeed`, `runSpeed`, `maxSpeed`, `accel`, `decel`, `turnRate`. Def lines: Soldier
`c3:12353-12359`, Flamethrower `:4770-4786`, Grenadier `:4902-4918`, Roman `:5523-5539`, Sniper
`:20469-20485`, Archer `:22267-22283`, Cavalry `:15608-15624`, Ninja `:22793-22809`, Boar
`:22469-22485`, Rat `:13829-13845`, Ant `:14712-14728`, Ape `:17241-17257`, Alligator
`:2096-2112`, Piranha `:5182-5198`, Snake `:20777-20793`, Cheetah `:23116-23132`, Zombie
`:15220-15237`, Slime `:18705-18722`, Mage `:19144-19160`, Giant `:21352-21371`, Dragon `:1437`
(block through `:1470`), Necromancer `:18319-18335`. The Soldier block is also extracted verbatim
in `m466:27-66`.

**Ours.** `assets/data/unit-stats.json` is deserialised by `src/sim/defs.rs:30-115` and loaded in
`src/sim/defs_table.rs:111-121`. For all 22 defs, `hp`, `mass`, `radius`, `walkSpeed`, `accel`,
`decel` and `turnRate` equal the bundle numbers. `runSpeed` and `maxSpeed` also match except for
two entries that the extraction left `null`.

**Unrecorded mismatch 2a, Cheetah max speed.** Bundle `maxSpeed: x` at `c3:23129`, with
`const x = 380` in the same module at `c3:23108`. Ours `maxSpeed: null` in the JSON; the field
falls back to 120 in `src/sim/motion.rs:65` and to 120 again in
`src/sim/step_move.rs:375-380`. The steer clamps the goal to that value at `motion.rs:75-81`.
Reachability: every `Advance`, `Engage`, `Charge` and `Flee` goal goes through `step_speed`
(`step_move.rs:51,86,99,107,121,130`). Bundle desired speed is `runSpeed` 170 with a 380 cap
that never binds; ours is 120. The Cheetah runs 29 percent slower than the bundle and is outrun
by the Rat (140), reversing the bundle's speed order among animals. Large.

**Unrecorded mismatch 2b, Slime run speed.** Bundle `runSpeed: _ / O` at `c3:18718`, with
`_ = 62` and `O = 0.32` at `c3:18698-18699`, so 193.75 px/s. Ours `runSpeed: null`, falling back
to 100 in `step_move.rs:377-378`. Reachability: same `step_speed` call sites as 2a; the Slime's
230 max speed does not rescue it because the goal itself is 100. The Slime moves at 52 percent of
the bundle's run speed. Large.

**Stale citation.** `c3:1470-15934` spans roughly 14,000 lines and omits the Dragon (`:1437`),
Giant (`:21352`), Boar (`:22469`) and Cheetah (`:23116`) blocks among others. Replace it with the
def-line list above.

**Verdict:** match for 20 of 22 defs; two unrecorded speed mismatches; stale bundle citation.

**Proposed row text:**

```
| 2 | Per-unit base stats | differs | `assets/data/unit-stats.json`, `src/sim/defs.rs:30-115`, `defs_table.rs:111-121`, `motion.rs:58-81`, `step_move.rs:375-380` | `c3:12353`, `:4770`, `:4902`, `:5523`, `:20469`, `:22267`, `:15608`, `:22793`, `:22469`, `:13829`, `:14712`, `:17241`, `:2096`, `:5182`, `:20777`, `:23116`, `:1437`, `:15220`, `:18705`, `:19144`, `:21352`, `:18319` | hp/mass/radius/walk/accel/decel/turn agree for all 22 defs; two speed fields are null here and read fallbacks: Cheetah maxSpeed 380 (`c3:23108`, `:23129`) against 120, and Slime runSpeed 193.75 (`c3:18698-18699`, `:18718`) against 100, so both move far slower than the bundle |
```

**Fail-on-old assertions** (new tests, not run here):

```
assert_eq!(crate::sim::motion::motion_for(defs::index_of("Cheetah")).max_speed, 380.0); // today 120
assert_eq!(UNIT_DEFS[defs::index_of("Slime")].run_speed, Some(193.75));                 // today None
```

## Row 3 - Per-def projectile block

**Bundle.** The shot function `Lt` at `c3:11440-11496` reads `damage`, `damageJitter`,
`projectileSpeed`, `range` (life `1.3 * range / speed` at `:11455`), optional `tracer` (`:11465-11466`),
optional `smokeTrail`, optional `penetration` default 1 (`:11468-11469`) and `noiseRadius`
(`:11493`). The Soldier config at `c3:12333-12349` carries speed 760, damage 30, jitter 8,
noise 260, magazine 8, reload 2.4, spread 0.16, aimTolerance 0.12, movingPenalty 0.8. Sniper
`c3:20440-20460`: range 450, speed 2250, damage 70, jitter 10, noise 420, tracer 140,
penetration 3, magazine 5, reload 3.6, spread 0.012, **aimTolerance 0.08**, movingPenalty 3,
steadySpeed 12. Grenadier `c3:4881-4892`: radius 50, damage 125, minFalloff 0.2, push 220, stun
0.5, noise 380, hatChance 0.6. Mage `c3:19127-19136`: radius 30, damage 30, minFalloff 0.4,
push 170, stun 0.3, noise 200, hatChance 0.2, plasma true. Flame spawn `c3:4844-4869`: angle
`e + 0.22 * rng.tri()`, speed `300 * rng.range(0.85, 1.1)`, life `0.5 * rng.range(0.85, 1.1)`,
damage 2, noise amplitude 0.03 at radius 180. Archer `c3:22261-22262` and `c3:22379-22388`:
`A = 0.45`, `S = 1/520`, damage `45 + 6 * rng.signed()`.

**Ours.** `src/sim/projectile_def.rs:25-48` declares only optional keys; absent keys fall back to
unit-like defaults, never to an invented stat. `LIFE_FACTOR 1.3` at `:50-51`, Archer constants at
`:57-65`, speed/life/spread/penetration accessors at `:93-129` and `:178-188`. `attack_fire.rs:23-140`
reads them. Every value above is present except the two below.

**Unrecorded mismatch 3a, Sniper aim tolerance.** Bundle `aimTolerance: 0.08` at `c3:20455`; ours
has no `aimTolerance` key in the Sniper projectile object, so `ProjectileDef::aim_tolerance()`
returns `f32::INFINITY` (`projectile_def.rs:133-134`). The gate at `attack_fire.rs:50` therefore
never holds a shot. Reachability: every Sniper shot, especially the first after acquiring a target
or after a move while `facing` lags the lead angle. The reference holds fire until the body points
within 0.08 rad (about 4.6 degrees) of the aim; ours fires immediately, so early volley shots go
wide despite the 0.012 spread. Medium.

**Unrecorded mismatch 3b, Flame speed and life.** Bundle speed is `300 * rng.range(0.85, 1.1)`
(255 to 330) and life is `0.5 * rng.range(0.85, 1.1)` (0.425 to 0.55 s) at `c3:4850` and
`c3:4859`. Ours stores `speed: 255` in the JSON (the bundle's lower bound) and computes life as
`1.3 * 80 / 255 = 0.408 s` at `attack_fire.rs:83` and `projectile_def.rs:107-113`. Reachability:
every Flamethrower shot at a 1/30 s cadence. Ours flies at the slowest reference speed with no
per-shot jitter and a fixed, shorter life, so the flame front lags the reference by roughly 15
percent in travel time. Medium.

**Inert key.** `hat_chance` is declared at `projectile_def.rs:43` but has no reader anywhere in
`src/`. The bundle's `hatChance` lives on blast configs and is read at `c3:11162`. No Sfx or sim
path consumes it here, so it has no behavioural size. `smokeTrail`/`smoke` (`c3:11467`, `:20447-20448`)
has no port counterpart; it is a draw concern, not a stat.

**Verdict:** mostly match; two unrecorded mismatches; citation covers only `Lt` and the Soldier
config, not the other per-def blocks.

**Proposed row text:**

```
| 3 | Per-def projectile block | differs | `sim/projectile_def.rs:25-48,93-134`, `attack_fire.rs:23-83` | `c3:11440-11496`, `:12333-12349`, `:20440-20460`, `:4881-4892`, `:19127-19136`, `:4844-4869`, `:22261-22262`, `:22379-22388` | optional keys and no invented stat; two gaps: Sniper aimTolerance 0.08 (`c3:20455`) is missing here and the gate at `attack_fire.rs:50` never holds fire, and Flame speed 300*rng(0.85,1.1) with life 0.5*rng(0.85,1.1) (`c3:4850`,`:4859`) is fixed at 255 and 0.408 here; `hat_chance` is declared but unread |
```

**Fail-on-old assertions:**

```
assert_eq!(UNIT_DEFS[defs::index_of("Sniper")].projectile.as_ref().unwrap().aim_tolerance, Some(0.08)); // today None
assert_eq!(UNIT_DEFS[defs::index_of("Flamethrower")].projectile.as_ref().unwrap().speed, Some(300.0));  // today 255
```

## Row 4 - Projectile hit resolution and causes

**Bundle.** Two resolution paths are cited. The shared penetration helper at `c3:3542-3546`
multiplies remaining damage by `(pen - density) / pen`, subtracts density from pen and records the
passed body. The shared sweep at `c3:6322-6389` skips dead bodies and the last passed body
(`:6322`), plasma adds radius 4 (`:6302`), density is `O.c[type].density ?? 1` plus 2 when a
shield faces the shot (`:6356-6362`), a blast uses `B.i` with the live owner (`:6341-6353`), and a
direct hit uses `B.h` with the live owner (`:6384-6389`) which stamps Blow at `c3:11003`. Blast
stamps Blast at `c3:11139`. The dispatch at `c3:6280-6291` routes Flame to `ct`, Grenade to `lt`,
Arrow to `ft`; all other kinds use the shared sweep.

**Ours.** `src/sim/projectile_step.rs:33-152` shares one step: wall branch `:42-64`, barrel branch
`:69-110`, body hit `:111-146`, penetration `:137-144`, damage with `CAUSE_BLOW` at `:122` and
dead-owner credit at `:177-182`. `projectile_hit.rs:18-47` is the nearest-body sweep with plasma
radius 4 and the passed-body skip; `:51-56` adds shield density 2. `damage.rs:85-112` applies the
hit. `blasts.rs:75`, `explosion.rs:132` and `specials_blast.rs:69` stamp `CAUSE_BLAST`.

**Matches.** Blow versus Blast versus Other causes, the penetration arithmetic, shield density
+2, plasma radius 4, dead-owner credit and the passed-body skip all agree.

**Unrecorded mismatch 4a, per-unit density.** Bundle `density` is declared per def: Giant 5
(`c3:21360`), Dragon 6 (`:1447`), Cavalry 2 (`:15615`), Boar 1.5 (`:22476`), Ape 1.5 (`:17249`),
Cheetah 1.2 (`:23122`), Rat 0.3 (`:13837`), Piranha 0.6 (`:5192`), Snake 0.6 (`:20785`), Slime
0.3 (`:18711`), hill and props 99 (`:15051`, `:23497`). Ours hardcodes `DEFAULT_DENSITY = 1.0`
at `projectile_step.rs:19` and uses it at `:136`. Reachability: every body hit by a bullet or
plasma bolt. A Soldier round (pen 1) stops on a Giant in the bundle (`1 > 5` false) but penetrates
and continues in ours (`1 > 1` true). Large for every large body; shields still add the same 2.

**Unrecorded mismatch 4b, Flame path.** Bundle `ct` at `c3:3565-3661` damps velocity by
`max(0, 1 - 2.5 * dt)` each tick (`:3570-3571`), damages only bodies whose def declares
`flammability > 0` (`:3635`), grows the hit radius with projectile age (`:3612`, `:3642`) and
pushes an alight target (`:3648-3655`). Ours sends flame projectiles through the generic body
sweep, so it damages every enemy body for full `CAUSE_BLOW` damage at a fixed radius and suffers
no damping. Reachability: every Flamethrower shot. A body with zero flammability, such as the
Dragon (`c3:1470`), takes damage from a flame in ours but is skipped by the bundle. Large.

**Unrecorded mismatch 4c, Arrow path.** Bundle `ft` at `c3:3822-3915` resolves only when the
projectile's life expires, then checks for a body within 5 px of the final point (`:3835-3854`);
it also redirects to a perch, applies `eyeShot` blind, sticks the arrow and pushes on hit. Ours
uses the same swept overlap as bullets at every tick (`projectile_hit.rs:18-47`), with no life-end
gate, no 5 px endpoint test and no eye-shot or stuck-arrow branch. Reachability: every Archer
shot. A bystander crossed mid-flight is hit in ours and missed by the bundle; this changes hit
rate materially in crowds. Large.

**Verdict:** causes, penetration formula and owner credit match; three unrecorded hit-resolution
mismatches.

**Proposed row text:**

```
| 4 | Projectile hit resolution and causes | differs | `sim/projectile_step.rs:33-152,177-182`, `projectile_hit.rs:9-56`, `damage.rs:85-112` | `c3:3542-3546`, `:6280-6291`, `:6322-6389`, `:11003`, `:11139`, `:3565-3661`, `:3822-3915` | Blow/Blast causes, pen arithmetic, shield density +2 and dead-owner credit match; unrecorded gaps: per-unit density (Giant 5, Dragon 6, etc.) is hardcoded to 1 here; Flame uses the generic full-damage sweep instead of `ct`'s flammable-only damped path; Arrow uses a swept hit each tick instead of `ft`'s life-end 5 px endpoint check |
```

**Fail-on-old assertions** (behavioural, through the real step):

```
// pen-1 shot into a Giant: bundle consumes the projectile, ours leaves it alive
assert!(!w.projectiles[0].alive);
// flame crossing a zero-flammability Dragon: bundle leaves hp unchanged
assert_eq!(dragon.hp, hp_before);
// arrow crossing a bystander before its aim point: bundle leaves the bystander unhurt
assert_eq!(bystander.hp, hp_before);
```

## Row 5 - Shield arc block

**Bundle.** `c3:11028-11040`: no shield means 0; a vector shorter than 0.001 means 0; otherwise
`(dx * cos(heading) + dy * sin(heading)) / len >= arc` returns `block`, else 0. Roman declares
`arc: 0.5, block: 0.5, brace: 40` at `c3:5525` through `:5530` (and `brace` is read at
`c3:341-350`).

**Ours.** `src/sim/damage.rs:49-65` is the same test, with `u.facing` in place of the bundle's
`u.heading`; `apply` and `apply_cause` fall back to the attacker's position at `:90-93`, matching
the bundle's `T` fallback at `c3:10996-10998`. `src/sim/defs.rs:14-22` carries `arc`, `block` and
`brace`, and the JSON declares 0.5/0.5/40 for Roman.

**Verdict:** match. `facing` versus `heading` is the recorded port-level difference in row 28,
where brains write the drawn angle directly instead of keeping a separate pair.

**Proposed row text:** unchanged, optionally with the Roman declaration citation added:

```
| 5 | Shield arc block | match | `sim/damage.rs:49-65`, `sim/defs.rs:14-22` | `c3:11028-11040`, `:5525-5530` | identical dot-vs-facing test and fallback to attacker position; facing replaces the bundle's heading as recorded in row 28 |
```

## Row 6 - Plague carrier, 4 s onset, 0.7 mult

**Bundle.** Module 489 constants at `c3:12448-12462`: `d = 4` onset, `f = 24` duration,
`m = 0.3` jitter, `v = 0.75`, `y = 0.7` damage multiplier, `w = 2` HP drain, `x = 0.05` morale
drain, `k = 0.25` spread past onset, `A = 0.5` before onset, `S = 0.15` **carrier spread**,
`M = 3` spread radius, `E = 0.22` cough chance, `O = 0.8` cough interval, `_ = 16` and `j = 0.25`
for the cough's extra spread. `R()` at `:12474-12476` is the onset predicate. `T()` at
`:12463-12473` excludes infected, recovered, undead, prop and declared carriers. `N()` at
`:12484-12514` clears plague on burn (`:12495-12497`), drains HP and morale only past onset and
only when `n.morale.canBreak` (`:12503-12510`), then calls `I()` at `:12512` for every carrier
and infected body with `r = S` for carriers and `k` or `k * A` for others. `P()` at `:12515-12520`
queues the cough and calls `I(t, i, 16, 0.25)`. The `T` damage applier multiplies damage by `y`
for an attacker past onset at `c3:10999`.

**Ours.** `src/sim/plague.rs:20-48` declares ONSET 4, DURATION 24, DURATION_JITTER 0.3,
DAMAGE_MULT 0.7, HP_DRAIN 2, MORALE_DRAIN 0.05, SPREAD_PAST_ONSET 0.25, SPREAD_BEFORE 0.125,
SPREAD_RADIUS 3. `past_onset` at `:50-54`, `infectable` at `:59-68`, `infect` at `:72-83`,
`tick` at `:88-133` and `spread` at `:137-161`. `damage.rs:103-105` applies the 0.7 attacker
penalty. `plague_cough.rs:18-32` queues the cough.

**Matches.** Onset, 0.7 multiplier, duration and jitter, HP drain, spread radius, cough interval
and chance, burn clearing for an infected body, and the attacker-side scope of the multiplier all
agree.

**Unrecorded mismatch 6a, carrier spread.** Bundle `S = 0.15` at `c3:12457`, used for every
carrier at `:12493` and `:12512`. Ours has no carrier constant; `plague.rs:126-131` chooses 0.25
when past onset and 0.125 otherwise, and a Rat carrier is never past onset, so every Rat spreads
at 0.125 per second. Reachability: every tick of every Rat (`plague_carrier: true` at `c3:13861`
and in the JSON). That is about 17 percent fewer infections per second than the reference.
Medium.

**Unrecorded mismatch 6b, morale drain gate.** Bundle drains morale only when the victim's own
morale block sets `canBreak` (`c3:12508-12509`). Ours drains at `plague.rs:114-115` for every
infected non-carrier, regardless of `canBreak`. Reachability: any plague victim whose def our
`morale_table::for_unit` maps to `STEADY` (Flamethrower, Grenadier, Sniper, Archer, Mage,
Necromancer, Giant, Boar, Alligator, Snake, Slime, Dragon, Ant). The 0.05 per second drain is
small on its own, but it compounds row 7's missing break blocks. Medium-low.

**Unrecorded mismatch 6c, cough does not spread.** Bundle `P()` calls `I(t, i, 16, 0.25)` at
`c3:12520`, giving infected bodies an extra 16 px, 25 percent infection roll each cough.
`src/sim/plague_cough.rs:18-32` sets `cough_at`, arms `react` and emits the sound, but never calls
`spread`. Reachability: every cough after 0.8 s past onset; the test at `:54-64` only checks that
a sound was written. This removes the reference's main burst infection path in a cluster. Large.

**Verdict:** constants and onset match; three unrecorded mismatches.

**Proposed row text:**

```
| 6 | Plague carrier, 4 s onset, 0.7 mult | differs | `sim/plague.rs:20-161`, `damage.rs:102-109`, `plague_cough.rs:18-32` | `c3:10990`, `:10999`, `:12448-12534` | onset 4, mult 0.7, drain 2/0.05, radius 3 and burn clearing match; unrecorded: carrier spread is 0.125 here against 0.15 at `c3:12457`, morale drain lacks the `canBreak` gate at `c3:12508`, and the cough's `I(t,i,16,0.25)` infection burst at `c3:12520` is absent |
```

**Fail-on-old assertions:**

```
assert!((plague::carrier_spread_rate() - 0.15).abs() < 1e-6);   // today no such rate, effective 0.125
assert_eq!(w.units[sniper].morale, morale_before);              // today the drain applies to a STEADY unit
assert_eq!(neighbour.plague, 0.0);                              // after a cough roll that should infect at radius 16
```

## Row 7 - Morale formula, break/rally

**Bundle.** The system pass at `c3:6105-6144` reads
`f = baseline * bravery - max(0, odds - 1) * oddsWeight - fear * fearWeight - casualty * casualtyWeight - wound * woundWeight`
(`:6110-6115`), clamps to 0..1 (`:6116`), moves morale by `(f - m) * min(1, rate * dt)` with
`rate = dropRate` when falling and `recoverRate` otherwise (`:6118-6121`), breaks when
`state != Flee && canBreak && m < breakAt && !holdsNerve` (`:6123-6132`) with a `panicFear` splat
at radius 70 (`:6133-6138`), and rallies in the `else` branch when `m > rallyAt && stateTime > minFleeTime`
(`:6140-6143`).

**Ours.** `src/sim/morale.rs:36-44` is the same five-term formula with the same clamp;
`:57-65` is the same rate step; `:68-75` is `canBreak && m < breakAt` and
`m > rallyAt && stateTime > minFleeTime`. `state.rs:145-166` runs break before the Flee branch,
so an already fleeing unit stays Flee until it rallies. `step.rs:101-140` wires casualty, fear,
bravery, the state decision and the 70 px panic splat (`fear.rs:57-59`).

**Matches.** Every term in the formula, the clamp, the rate step and both guards match. The
`state != Flee` and `holdsNerve` qualifiers are inert or equivalent here: the `Flee` branch in
`state.rs:157-164` already prevents a re-break, and `holdsNerve` is only declared by the Giant at
`c3:23349-23352`, which has no breakable block in our table (see below).

**Divergence documented elsewhere but not in this row.** Bundle morale weights and the splatted
`deathFear`/`panicFear` are scaled by `SCALE = 0.3` in `morale_table.rs:74,84-85`, from
`fear.rs:47`. Row 9 records this as an accepted amplitude scale; row 7's "all terms agree" should
cross-reference it.

**Unrecorded mismatch 7a, missing breakable blocks.** Bundle shares the Soldier morale block
(`canBreak: !0`, breakAt 0.22, rallyAt 0.55, minFleeTime 2.5, deathFear 1, panicFear 0.5 at
`m466:68-84`) with Flamethrower (`c3:4799`), Grenadier (`:4930`), Sniper (`:20501`), Archer
(`:22295`), Mage (`:19174`) and Necromancer (`:18349`), all via `n(466)`. Giant spreads the same
block with baseline 1, oddsWeight 0.1, hitShock 0, breakAt 0.08 and a `holdsNerve` guard
(`c3:21396-21402`, `:23349-23352`). Ours maps every one of these seven names to `STEADY`
(`morale_table.rs:124`), so `can_break` is false, `break_at` is 0 and no death or panic fear is
splatted (`morale_table.rs:33-50`, `:133-145`). Reachability: `step.rs:101` resolves the block by
def name on every unit every tick. The entire ranged backline and the Giant never rout in ours,
and their deaths add no faction fear. Large.

**Unrecorded mismatch 7b, non-breaking blocks zeroed.** Bundle gives Boar baseline 0.9,
oddsWeight 0.1, casualtyWeight 0.15, woundWeight 0.8, deathFear 0.4 (`c3:22470-22495`);
Alligator baseline 0.9, casualtyWeight 0.05, woundWeight 0.5 (`:2096-2120`); Snake similar
(`:20777-20801`); Ant baseline 1 with deathFear 0.1 (`:14712-14740`). Ours gives all four
`STEADY` (baseline 1, all weights 0, deathFear 0 except the explicit table entries at
`morale_table.rs:139-141`). None can break in either build, so the visible effect is limited to
morale display and the absence of the Ant's death-fear splat. Low.

**Verdict:** formula and guards match; one divergence documented only in row 7's absence, one
unrecorded large mismatch in the breakable-unit table and one low-impact zeroed table.

**Proposed row text:**

```
| 7 | Morale formula, break/rally | differs | `sim/morale.rs:36-75`, `morale_table.rs:33-126,133-145`, `state.rs:145-166`, `step.rs:101-140` | `c3:6105-6144`, `m466:68-84`, `:4799`, `:4930`, `:20501`, `:22295`, `:19174`, `:18349`, `:21396-21402`, `:23349-23352` | all five terms, clamp, rate step and break/rally guards agree; fear weights and splats carry row 9's 0.3 scale; unrecorded: the Soldier morale block shared by Flamethrower, Grenadier, Sniper, Archer, Mage and Necromancer, plus the Giant's breakAt 0.08 with holdsNerve, are all STEADY here, so those seven never break and splat no fear |
```

**Fail-on-old assertions:**

```
assert!(for_unit("Sniper").can_break);        // today false
assert_eq!(for_unit("Giant").break_at, 0.08); // today 0.0
assert_eq!(for_unit("Flamethrower").break_at, 0.22); // today 0.0
```

## Row 8 - Cohort casualty ratio

**Bundle.** `c3:2844-2849` increments both `size` and `joined` on join and decrements both on
`leave`; `casualtyRatio(g)` at `:2867-2870` is `joined > 0 ? 1 - size / joined : 0`; `update` at
`:2871-2895` recomputes live size from the unit array. `leave` is called on erase (`:6966`) and on
unit-type replacements such as Cavalry to Horse (`:15872`), not on ordinary death. The morale pass
reads the ratio at `:6107`.

**Ours.** `src/sim/world.rs:57-84` stores `joined`, `size` and `casualty_ratio()` as
`1 - size / joined`; `:117-130` enrolls, `:132-141` returns 0 for an ungrouped unit, and
`:143-157` recounts live size without shrinking `joined`. `battle.rs:187-188` calls
`sync_cohorts()` each tick. `step.rs:102` reads the ratio for the morale target. This matches the
bundle for battle deaths; the port never performs the bundle's `leave` on a type replacement, but
its only replacement (raise) is already covered in row 22.

**Stale citation.** The row cites `step.rs:69`. That line is a Giant wind-up comment
(`step.rs:69-70`), not casualty bookkeeping. The live reads are `step.rs:102`, `world.rs:76-82`,
`:133-141`, `:146-157` and `battle.rs:187-188`.

**Verdict:** match; stale source citation.

**Proposed row text:**

```
| 8 | Cohort casualty ratio | match | `sim/world.rs:57-84,117-157`, `battle.rs:187-188`, `step.rs:102` | `c3:2844-2849`, `:2867-2875`, `:6107` | one cohort per team as recorded in row 10; ratio `1 - size/joined`, joined monotonic for battle deaths, live size recounted each tick |
```

No fail-on-old assertion is warranted; this is a citation-only change.

## House rules observed

`rg` used for searches, `read` for line ranges, `fd` not needed, no `python3`, no background shell,
no source edits, no build, no capture, no commit. Two temporary analysis scripts were written under
the approved opencode temp directory and are deleted in this turn.
