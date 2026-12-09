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
- `slime.rs` the Slime's leap: hop state, arc and landing Hop (`18751-18924`).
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

## Drawing data the sim rejects

A stroke carries whatever the editor recorded, so a handful of guards keep a corrupt drawing from
hanging the spawner or exhausting memory. These are port guards with no reference counterpart, in
`spawn.rs` and `grid.rs`.

- `stamp_points` returns empty for a stroke with any non-finite point, and for a stroke whose
  squared segment sums overflow `stroke_length` to a non-finite number. Either would otherwise
  walk the length forever (`src/sim/spawn.rs:55-68`).
- Stamps per stroke are capped at `MAX_STAMPS` 8192 (`spawn.rs:41-45`, `:70`), so a finite but
  absurd length terminates too. A real stroke is bounded by the canvas; the densest 4K stroke is
  under 500.
- `FieldGrid::around` clamps its local radius to `MAX_LOCAL_RADIUS` 1024 (`src/sim/grid.rs:42-46`,
  `:114-116`), because the shore distance saturates after three cells and a wider window is all
  interior.
- Lattice spans and indices are computed in `i64` (`grid.rs:52-53`, `:81-83`, `:119-120`): an
  infinite width saturates `tile` at the i32 bounds, and an i32 subtraction would overflow. A
  window can no longer allocate unbounded memory.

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

*Approximated*: the infection's `1/0` timer means a bitten corpse rises on the
tick it dies.

Ported guards:
- Flee at `hp < 0.5 * maxHp`, plus `morale < breakAt` when `canBreak`.
- Flee never auto-returns to Engage; rallying lands on Idle after
  `minFleeTime`.
- Engage requires `dist <= engage_range`; disengage at `1.5x` (hysteresis).
- Alert only when within `3x` engage range; holds `ALERT_HOLD`.
- Charge entered by strike, released after `CHARGE_HOLD` back to Engage.
- `onDamaged` retreat while carrying: ported (see "Ant retreat sub-state").

Reconstructed (extract names the guard, not the number):
- `ATTACKER_BUFF = 1.2`, `ALERT_HOLD = 0.4`, `CHARGE_HOLD = 0.95`,
  `DISENGAGE = 1.5`, `WATER_ARMOR_DEFAULT = 0.8`, `SPAWN_HOLD = 2.5`,
  `FORAGE_CAP = 3`.
- Strength ratio scaling in `T` (blocked to 0.25..4). The extraction says
  strength drives threat/odds, not damage; the port's brief asks for strength
  ratio, so it is applied and labelled reconstructed.

## Colony rule

A colony exists only where the drawing placed ants. The extracted `Ant.init`
(`module527.txt:127-153`) gives a drawn ant a colony of its own team inside 150 px,
or starts one at the ant's position; nothing seeds a colony per team. The hill is a
prop the colony emits later (`c3:4488-4509`, `:4501`) and every later read finds it
by unit type, `u.type[n] === Y.e.AntHill` (`:17181`); the hill brush is itself
`unpaintable` (`module527.txt:414`, palette filter `c3:9737`), so the drawn ant is
what a hill needs.

Ported in `colony_hill.rs` (cluster seeding) and `colony_seed.rs` (`seed_world`). A
battle with no ant drawn has no colony, no foragers and no eggs.

### The hill body

The hill is a real unit, not a marker: `hill.rs` spawns one `Y.e.AntHill` body at
the colony site (`c3:4501`), stamps the owner slot (`u.colony[r] = e + 1`, `:4503`)
and stores its index as `col.hill[e]` (`:4505`). It is `prop: true`
(`module527.txt:413`), so `Unit::is_prop()` keeps it out of every steering,
targeting and counting path: `step::step` returns at once, `combat::nearest_enemy`
skips it, and `World::alive_of` counts only combatants — the extracted
count-by-team reads `TeamLeft`/`TeamRight` only (`c3:14224-14234`), while a hill's
faction is `Ants` (`module527.txt:412`).

It is damageable (`c3:3871`, the arrow special case) and burnable: `fire.rs` is the
extracted burn pass (`c3:13679-13727`), draining `18` HP/s and spreading on
`4 · dt · flammability`. `hill.rs::tick` reads the HP delta to re-arm the alarm
(`c3:4639-4641`, `> 0.5` lost) and kills the colony at zero HP (`:4562`,
`:4524-4561`), which empties the reserve, releases its ants and drops its corpse
claims. `Snapshot::hills` publishes each hill so the renderer can draw it.

`Yt.g` is module 527's export `g` (`module527.txt:12-13`), which resolves to
`j = 3` (`:74`). Nothing is guessed.

### Corpse feeding

A dead body is a claim target (`colony_pour.rs`): within 300 px of the hill, not
already held, not a prop and not a colony's own kind (the extracted `ne`, `c3:4400-4409`).
The colony pours a `Carrying` ant at it (`c3:4670-4677`), `colony_carry.rs` walks it
onto the body and banks `Yt.g * mass`, halved when the corpse is burning
(`c3:4419-4428`). An absorbed ant leaves nothing behind (`u.free`, `module527.txt:351`),
so its slot is recyclable and it is never eaten.

### The alarm window

`col.alarmUntil` (`c3:4641`) gives a 5 s window (`N = 5`, `module527.txt:375`). While
`time < alarm_until` the colony pours defenders every `0.08` s (`c3:4649-4659`) and
returns before the foe or forage arms.

`Colony::pick(defending)` spends a soldier under `Defending`, else a worker; the
extracted pour stamps the sub-state it spawned for (`:4732`). Caps and cadence are
the extracted ones: `LIVE_CAP = 15` (`Qt[e] < 15`), `HATCH_INTERVAL = 3` (`Yt.e`),
`FOOD_PER_EGG = 1.5`, `EGG_CAP = 40`, soldier share `0.2` from `SOLDIER_FROM = 16`
indoors. `SPAWN_HOLD` is an alias of `HATCH_INTERVAL`.

Foragers are `colony_forage.rs`: out to a point `60 + 240·sqrt(rng)` from the hill,
linger `_ = 1.4` s inside 8 px, walk home at `1.3·walkSpeed`, bank `0.3` on arrival
(`module527.txt:274-278`, `:341-352`, `:4577`). The colony steps them at a fixed
1/60 inside `colony::tick`, so `Battle::tick`'s `dt` does not have to be the clock.
`Unit::forage_timer` is a separate field from `Unit::timer` because this port runs
the combat state machine and the colony loop as two paths, and `state::entry_timer`
rewrites `timer` on every combat state change.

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

The colony loop in play (`battle_tests_colony.rs`, all driven through
`Battle::tick`): `a_battle_with_no_ant_drawn_has_no_colony`,
`a_drawn_ant_hill_exists_where_the_ants_were_drawn`,
`a_drawn_hill_produces_foragers_that_return_food`,
`a_drawn_hill_lays_an_egg_and_hatches_it`,
`a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share`,
`the_colony_loop_stays_deterministic_in_play`, `the_gettysburg_of_ants_is_stable`.

The hill body and its fire (`battle_tests_hill.rs`, `battle_tests_hill_fire.rs`):
`a_colony_emits_one_hill_body_at_its_site`,
`the_snapshot_exposes_the_hill_so_the_renderer_can_draw_it`,
`a_hill_takes_damage_from_a_shot`, `a_killed_hill_stops_the_pour_and_releases_its_ants`,
`an_unharmed_hill_keeps_its_colony_pouring`, `the_hill_is_deterministic`,
`a_living_hill_is_not_a_combatant_for_the_win_watch`,
`a_hill_is_never_steered_by_the_combat_brain`,
`a_hill_burns_down_and_its_colony_stops`, `one_fire_plus_one_hit_kills_the_hill`.

Corpse feeding (`battle_tests_corpse.rs`): `the_bank_is_the_extracted_yield_per_mass`,
`a_corpse_is_claimed_hauled_and_banked`, `a_burning_corpse_banks_half`,
`a_corpse_beyond_the_claim_radius_is_left_alone`, `a_corpse_is_only_banked_once`,
`corpse_feeding_is_deterministic_in_play`.

The alarm window (`battle_tests_alarm.rs`):
`the_extracted_window_and_cadence_are_the_constants`,
`an_alarm_window_pours_at_its_cadence_and_expires`,
`a_second_hit_re_arms_a_running_window`, `a_tiny_scrape_does_not_arm_the_window`,
`the_alarm_returns_before_the_forage_arm`, `the_alarm_is_deterministic`.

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
`cargo test --release --lib bench_5000 -- --ignored --nocapture` → **3.27 s**
for 5000 units × 600 ticks (budget 6 s). The hill body, the fire pass, corpse
hauling and the alarm window did not regress the baseline 3.17 s. Determinism:
`determinism_1000` still passes (same seed, 1000 ticks, identical result), and each
of the three new systems has its own in-play determinism test.

Demo proof: `--demo --no-audio` prints
`DEMO terrain terrains=11 mines=6->1 unit_damage=700 result_frame=true`.

## Not in the extraction
- Numbers behind the reconstructed constants above.
- The exact `d.c` buff and `d.e` predicate.
- Per-unit `waterArmor` / `hitShock` values (JSON carries neither; Alligator's
  extracted `waterArmor: 0.5` is in the bundle but absent from the JSON).
- `SoldierAnt` stats: HP/radius invented to fill the missing type.
- The colony `Forage cap` (`ce`) number.

## z axis, toss and airborne exclusion (item 1, extracted)
The port now carries `Unit::z` (height px) and `Unit::vz` (vertical speed px/s),
matching the extracted `this.z` / `this.vz` (`c3e6031:13325`, `2597`). Physics
from the toss routine `Ot` and the per-tick integration:

- Gravity `lt = 900` px/s² (`c3e6031:11269`; the leftover hat physics repeats it
  as `g = 900` and `z + h*e - 450*e*e` = `-0.5*900*e²`, `27153`).
- `Ot(t, i, dirX, dirY, tossSpeed, tossUp)` (`11325-11351`): for a body of
  mass `< HEAVY_MASS 8` (`ot`, `11267`), `vz = tossUp * 1/sqrt(max(1,mass))` and
  the horizontal speed is `tossSpeed * 1/sqrt(max(1,mass))` blended 0.3 with the
  old velocity. A heavy body (mass ≥ 8) is shoved instead, `vx += dirX*tossSpeed*
  l*0.5` (`ct`), and never rises. Airtime `2·vz/g`, stun `airtime + 0.3` (`mt`).
- Per-tick (`17029-17034`): `vz -= 900*dt; z += vz*dt`; on reaching the ground,
  stun to `0.3` and fall damage `8 * impactSpeed / 400` (`gt`/`vt`, `11434`).
- Airborne bodies (`Et(units,i) = z > 0 || vz > 0`, `11322`) are skipped by
  ground melee and contact: guards at `76-77`, `1679`, `1894`, `5269`, `6217`,
  `8412`, `22873`. Ported in `attack::attack`, `combat::projectile_hits` and the
  terrain passes.

Copied constants: `GRAVITY 900`, `HEAVY_MASS 8`, `HEAVY_SHOVE 0.5`,
`LAND_STUN 0.3`, `FALL_DAMAGE 8`, `FALL_REF_SPEED 400` (`c3e6031:11267-11285`);
Boar `tossUp 450 / tossSpeed 170` (`22458-22459`), Cavalry `470 / 190`
(`15577-15578`). Toss tests: `a_boar_toss_peaks_at_the_extracted_height_and_lands`,
`an_airborne_unit_cannot_be_reached_by_ground_melee`, `a_heavy_body_is_shoved_not_tossed`,
`landing_applies_the_extracted_fall_damage`.

## Terrain footprints (item 2, extracted)
A terrain entry now carries a `shape` (`terrain::Shape`), used for spawn,
collision and hazard radius:

- `Wall` is a ridge **box**, `radius` wide by `radius/2.5` deep (aspect `2.5`,
  the silhouette's horizontal stretch, `c3e6031:22228` wall shader). A body is
  pushed out along the shallower axis (`terrain_hazards::apply_solids`).
- Every other kind is a `Circle` of its extracted radius (Water/Ice 20, Mines
  9.45, Banana 16, Barrel 9, Tree 5.5).
- A `Tree` keeps a trunk circle but also answers `canopy_radius() = radius *
  3.2` (`TREE_CANOPY`), the extracted ratio between a tree's drawn body and its
  collision radius (`c3e6031:26243`, `26814`). `snapshot::SnapTerrain` exposes
  `aspect` (0 for a circle) and `canopy` (0 for a non-tree) so the renderer can
  draw the box and the leaf disc.

Tests: `a_wall_is_a_wide_box_not_a_circle`,
`a_tree_has_a_canopy_wider_than_its_trunk`.

## Ant retreat sub-state (item 3, extracted)
The extracted six-value ant `subState` (`O` in `module527.txt:65-71`:
`Home, Digging, Defending, Foraging, Returning, Carrying`) is ported in
`colony::state` constants. The `Carrying` retreat-on-damage path:

- A strike sets the ant's mid-strike marker `2` (`c3e6031:23433`).
- `onDamaged` (`23353-23356`): `2 === u.subState[i] && damage >= 0.3 * maxHp[i]`
  calls `L`, the retreat (`23441-23448`): sub-state to `Home`, state `Idle`,
  timer `+2.5 s`. Ported as `colony::retreat_on_damage`, called from
  `damage::apply` for an ant kind.
- `step_carry` walks a `Carrying` ant to its hill and returns it to `Home` on
  arrival, the `module527.txt:263-266` branch.

Tests: `an_ant_retreats_only_when_the_blow_is_heavy_enough`,
`an_ant_out_of_the_carry_state_does_not_retreat`,
`damage_through_the_applier_retreats_an_ant`.

## Morale cohorts (item 4, extracted)
The reference groups units into cohorts (`groups`, `c3e6031:6876`), and a
cohort's `casualtyRatio = 1 - size/joined` (`2867`) feeds the morale target's
`casualtyWeight` term (`6107`, `6114`). Ported as `World::cohorts` (`Cohort {
joined, size }`), `join_cohort`, `sync_cohorts` (recounts survivors each tick)
and `casualty_ratio`. `Battle::new_normal` enrolls each side as one cohort
(`joined = size = member count`); spawned ants join their colony's cohort.

Per-unit `fear` and `casualty` weights now read real inputs (a unit's sampled
fear and its cohort ratio), not zero: Soldier/Roman carry 0 for both in the
bundle and stay unaffected; Ape/Cheetah/Cavalry/Rat/Ninja carry the extracted
non-zero weights. Tests: `casualties_lower_the_morale_target`,
`fear_lowers_the_morale_target`, `cohort_casualties_move_morale`,
`an_ungrouped_unit_has_no_casualty_penalty`.

## Grenadier death drop (item 5, extracted)
The dropped grenade is a lobbed blast, not a `life`-as-fuse approximation:

- Drop chance `0.25` (`c3e6031:5094`), yaw `rng.next()*TAU`, speed
  `30*rng.range(0.5,1)`, fuse `0.9*rng.range(0.85,1.15)` (`5096-5098`).
- On expiry it blasts `Ee.radius` 50, damage 125, falloff floor 0.2, no source
  unit (`Ee`, `4881-4892`; blast `11137-11139`). It does not direct-hit a body;
  the blast is the only damage (`3708-3727`). Ported as
  `specials_apply::grenadier_death_drop` (fills the projectile's `blast`,
  `bounces = 0`) and `grenade_expire` (called from `combat::projectile_hits`
  when a blast projectile's `life` runs out). `specials` carries
  `GRENADE_BLAST_RADIUS 50`, `GRENADE_BLAST_DAMAGE 125`,
  `GRENADE_MIN_FALLOFF 0.2`, `GRENADE_FUSE 0.9`, `GRENADE_FUSE_JITTER 0.15`,
  `GRENADE_DROP_CHANCE 0.25`.

Tests: `grenadier_drop_uses_the_extracted_fuse_and_blast`,
`a_grenade_blasts_on_expiry_not_before`.
