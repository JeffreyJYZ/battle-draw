# Battle Draw — sim lane

Ported from `/Users/jyz/dev/rdm/battle-draw-recon/SIM-EXTRACTION.md` and the
reconstructed bundle `c3e6031.pretty.js`.

## Modules
- `clock.rs` fixed timestep (60 Hz, dt 1/60, cap 0.25, max 4).
- `rng.rs` SplitMix64.
- `defs.rs` unit defs from `assets/data/unit-stats.json`; `strength` defaults to
  `mass`; appends `SoldierAnt`.
- `spawn.rs` stroke area → stamps, for units and for terrain.
- `morale.rs` per-unit morale block, break and rally guards.
- `motion.rs` accel / decel / turn_rate / mass locomotion.
- `world.rs` `Unit`, `World`, `Terrain`, spatial grid (cell 64), `time`.
- `state.rs` six-state machine (`Idle, Advance, Engage, Alert, Charge, Flee`).
- `step.rs` per-unit transition, movement by state, attack dispatch.
- `damage.rs` generic applier `T`, shield arc `R`, push forces, strike.
- `attack.rs` targeting dispatch, projectiles, splash, summoning, specials.
- `specials.rs` the unit → special map and its extracted constants.
- `specials_apply.rs` the special effects themselves.
- `combat.rs` targeting, projectile travel.
- `terrain.rs` kinds, constants, brush↔kind mapping.
- `terrain_hazards.rs` solids, fluids, barrels, mines.
- `colony.rs` colony spawn rules.
- `battle.rs` setup, tick, lifecycle, win, result.
- `snapshot.rs` renderer view (fields unchanged).

## `T` as implemented
```
T(target, base, attacker, px?, py?):
  if hp[target] <= 0: return 1
  m = 1
  if attacker >= 0: m = 1 - shield_block(target, pos[attacker])
  if attacker >= 0: base *= ATTACKER_BUFF (1.2, reconstructed `d.c`)
                    base *= clamp(atk.strength / target.strength, 0.25, 4)
  if water_armor && wet(target): base *= water_armor
  hp[target] -= base * m
  flash = m < 1 ? 0.4 : 1; morale -= hit_shock * m
  return m
```
`shield_block` is the extracted `R`: `dot(offset, facing)/|offset| >= arc` →
`block`, else 0.

Melee is push, not HP subtraction: `strike` applies `PUSH_CARRY 60` (weak) or
`PUSH_STRIKE 120` and enters `Charge`.

## Terrain creation — extracted, not invented
The seven terrain brushes are catalogue ids 22..28 (`src/data.rs`) and the
reference paints them as terrain tools, not units (`c3e6031.pretty.js:9757-9786`:
Wall, Water, Ice, Mines, Banana Peel; Barrel and Tree are props with their own
unit-level bodies, `18100-18127`, `23489-23503`).

`spawn::spawn_terrain` walks every terrain-brush stroke with the **same area
rule as units**:
- area = `PI*d*d` for the first point plus `2*d*length` per segment
  (`assets/data/battle-constants.json`, `REPORT.md:33`, `src/budget.rs`);
- one stamp per `brush_spacing` cell, `spacing^2 * sqrt(3)/2` of area each
  (`drawUnitAreaFactor` 0.8660254);
- stamps every `spacing` along the stroke, first one half a spacing in, stopping
  at the area budget or the stroke's length.

`spacing` is the kind's own painted footprint (twice its radius: Wall 14,
Water/Ice 20, Mines 9.45 = `MINE_R`, Banana 16 = `PEEL_HALF`, Barrel 9, Tree
5.5 — `c3e6031.pretty.js:18100`, `23490`), so density does not depend on the
width a player drew with; `width` widens each painted stamp instead. The one
consequence worth stating: a terrain stamp keeps the kind's extracted footprint
as the minimum radius, which is *approximated* where the silhouette is not a
circle (a wall is 2.5× as wide as it is tall).

`Battle::new_normal` extends `w.terrains` from **both** drawings, so a wall,
pool, mine field or peel pile drawn anywhere on the canvas is part of the field
(the midline split applies to units only).

## Morale and flee — extracted
Extracted per-unit block (`module466.txt:68-84` for Soldier, the same shape per
unit) and the system pass (`c3e6031.pretty.js:6098-6146`):
```
f = baseline*bravery - max(0, odds-1)*oddsWeight - fear*fearWeight
    - casualtyRatio*casualtyWeight - wound*woundWeight      // wound = 1 - hp/maxHp
m += (f - m) * min(1, rate*dt)                              // drop if f < m, else recover
if state != Flee && canBreak && m < breakAt  -> Flee
else if m > rallyAt && stateTime > minFleeTime -> Idle
```
Also extracted: flee at `hp < 0.5 * maxHp` regardless of morale
(`4319`); a unit in Flee retreats along `-threat` (`11504`), i.e. away from its
target / enemy centroid; a fleeing unit never returns straight to Engage, it
lands on Idle and re-decides (`6141-6142`).

Imported numbers (`src/sim/morale.rs`): Soldier `0.82/0.22/0.55/2.5/3.2/0.2`,
Roman `0.92/0.20/0.50/2.0/2.5/0.35`, Ape `0.85/0.12/0.45/3.0/2.5/0.12`,
Cheetah `0.85/0.30/0.45/2.5/3.0/0.35`. Every other unit carries an explicit
`canBreak: !1` in the extraction and keeps `STEADY` (never breaks).

*Approximated*: `bravery` (no column in the JSON) is 1.0; the casualty-ratio and
fear terms are 0 because the port has neither groups nor fields; `odds` is the
target's strength over the unit's.

## Movement — extracted
Holonomic steer `tt` (`c3e6031.pretty.js:17100-17140`) and vehicle steer `et`
(`17141-17175`), both ported in `src/sim/motion.rs`:
- `accel` moves velocity toward the goal each tick, clamped to
  `accel * dt`; `decel` is the faster brake (`1800 → 600` on Ape);
- `turn_rate` caps the heading change per tick (`turn_rate * dt`);
- speed is capped at `max_speed`;
- `mass` divides acceleration by `sqrt(mass)`, the extraction's own mass scaling
  (`11327`), so a same-`accel`, heavier unit ramps slower. Measured:
  `heavy_unit_accelerates_slower_than_light_over_same_ticks` →
  4× mass reaches exactly half the light unit's speed over the same ticks.

*Approximated*: `vehicle` is true for Boar and Cavalry (the extraction's
`locomotion: Vehicle` rows); a stunned unit coasts at `STUN_ACCEL_FLOOR` 120
(the extraction's `Math.min(accel, K)` with an unnamed `K`).

## Combat specials — what the data specifies
| Unit | Special | Source |
|---|---|---|
| Zombie | infect on bite, 0.8 | `c3e6031:15320`, `turnsWhenKilled` `11049` |
| Slime | split below half HP, 3 generations | `18998-19030` |
| Boar | toss 0.25 + slow 0.6 + stun 0.55, water heal 6 hp/s | `22447-22457`, `1082` |
| Cavalry | toss 0.3 + slow 0.72 + stun 0.6 | `15574-15585` |
| Barrel (terrain) | explode-on-death, r70 / dmg 110 / falloff 0.2 | `18086-18095` |
| Grenadier | explode-on-death: dropped grenade, 25% | `5092-5100` |

Two more the extraction specifies but this port keeps simple:
Necromancer summon (already present) and Grenadier splash (already present).

*Not in the data, so not implemented* (listed rather than invented): an AoE
"explode" unit other than the Barrel prop, a healer unit, a dedicated slow
caster, an infection that spreads without a bite, a corpse that is eaten, and a
Necromancer raise limit beyond the spawn cap.

*Approximated*: `toss` has no z axis in the port, so `tossUp` (450/470) is
replaced by a longer stun; the infection's `1/0` timer means a bitten corpse
rises on the tick it dies.

Ported guards:
- Flee at `hp < 0.5 * maxHp`, plus `morale < breakAt` when `canBreak`.
- Flee never auto-returns to Engage; rallying lands on Idle after
  `minFleeTime`.
- Engage requires `dist <= engage_range`; disengage at `1.5x` (hysteresis).
- Alert only when within `3x` engage range; holds `ALERT_HOLD`.
- Charge entered by strike, released after `CHARGE_HOLD` back to Engage.
- `onDamaged` retreat while carrying: **skipped** (no `subState == Carrying`
  ant path ported; ants use the generic strike).

Reconstructed (extract names the guard, not the number):
- `ATTACKER_BUFF = 1.2`, `ALERT_HOLD = 0.4`, `CHARGE_HOLD = 0.95`,
  `DISENGAGE = 1.5`, `WATER_ARMOR_DEFAULT = 0.8`, `SPAWN_HOLD = 2.5`,
  `FORAGE_CAP = 3`.
- Strength ratio scaling in `T` (blocked to 0.25..4). The extraction says
  strength drives threat/odds, not damage; the port's brief asks for strength
  ratio, so it is applied and labelled reconstructed.

## Colony rule
`Colony::pick(defending)`; spawn at the hill with `facing` toward the enemy
centroid and `vel = 40 * dir`; `colony.spawning` carries the slot id. Colony
state is `Defending` within 400 px of the hill, else `Foraging`. Caps
`MAX_ALIVE = 12` and `SPAWN_HOLD = 2.5` are both reconstructed.

## Tests
`damage_relative_by_strength_ratio`, `shield_blocks_from_front_only`,
`water_armour_softens_damage`, `attacker_buff_applies`,
`transition_idle_to_engage`, `transition_idle_to_advance`,
`transition_advance_to_engage`, `transition_idle_to_alert`,
`transition_alert_to_advance_after_hold`, `transition_alert_to_engage`,
`transition_engage_to_charge_via_strike`,
`transition_charge_to_engage_after_timer`,
`transition_any_to_flee_below_half_hp`,
`transition_engage_to_advance_past_hysteresis`,
`separated_units_close_to_engage`, `colony_spawns_and_consumes`,
`determinism_1000`, `battle_runs`, `bench_5000`.

Terrain: `a_terrain_brush_in_the_drawing_creates_terrain`,
`every_terrain_brush_creates_its_kind`, `a_unit_walks_onto_mines_and_takes_damage`,
`water_slows_a_unit_over_a_tick`, `ice_keeps_a_unit_sliding`,
`barrel_dies_when_stepped_on`, `banana_reverses_a_fast_unit`,
`wall_keeps_a_unit_out`, `a_wall_stroke_makes_wall_terrain_and_no_units`,
`terrain_uses_the_unit_area_rule`.

Morale: `a_unit_below_half_hp_leaves_engage_and_flees`,
`flee_moves_away_from_the_threat`, `a_healthy_unit_does_not_flee`,
`a_fleeing_unit_rallies_back_to_idle_after_min_flee_time`,
`a_unit_that_cannot_break_never_flees_from_morale`,
`morale_falls_when_the_odds_are_bad`, plus the unit-level `morale::tests`.

Specials: `zombie_bite_infects_and_raises`, `slime_splits_once_per_generation_and_halves`,
`boar_heals_only_in_water_below_the_gate`, `barrel_death_blasts_nearby_units`,
`peel_slip_stuns_and_reverses`, `the_specified_units_map_to_their_special`.

Movement: `heavy_unit_accelerates_slower_than_light_over_same_ticks`,
`the_ratio_matches_inverse_sqrt_mass`, `mass_from_the_definitions_is_loaded_and_used`,
`decel_stops_a_braked_unit`, `turn_rate_limits_a_vehicle_heading_change`,
`heavy_unit_reaches_less_speed_in_the_real_sim`.

## Bench
`cargo test --lib bench_5000 -- --ignored --nocapture` → **3.17 s** for
5000 units × 600 ticks (budget 6 s). Release build.

Demo proof: `--demo --no-audio` prints
`DEMO terrain terrains=11 mines=6->1 unit_damage=700 result_frame=true`.

## Not in the extraction
- Numbers behind the reconstructed constants above.
- The exact `d.c` buff and `d.e` predicate.
- Per-unit `waterArmor` / `hitShock` values (JSON carries neither; Alligator's
  extracted `waterArmor: 0.5` is in the bundle but absent from the JSON).
- `SoldierAnt` stats: HP/radius invented to fill the missing type.
- The `onDamaged` ant retreat path (`subState == 2` and damage ≥ 30% maxHp).
- The colony `Forage cap` (`ce`) number.
- A z axis, so `tossUp` and the thrown-body arc are approximated by stun time.
