# 2026-12-16 - PARITY rows 1 through 8: stats, projectiles, density, plague, morale

Brief: `docs/briefs/2026-12-16-core-stats-fixes.md`. Read-only audit:
`docs/reports/2026-12-16-core-stats-audit.md`. Bundle:
`docs/research/assets/c3e6031.pretty.js` (`c3`), `docs/research/assets/module466.txt`
(`m466`). Implemented in the brief's order in the shared checkout; no worktree,
no commit, no push, no GUI launch.

## Summary

All eight rows were re-read against the bundle and all eight now carry audit-confirmed
text. Rows 2, 3, 4, 6 and 7 held real behaviour mismatches: two null speed stats
used as fallbacks, a missing Sniper aim gate, fixed Flame speed/life, a hardcoded
body density, three projectile-path gaps (density, Flame `ct`, Arrow `ft`), a
missing plague carrier rate, an ungated morale drain, a missing cough infection
burst, and seven units with no breakable morale block. Rows 1, 5 and 8 were
citation-only fixes. Every change has a production test asserting the bundle
number, and every pin whose outcome moved was re-recorded with a dated
attribution comment. No assertion was relaxed.

## 1. Row 2 - the two speed stats (`assets/data/unit-stats.json`)

- Cheetah `maxSpeed`: `null` (fell back to 120 in `motion.rs:64` and
  `step_move.rs:375-380`) became `380`, the bundle's `x = 380` at `c3:23108` and
  `:23129`. `motion_for(index_of("Cheetah")).max_speed` is now 380.0; the Cheetah
  no longer runs slower than the Rat.
- Slime `runSpeed`: `null` (fell back to 100) became `193.75`, the bundle's
  `62 / 0.32` at `c3:18698-18699`, `:18718`.
  `UNIT_DEFS[index_of("Slime")].run_speed` is now `Some(193.75)`.
- Fail-on-old: `motion_tests.rs::the_cheetah_uses_its_extracted_max_speed` and
  `the_slime_uses_its_extracted_run_speed` assert 380.0 and 193.75 directly.
- The stale `c3:1470-15934` citation is replaced with the 22 def-line list from
  the audit.

## 2. Row 3 - projectile block (`unit-stats.json`, `projectile_def.rs`, `attack_fire.rs`, `attack_fire_flame.rs`)

- Sniper: `aimTolerance: 0.08` (`c3:20455`) added. `ProjectileDef::aim_tolerance()`
  no longer returns infinity, so the gate at `attack_fire.rs:51` holds a shot
  until the body points within 0.08 rad.
- Flame: `speed` 255 became 300 and `flameLife: 0.5`, `aimTolerance: 0.3` were
  added. The production fire path now rolls, in the bundle's order
  (`c3:4849`, `:4850`, `:4859`): angle `aim + 0.22*rng.tri()` (no morale or
  movement spread scale), speed `300*rng.range(0.85,1.1)` and life
  `0.5*rng.range(0.85,1.1)`. Damage stays the fixed 2 of `:4860` and consumes no
  jitter roll. A produced shot's speed lies in 255..330 and its life in
  0.425..0.55, with independent draws (old: fixed 255 and `1.3*80/255 = 0.408`).
- `hat_chance` stays an inert extracted key: the bundle reads it at `c3:11162`,
  but no Sfx or sim path here consumes it. `smokeTrail` (`c3:11467`) has no
  draw counterpart. Both are recorded in `projectile_def.rs` and PARITY row 3.
- Fail-on-old: `attack_fire_flame_tests.rs::the_block_carries_the_bundle_roll_bases`
  and `flame_speed_and_life_roll_independently_per_shot`, plus
  `attack_fire_tests.rs::a_sniper_outside_its_aim_tolerance_holds_fire`.

## 3. Row 4 - hit resolution (`projectile_step.rs`, `projectile_hit.rs`, `projectile_flame.rs`, `projectile_arrow.rs`, `defs_table.rs`)

- Per-unit `density` is now a `UnitDef` field read in the penetration test
  instead of the hardcoded `DEFAULT_DENSITY = 1.0`. A scan of every `density:`
  declaration in the bundle found Giant 5 (`c3:21360`), Dragon 6 (`:1447`),
  Cavalry 2 (`:15615`), Alligator / Ape / Boar 1.5 (`:2108`, `:17249`,
  `:22476`), Cheetah 1.2 (`:23122`), Piranha / Snake 0.6 (`:5192`, `:20785`),
  Rat / Slime 0.3 (`:13837`, `:18711`), Barrel 2 (`:18109`), Frog 0.3
  (`:19587`), Tree / hill / wall 99 (`:23497`, `:15051`, `module527.txt:418`).
  Alligator 1.5 was not in the brief's list and is included. Shields still add
  the same 2 (`:6360`). A pen-1 Soldier round is now consumed by a Giant.
- Flame shots route to `ct` (`c3:3565-3661`): velocity damps by
  `max(0, 1 - 2.5*dt)`, only bodies whose def declares `flammability > 0` are
  considered, reach grows with age (`j = 1 - life/maxLife`, `radius + j + 5`,
  `:3612`, `:3642`), the body is kindled, an already-alight body is pushed with
  `0.35*damage` (`:3648-3655`), and the flame's damage drops to zero after its
  first body (`:3661`, `p.alight = 0` at `:12708`). A smoke-free wall stops it
  (`:3663`).
- Arrow shots route to `ft` (`c3:3822-3915`): they resolve only when life
  expires, finding the body whose distance to the *final point* minus its radius
  is under 5 px (`:3835-3854`), then apply damage, a `45*m` push and `0.1*m`
  stun (`:3895-3896`). A bystander crossed mid-flight is unhurt.
  **Deferred, with lines:** the perch redirect (`:3857-3860`) has no unit
  counterpart because `stance.perch` is a terrain index here; the eye-shot
  blind arm (`:3887-3894`) has no `blind` field, so only the Giant's 0.015
  roll, the +60 damage and the target clear are represented; the stuck-arrow
  decal (`:3911`) and oil ignition (`:3913`) have no state in this port, and the
  flame's cell query padding has no grid counterpart. All are named in PARITY
  row 4 rather than invented as new state.
- Fail-on-old: `projectile_step_tests.rs::a_pen_one_round_is_consumed_by_a_dense_body`,
  `projectile_path_tests.rs::flame_leaves_a_zero_flammability_dragon_untouched`,
  `flame_damps_velocity_and_hits_a_flammable_body`,
  `an_arrow_ignores_a_bystander_and_hits_at_its_endpoint`, and
  `an_arrow_still_flying_resolves_nothing`.
- The penetration fixture was retuned to Soldier bodies with a 50 px first step
  (dated comment, same arithmetic assertions) because a Giant now stops a
  pen-3 round.

## 4. Row 6 - plague (`plague.rs`, `plague_cough.rs`)

- Carrier spread is a real `S = 0.15` rate (`c3:12457`), used by the `spread_rate`
  helper on every tick of a declared carrier instead of 0.125 (the pre-onset
  `k*A`). `carrier_spread_rate()` exposes it for the gate test.
- Morale drain now runs only when the victim's own morale block sets
  `can_break` (`c3:12508-12509`). A STEADY Dragon keeps its morale.
- The cough now calls `I(t, i, 16, 0.25)` (`c3:12520`): the existing `spread`
  helper takes a radius argument, so a neighbour inside 16 px can catch it.
  The cough's own gate stays a cosmetic hash roll so it cannot perturb the
  battle RNG; the burst's per-neighbour rolls use the battle stream in the
  bundle's `I()` order.
- Fail-on-old: `plague_fix_tests.rs::declared_carriers_use_the_extracted_zero_point_fifteen_rate`,
  `morale_drain_is_gated_by_the_victims_own_can_break`,
  `a_cough_infects_a_neighbour_inside_sixteen_px`, and
  `the_cough_burst_uses_the_bundle_radius_and_chance`.

## 5. Row 7 - morale blocks (`morale_table.rs`, `morale_table_nonbreak.rs`, `morale.rs`)

- Flamethrower, Grenadier, Sniper, Archer, Mage and Necromancer now share the
  Soldier block (`m466:68-84`; `c3:4799`, `:4930`, `:20501`, `:22295`,
  `:19174`, `:18349`): breakAt 0.22, rallyAt 0.55, minFleeTime 2.5,
  deathFear 1, panicFear 0.5. They could never rout before.
- The Giant spreads that block with baseline 1, oddsWeight 0.1, hitShock 0 and
  breakAt 0.08 (`c3:21396-21402`), and `holdsNerve` (`c3:23349-23352`) now
  gates `breaks`. The bundle's `state != Flee` term stays the Flee branch in
  `state.rs`, which keeps a fleeing unit in Flee until it rallies.
- Boar, Alligator, Snake and Ant carry their non-breaking blocks
  (`c3:22512-22527`, `:2142-2157`, `:20820-20835`, `:14751`) so the morale
  display and the Ant's death-fear splat match, even though none can break.
- Row 9's accepted 0.3 fear-amplitude scale is cross-referenced rather than
  copied: `morale_table` imports `fear::SCALE`, and a production test pins that
  single constant.
- Fail-on-old: `morale_table_tests.rs::backline_units_share_the_soldier_block`,
  `the_giant_breaks_earlier_but_holds_its_nerve`,
  `non_breaking_tables_carry_their_display_and_fear_values`, and
  `row_nine_fear_scale_is_the_only_amplitude_divergence`.

## 6. Rows 1, 5 and 8 - citation-only

Row 1's `c3:10500-10754` became the palette build at `c3:9726-9789` plus the
two prop classifications (`:18105`, `:23493`). Row 5 gained the Roman
declaration at `:5525-5530`. Row 8's `step.rs:69` (a Giant wind-up comment)
became `step.rs:102`, `world.rs:76-82,133-157` and `battle.rs:187-188`.

## 7. Fail-on-old demonstration

The production values were reverted in place while every new test was left
untouched, the library suite was run, and the exact source was restored with
`git apply -R` from `/tmp/bd-fail-old.patch` (317 lines). Old values: Cheetah
120, Slime 100, Sniper no aim tolerance, Flame 255/no life base, density always
1, Flame and Arrow dispatched through the generic sweep, SOLDIER aliased to
STEADY, Giant breakAt 0.22 with no holdsNerve, carrier rate 0.125, morale drain
ungated, cough radius 3. Failing tests against that source:

```
test result: FAILED. 1453 passed; 26 failed; 17 ignored; 0 measured; 0 filtered out; finished in 102.86s

sim::attack::projectile_tests::each_brush_fires_its_own_json_speed
sim::attack_fire::tests::a_sniper_outside_its_aim_tolerance_holds_fire
sim::attack_fire_flame_tests::flame_speed_and_life_roll_independently_per_shot
sim::attack_fire_flame_tests::the_block_carries_the_bundle_roll_bases
sim::battle::tests::morale_tests::a_fleeing_unit_rallies_back_to_idle_after_min_flee_time
sim::battle::tests::morale_tests::a_unit_below_half_hp_keeps_fighting_until_its_nerve_breaks
sim::battle::tests::morale_tests::morale_falls_when_the_odds_are_bad
sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform
sim::fear::tests::a_cluster_of_deaths_moves_morale_but_does_not_rout
sim::fear::tests::a_death_raises_fear_which_bites_morale_with_casualties
sim::fear::tests::a_single_nearby_death_does_not_break_a_steady_unit
sim::morale::tests::morale_decays_toward_target_and_stays_in_range
sim::morale::tests::soldier_breaks_at_the_extracted_threshold
sim::morale::tests::soldier_holds_until_min_flee_time_has_passed
sim::morale_table_tests::backline_units_share_the_soldier_block
sim::morale_table_tests::row_nine_fear_scale_is_the_only_amplitude_divergence
sim::morale_table_tests::the_giant_breaks_earlier_but_holds_its_nerve
sim::motion::tests::the_cheetah_uses_its_extracted_max_speed
sim::motion::tests::the_slime_uses_its_extracted_run_speed
sim::plague_fix_tests::declared_carriers_use_the_extracted_zero_point_fifteen_rate
sim::plague_fix_tests::morale_drain_is_gated_by_the_victims_own_can_break
sim::plague_fix_tests::the_cough_burst_uses_the_bundle_radius_and_chance
sim::projectile_path_tests::a_flame_stops_at_a_wall
sim::projectile_path_tests::an_arrow_ignores_a_bystander_and_hits_at_its_endpoint
sim::projectile_path_tests::flame_damps_velocity_and_hits_a_flammable_body
sim::projectile_path_tests::flame_leaves_a_zero_flammability_dragon_untouched
```

Three items needed a narrower second revert because the first window did not
cover them (non-breaking blocks were new code, the cough neighbour sat inside
both radii even at 3 px, and pen 1 was already consumed by the `>` comparison).
With `morale_table_nonbreak::for_unit` returning `None`, the cough radius at 3
and density at 1, three filtered runs each failed one test:

```
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s   (non_breaking_tables_carry_their_display_and_fear_values)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s   (a_cough_infects_a_neighbour_inside_sixteen_px)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s   (a_pen_three_round_is_consumed_by_a_dense_body)
```

Every temporary edit was then restored. No assertion was weakened to make any
test pass after restoration.

## 8. Re-recorded pins and scene outcomes

- **Determinism digest** (`sim/determinism_tests.rs`): `0xae8d83c3d656e4e8`
  became `0x9938c54156392850`, with the attribution comment naming the
  2026-12-16 stats/projectile/density/plague/morale fix. Same drawing, seed
  `0x5eed` and 1200 ticks; 40 units; `done=false`, winner `None`.
- **E2E journey** (`dev/e2e_tests.rs`): the team round inherited the
  Flamethrower brush from the earlier normal-round step. With that brush now
  breakable, two Flamethrower squads both routed and the round stalled at
  `17 v 17` after five simulated minutes. The fixture re-recorded the team
  drawing with Soldiers (`text(&mut rt, "1")` before `draw_two_squads`) so the
  result-screen path is still exercised; the 5-minute bound and the result
  assertion are unchanged. The stall is reported, not fudged.
- **Audio bed fixtures** (`audio/tests/bed.rs`): the Flamethrower now shares
  the breakable Soldier block, so against the fixture's lone Giant it fled
  after 41 ticks and the bed never started reliably. The fixture holds its
  morale at 1.0 per tick with a dated comment; the held-bed, retrigger, death
  and pose-release assertions are unchanged.
- **Necromancer fixtures** (`necromancer_raise_fixture_tests.rs`): the
  Necromancer now shares the breakable Soldier block and the raise shock also
  lands on the caster (`necromancer_raise.rs:161-172`), so raising two or three
  bodies dropped it below breakAt 0.22 and it abandoned its work. The new
  fixture holds the caster's nerve per tick; the exact raise counts (3, 4, 4
  and 1, 2) are unchanged. Caster-shock scope is a separate finding for that
  file's owner and was not edited here.
- **Arrow sound fixture** (`audio/tests/emit_ranged.rs`): the shared shot
  helper's arrow case now expires on the tick and ends at the rat's x, because
  an arrow no longer resolves on the segment it crosses. The voice and gain
  assertions are unchanged.
- **Penetration fixture** (`projectile_step_tests.rs`): Soldier bodies and a
  50 px first step keep the arithmetic test about penetration after density
  stopped being 1 everywhere.
- No scene image is claimed to have been re-verified: there was no GUI launch
  or capture in this wave.

## 9. PARITY and scripted counts

Rows 1-8 in the feature-parity table now carry the audit-confirmed behaviour
and `match`, with the corrected bundle sources and the deferred arms named in
row 4. The counts and bucket tables are unchanged because all eight rows were
already `match`. A temp script over the two table sections printed:

```
rows=124 match=93 differs=24 missing=1 invented=6
bucket rows=25 {"accepted divergence":13,"accepted divergence: feature-complete: both pose channels reach `SnapMotion` and the club's rest-to-overhead and smash arcs are drawn, including the bare wooden club; the shader's smear and finger creases stay absent, which is the remaining difference":1,"accepted by the rule":6,"accepted by the rule: feature-complete and now measured: the audit's 16.1 px tail, 13.1 px head and 9.0 px jaw corner are closed to 0.21 px, 0.01 px and an exact `(0.9,0.1)` corner at 19 px radius (1x), and the mouth is a see-through even-odd cut instead of an opaque fill. Remaining deltas are the shorter baked snout outside the cut, the triangle in place of the shader's rough-triangle SDF and the absent fire glow":1,"deliberate addition":4}
```

Normalised: 124 rows, 93 match / 24 differs / 1 missing / 6 invented; of the
25 differs-or-missing rows, 14 accepted divergence / 7 accepted by the rule /
4 deliberate additions. Two bucket labels carry a `feature-complete` suffix,
so the raw script prints them as separate keys.

## 10. Line caps

No edited file newly crossed the 200-line cap. The three files that grew past
it were split by responsibility: `morale_table_nonbreak.rs` (non-breaking
blocks), `projectile_owner.rs` (identity and owner credit) and
`attack_fire_geometry.rs` (muzzle and angle helpers); the two re-recorded
necromancer fixtures moved to `necromancer_raise_fixture_tests.rs`.
`morale_table.rs` 228 -> 164, `projectile_step.rs` 212 -> 184,
`attack_fire.rs` 201 -> 169, `necromancer_tests.rs` 204 -> 145. Nothing was
trimmed of comments or tests to fit.

Follow-up on the same work: `projectile_step_tests.rs` reached 221 lines at the
fixed state (190 at HEAD), so its penetration, density, plasma and grenade
expiry fixtures moved intact into `projectile_penetration_tests.rs`, registered
from `projectile_step.rs` beside the wall-test module. The shared `shot`
helper is `pub(super)` so both modules use the same literal; every original
test and assertion is unchanged and the 2026-12-16 density attribution travels
with it. One additional test pins `DEFAULT_DENSITY 1` and `SHIELD_DENSITY 2`.
Line counts after `cargo fmt`: `projectile_step_tests.rs` 75 lines,
`projectile_penetration_tests.rs` 167 lines. The gate below was re-run after
this split.

## 11. Gate

`cargo fmt` then one unpiped `scripts/gate.sh` run into
`/tmp/bd-core-stats-fixes-gate.log`.

```
GATE_EXIT=0
test result: ok. 1480 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 98.19s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 36.57s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

No commit, no push, no GUI launch, no worktree.

## House-rule note

Two search commands used a wrong flag early (`rg -rn`, which replaces rather
than numbers lines, and `fd -type f`, which rejects the flag); both were
re-run correctly with `rg -n` and `fd -t f`. A `sed -n` attempt was refused by
the shell guard and replaced with `read`. No file was changed by any of them.
