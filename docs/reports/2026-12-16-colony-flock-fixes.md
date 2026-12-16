# 2026-12-16 — the four unrecorded colony/flock mismatches fixed

Work on the four mismatches the read-only audit of PARITY rows 11-21 found
(`docs/reports/2026-12-16-colony-flock-audit.md`). Every change drives a
production path; no GUI launch, no commit, no push. One early attempt to read
bundle lines used a blocked `sed -n` loop; the guard refused it, nothing was
changed, and line ranges were read with the `read` tool afterwards.

## Fail-on-old evidence

The new tests were written first and run against the old code. `cargo test --lib`
ended `FAILED. 1433 passed; 8 failed; 17 ignored` (`/tmp/bd-colony-flock-failonold.log`):

- `alignment_subtracts_the_post_separation_goal`: baseline `-3.000`, expected `9.565`.
- `flock_feels_a_different_unit_type_for_separation`: Soldier steered `Vec2 { x: 0.0, y: 0.0 }` with an Ape 5 px away.
- `separation_reach_is_personal_space_times_both_radii`: neighbour at 30 px pushed with `Vec2 { x: -7.999999, y: 0.0 }`.
- `an_airborne_alligator_takes_full_blast_damage_over_water`: lost `25`, expected `50`.
- `a_water_armour_body_up_a_tree_takes_full_blast_damage`: lost `25`, expected `50`.
- `alarm_pour_keeps_going_past_the_forage_live_cap`: live count `15`, expected `16`.
- `alarm_pour_stops_when_the_reserve_is_spent`: live count `15`, expected `16`.
- `an_ant_hit_near_the_hill_records_its_foe_and_arms_the_alarm`: foe `None`, expected `Some(2)`.

## 1. Flock steering (row 11)

`src/sim/flock.rs` now follows `c3:16713-16945`:

- Separation reach is `personalSpace * (ownRadius + neighbourRadius)`
  (`:16863-16865`): Soldier 21.58 px, not 38 px. The grid query uses the
  widest brush radius plus the bundle's `r.k = 44` (`:16767`, module 380's `k`
  at `:10870-10873`), so same-cohort neighbours inside 44 px still feed
  alignment and cohesion before the reach test, as at `:16836-16842` before
  `:16863`.
- The type/cohort gate now applies to alignment and cohesion only. Separation
  still feels a different type (`c3:16800` is inside the alignment branch, not
  a neighbour skip) and a different cohort, subject to the shared filters.
- Alignment subtracts the post-separation accumulator: `:16931` runs before
  `:16939`. The entry-goal baseline was up to 17.1 px/s off for a Soldier.
- `idleSpread²` divides both Idle terms (`:16935`, `:16938`, `:16940`). All six
  bundle declarations were transcribed into `assets/data/unit-stats.json` and
  `src/sim/flock_def.rs`: Dragon 2.5 (`:1481`), Rat 1.8 (`:13873`), Ape 2
  (`:17280`), Giant 2.5 (`:21393`), Boar 2.2 (`:22508`), Cheetah 2 (`:23156`).
- The old `flock_ignores_a_different_unit_type` test was rewritten as
  `flock_feels_a_different_unit_type_for_separation`; it no longer pins the
  wrong behaviour. Added tests cover another cohort, the 30 px reach, the
  post-separation baseline and the Idle divisor. All seven flock tests pass.

Deferred filters, named in `src/sim/flock.rs` rather than invented:

- Different-faction underfoot with a radius ratio over `T = 6`
  (`c3:16843-16847`): no `underfoot` flag on this port's definitions.
- Low-lying against ordinary bodies, except props (`c3:16849-16854`): no
  `lowLying` flag; a prop is already excluded from separation by its own kind.
- Colony-owned neighbours inside a hill or indoors (`c3:16855-16862`): the
  same-colony and AntHill half is implemented; the `nt(mt,u,i)` indoors test
  has no state in this port.

## 2. Water armour (row 13)

`damage::wet` moved to `src/sim/damage_wet.rs` and now follows `wetAt`
(`c3:12250-12256`): `z > 0` and `climb != 0` read dry, aquatic bodies read
`World::depth_under`, everyone else `World::depth_at`, and the level must reach
`WET_DEPTH = 0.05`. No depth math is duplicated. The existing
`water_armour_softens_damage_only_where_declared` fixture now shelves its water
terrain into the field first; its assertion is unchanged. `fire::kindle` reads
the same predicate and its wet-body fixture got the same attributed setup.

Blast results: grounded Alligator at depth 1 loses `125 * 0.4 * 0.5 = 25`;
airborne and climbing bodies at the same spot lose the full `125 * 0.4 = 50`.
Both are pinned through `explosion::explode`.

## 3. Alarm pour (row 20)

The `LIVE_CAP 15` break was removed from the alarm arm only
(`src/sim/colony_pour.rs:60-83`). The cap stays in forage (`:21-44`) and corpse
(`:93-130`) pours, where the bundle has it (`c3:4665`, `:4670`). With 20 in
reserve and 15 live, one tick past `next_pour` now raises the live count to 16
and spends one reserve ant; the pour stops when the reserve is gone.

## 4. Ant damage foe record (row 21)

`damage::apply_cause` already stamps the attacker on the ant's `last_attacker`.
`colony::tick` now consumes that stamp once, the way the hill consumes its own
(`hill.rs:98-105`), and calls `colony_defend::on_ant_damaged`. That hook follows
`m527:356-371`: a known attacker, a live colony with a hill (the port's
counterpart of `Settled`, `c3:22029`, `:4504`), and either distance from the ant
to the colony centre below `M + L = 170` or an ant already defending. It arms
`alarm_until = time + 5` and records `foe`/`foe_gen`; `retreat_on_damage` still
runs in the damage applier. A hit beyond the ring does not arm the colony.
Tests pin both sides.

## Re-recorded pins (all attributed, none relaxed)

| Pin | File | Before | After | Attributed change |
|---|---|---|---|---|
| Determinism digest | `src/sim/determinism_tests.rs` | `0xcb92_9a78_ed93_6d82` | `0xdc3a_382c_f068_ee97` | 2026-12-16 colony/flock/wetAt/alarm-foe fix |
| Alarm cadence assertion | `src/sim/battle_tests_alarm.rs` | `5..=13` poured in 1 s | exact `12 * width = 48` | 2026-12-16 alarm-cap fix |
| Wet-kindle fixture | `src/sim/fire_tests.rs` | terrain footprint only | `rebuild_water()` first | 2026-12-16 `wetAt` fix |
| Risen-beasts keep-body proof | `src/demo_tests.rs`, `src/visuals/tests/risen_eyes.rs` | raised Rat (brush 9) | raised Boar (brush 8) | 2026-12-16 colony/flock/wetAt/alarm-foe fix |
| Risen-beasts scene doc | `src/demo.rs` | Rat and Boar keep brushes | Boar keeps its brush; Rat survives this round | 2026-12-16 colony/flock/wetAt/alarm-foe fix |

Attribution comments quoted verbatim from the code:

- `Re-recorded 2026-12-16 for the colony/flock/wetAt/alarm-foe fix: separation now reaches personalSpace*(own+neighbour radius) and feels other cohorts, alignment subtracts the post-separation goal, water armour follows wetAt, the alarm pours past LIVE_CAP, and an ant hit near its hill records the foe.`
- `Re-recorded 2026-12-16 for the alarm-cap fix: the old 5..13 range was bounded by LIVE_CAP 15, which the bundle applies only to forage and corpse pours. The alarm arm now spends reserve for the whole window, so one second is 1/ALARM_POUR bursts at the hill's full entrance width. The assertion is exact, not a widened range.`
- `Re-recorded 2026-12-16 for the wetAt fix: kindle now reads the shelved water field's depth, not footprint membership, so the fixture must build that field first. The assertion is unchanged.`
- `Re-recorded 2026-12-16 for the colony/flock/wetAt/alarm-foe fix: this round now ends at 32.55 s with every Rat alive, so there is no Rat corpse to raise. The Boar is still raised with its own brush, which is the keep-its-body proof this test exists for; assertion strength is unchanged.`

E2e round outcomes needed no re-record: the e2e suite passed with its recorded
winners, series and tallies. No robustness seed moved.

## Scene outcomes

`risen-beasts` changed. A probe of the scene at the unchanged 60 s cut printed
`done=true winner=Some(0) time=32.55 alive_rats=8 dead_rats=0 undead=3
undead_rats=0`: the round now ends before any Rat dies, so the old Rat
keep-body assertion could not hold at any cut. Extending the cut to 120 s gave
the same result and was reverted; no scene number was fudged. The Boar is still
raised with its own brush and the Giant still takes the Zombie brush, so the
scene's own keep-body claim survives on those two bodies and its doc was
corrected to say so. `scene_skeleton_boar` and every other capture scene pass.

## PARITY and counts

Rows 11, 13, 20 and 21 in the feature table now carry the audit's numbers and
say what is fixed and verified. Section 3 has no entries for matched rows, so
no bucket line changed. Script check on `PARITY.md`:

```
ROWS 124 {"match":93,"differs":24,"invented":6,"missing":1} BUCKETS {"accepted divergence":14,"accepted by the rule":7,"deliberate addition":4}
```

Unchanged: 124 rows, match 93 / differs 24 / missing 1 / invented 6, buckets
14/7/4 = 25 = differs + missing.

## Gate

`cargo fmt`, `cargo fmt --check`, then one unpiped `scripts/gate.sh` to
`/tmp/bd-colony-flock-fixes-gate.log`:

```
GATE_EXIT=0
test result: ok. 1443 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 82.87s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.92s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
