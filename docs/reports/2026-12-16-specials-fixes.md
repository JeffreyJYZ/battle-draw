# 2026-12-16 - rows 58 through 63 specials fixes

Implementation of `docs/briefs/2026-12-16-specials-fixes.md`, read against
`docs/reports/2026-12-16-specials-watch-audit.md` and the bundle
`docs/research/assets/c3e6031.pretty.js` (`c3`). No commits, no pushes, no GUI launch.

## What changed, before and after

### Row 58 - Grenadier death-drop

| Arm | Before | After | Bundle |
|---|---|---|---|
| Death gate | 25% roll only | `ammo > 0 && stance.attack <= 0.5` before the roll | `c3:5094` |
| Damage | fixed 125 | `125 + 12*rng.signed()` | `c3:5107` |
| Dodge warning | none | `warn_dodge` at the predicted landing point for reactors with `reactTime < fuse`, plus the post-brain movement override | `c3:5118-5124`, `:11206-11227`, consumer `:3958-3965`, `:6185` |
| Infected death | `continue` skipped `onDeath` | raise runs, then the corpse still reaches the drop | `c3:6622-6624` before `:6639` |
| Blast toss | every close victim knocked back | `falloff*shield >= 0.35` tosses with tossUp 480 / tossSpeed 190, else knockback | `c3:11147-11159`, `Ee` `:4881-4892` |
| Hat | no fields, no roll | `hat_chance` 0.6 declared in `Blast`, deliberately unread | `c3:11160-11163` |

`warn_dodge` writes `dodge_x`, `dodge_y`, `dodge_delay = reactTime` and
`dodge_time = fuse - reactTime + 0.25` on every live non-prop body inside
`radius + own radius + 6` (`c3:11209`). The consumer in `step_move::move_by_state`
waits out the delay while the brain still runs, then overrides the state goal with
the recorded direction at `step_speed` for the remaining window. This is bounded:
it needs four `Unit` fields, which are initialized in both constructors, and no
state this sim lacks. The apex `5` (`c3:5115`) has no projectile field here and is
not claimed.

**Deferred arm (row stays `differs`).** The bundle knocks a hat off with chance
0.6 on a toss or a corpse hit (`c3:11160-11163`). This port has no hat state on a
unit (the renderer's headgear is derived from the brush; see
`src/battle/effects/headgear.rs`), so `Blast::hat_chance` is carried as a
descriptor only. Row 58 moves to `differs`, bucket *accepted divergence*.

### Row 59 - Zombie bite

- `attack.rs:47-67` captures the `damage::apply` shield multiplier and folds in
  the target's water armour, passing `0.8 * c` to `infect`; before, the return was
  discarded and the roll was flat `0.8` (`c3:15318-15320`). The water factor is
  computed at the call site so the blast, trample and dragon paths that also read
  `apply`'s return keep their existing semantics.
- `defs.rs` adds `infectable` with a `true` JSON default; `defs_table.rs` sets it
  false for Dragon (`c3:1468`), Piranha (`:5212`), Snake (`:20805`), Necromancer
  (`:18345`), Zombie (`:15247`) and AntHill (`:15056`), and explicitly for the
  appended SoldierAnt and hill. The risen case (`c3:5153`) is carried by
  `Unit::undead || Unit::skeleton` (`c3:11044`).
- `infect` refuses a skeleton attacker (`c3:11047`) and increments
  `stats.infections` once on success (`c3:11055`). The `infectType` gate
  (`c3:11045`, `:11052`) is still row 22's accepted divergence: one Zombie def
  and two faction teams cannot express per-kind risen types.

### Row 60 - Slime split

- Trigger: `!alive`, `hp <= 0`, `sub_state >= 3`, `time < wander` and
  `undead || skeleton` skip (`c3:18984-18987`); the old `hp/max_hp >= 0.5` gate is
  gone. `battle.rs` calls the hook only on a fresh `hit_at` this tick, which is
  where the bundle's `onDamaged` fires.
- `wander = time + 0.25`, `slime.next_hop = time + 0.25 + 0.2*rng`, `flash = 1`
  on both bodies (`c3:19014,19019,19020`), with `hop_start = -1` and
  `leaping = false` (`:19017-19018`). The second immediate call no longer splits.
- Max HP comes from the definition's base as `base * 0.5^h` (`c3:19012`); the old
  compounding of the current `max_hp` gave 1/64 at generation 3. Generation 3 is
  now 1/8 of base.
- Child at `pos + (-sin(facing), cos(facing)) * radius*sqrt(1/2)` (`c3:18990-18996`),
  parent and child take opposite impulses `±130` along that perpendicular (the
  module constant `T`, `c3:18701`, applied `:19015-19016`). Target and target
  generation are copied (`:19021-19022`), and the child joins the parent's cohort
  as the bundle's `spawnUnit` does (`:18993-19000`).

### Row 63 - outcome bands

`Battle::survivor_ratio` divides by `World::fielded_of(side)`, which counts every
unit of the side still stored in `units`. Dead bodies are never removed, so split
children, raised corpses and colony births are included (`c3:9888-9909`, used at
`:9942`). The old denominator was the setup snapshot `start_counts`, so a side
with a mid-round birth could read a ratio above 1 and be banded Decisive.
`band()` is the only sim consumer of the ratio and now reads the corrected value.
The report screen's per-brush `fielded` tally still uses `start_counts`
(`src/ui/result_reconcile.rs`), which is outside this lane's files; no assertion
about that screen was relaxed.

### Rows 61 and 62

Text and citations only. Row 61 now cites the profile and heal constants, the
full trample function, the heal gates and the two depth fields; its "full radial
sweep" wording became "front-half-plane radial sweep" as the audit found. Row 62
now names the load-bearing `Mode::Team && started` gate and cites its call site,
so it reads consistently with row 30's live mode gate. Neither row's behaviour
changed.

## Fail-on-old proofs

Each production test was run against a temporary revert of the one fix it pins,
then the fix was restored and green. Commands are `cargo test --lib <filter>`
(unpiped through `rg` only for display).

| Test | Reverted arm | Old behaviour result |
|---|---|---|
| `the_grenade_death_gate_needs_ammo_and_a_resting_attack_pose` | removed ammo/attack gate | `FAILED` at `specials_fixes_tests.rs:31` - empty magazine dropped |
| `a_dropped_grenade_damage_is_125_plus_12_signed` | fixed damage 125 | `FAILED` at `:90` - no jitter |
| `a_grenade_warns_bodies_that_react_before_it_lands` | removed `warn_dodge` call | `FAILED` at `:120` - no dodge time |
| `an_infected_grenadier_still_runs_on_death_before_the_raise` | restored `continue` | `FAILED` at `:73` - no grenade |
| `the_dodge_warning_overrides_steering_after_the_delay` | disabled the `step_move` override | `FAILED` at `specials_blast_fix_tests.rs:35` - warned body did not move |
| `a_close_blast_tosses_instead_of_shoving_above_the_threshold` | disabled the toss branch | `FAILED` at `:73` - victim was not tossed |
| `the_bite_refuses_non_infectable_and_risen_targets_and_skeleton_attackers` | removed the three gates | `FAILED` at `specials_infect_fix_tests.rs:33` |
| `a_successful_bite_counts_one_infection` | removed the counter increment | `FAILED` at `:71` |
| `a_wet_alligator_is_harder_for_a_zombie_to_infect` | ignored the passed chance | `FAILED` at `:115` - wet and dry equal |
| `a_light_hit_splits_after_wander_without_a_half_hp_gate` | restored the half-HP gate | `FAILED` at `specials_split_fix_tests.rs:24` |
| `a_split_slime_waits_a_quarter_second_before_splitting_again` | removed both `set_split_state` calls | `FAILED` at `:35` |
| `third_generation_max_hp_is_one_eighth_of_base_not_one_sixty_fourth` | multiplied current `max_hp` | `FAILED` at `:70` |
| `the_child_spawns_on_the_perpendicular_and_the_pair_splits_apart` | child at parent position | `FAILED` at `:86` |
| `survivor_ratio_counts_late_births_in_the_denominator` | restored `start_counts` denominator | `FAILED` at `battle_tests_bands_ratio.rs:120` |

All fourteen pass after restore; no assertion was weakened to make them pass.

## Re-recorded pins

- `src/sim/behaviour_ice_tests.rs::a_blast_breaks_the_sheet_and_the_grip_and_wading_follow`:
  re-recorded **2026-12-16 Grenadier/Zombie/Slime/band fix**. Its synthetic
  non-plasma blast with radius 50 now tosses the body off the ice, so the wading
  read it pins no longer runs. The projectile in that fixture is marked `plasma =
  true` (no toss fields in the bundle) so the ice-harm and grip assertion is kept
  unchanged; the comment in the test carries the attribution.
- `src/sim/battle_tests_bands_ratio.rs::the_survivor_ratio_drives_the_band`:
  re-recorded **2026-12-16 Grenadier/Zombie/Slime/band fix**. The "bigger army"
  half used to set `start_counts[0] = 40`; it now appends 39 dead team-0 bodies
  so the denominator is the fielded set. Same thresholds, no relaxation.
- Golden determinism digest: re-run with `cargo test --lib golden_trajectory --
  --nocapture`, printed `9938c54156392850 · 40 units · 1200 ticks · done=false ·
  winner=None · macos aarch64`. Unchanged, so **no re-record** and no attribution
  note was added to `determinism_tests.rs`.
- e2e (`dev::e2e_tests`, `dev::e2e_hover_tests`, `dev::play_tests`) and all
  `--snap-state` fixtures exercised by the suite pass with their existing
  outcomes. No e2e, scene, fixture or seed was re-recorded; no scene outcome
  changed.

Mechanical compile/ownership notes: four `Unit` fields required initialization in
`unit_mk.rs` and `spawn_unit.rs`; the new `Blast` fields required zero-toss values
in two existing test literals (`projectile_penetration_tests.rs`,
`battle_tests_damage.rs`); four new test modules were registered in `sim/mod.rs` (Grenadier drop, blast/toss, Zombie bite, Slime split), each kept under the 200-line cap.
None of these files is in the forbidden set (`src/ui`, `src/audio`,
`src/battle/terrain*`, `src/visuals`, `tools/geom`, `src/editor`).

## PARITY edits and scripted counts

Rows 58-63 in section 2 and the new row 58 entry in section 3 were rewritten.
Row 58 `match -> differs` (accepted divergence, hat arm deferred); rows 59, 60,
61, 62, 63 stay `match` with corrected text and citations. Section 1 and section
9 counts were updated:

```
section 2 statuses (awk over the table rows):
  invented 6
  match 87
  differs 30
  missing 1
  total 124

section 3 bucket labels (awk over the bucket rows):
  accepteddivergence 18
  deliberateaddition 4
  acceptedbytherule 9
  total 31
```

31 differs-or-missing rows = 30 differs + 1 missing; 18 + 4 + 9 = 31.

## Follow-up: the defs table line cap

`src/sim/defs_table.rs` had grown from 191 to 206 lines and crossed the repo's
200-line cap. The six cohesive per-brush lookup helpers (`spacing_for`,
`swims_for`, `hopper_for`, `infectable_for`, `melee_reach_extra_for`,
`eye_shot_for`) were moved verbatim, comments and bundle citations included,
into a new adjacent private module `src/sim/defs_flags.rs`, registered in
`sim/mod.rs` and re-exported from `defs_table.rs`. The `infectable_for` helper
now names the hill through `super::defs_table::HILL`, so the value has one home.
No value, behaviour, test or attribution was trimmed; every `defs_table::*`
caller path is unchanged.

Line counts after the move: `src/sim/defs_table.rs` 130, `src/sim/defs_flags.rs`
86.

## Verification

`cargo fmt`, `cargo fmt --check`, then one unpiped
`scripts/gate.sh > /tmp/bd-specials-fixes-gate.log 2>&1` re-run after the module
move.

```
GATE_EXIT=0
test result: ok. 1503 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 83.90s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

No `test result: FAILED` line in the gate log. Clippy's warnings are pre-existing
(`src/main.rs:80` doc continuation, the unused imports in unrelated test files);
none was introduced by this change.
