# 2026-12-16 — PARITY rows 23-30: motion, modes, split, held clamp, toss, clock, mine, evade

Brief: `docs/briefs/2026-12-16-motion-mode-fixes.md`. Audit:
`docs/reports/2026-12-16-movement-clock-audit.md`. Bundle:
`docs/research/assets/c3e6031.pretty.js` (`c3`). Implemented in the priority
order of the brief, in the shared checkout, no worktree, no commit, no push.

## Summary

All eight rows were changed to the bundle's rule. The largest is row 28: the
port divided every holonomic acceleration by `sqrt(mass)`, a term that exists
in neither `tt` (`c3:17097-17141`) nor `et` (`:17142-17173`). Row 30 is next:
`watchRound` resolves a winner only with `teams && !holding` (`:10446`), so a
normal round now never ends. Rows 24/26/27/29 and the two minor findings in
23/25 are also implemented. Each item has a production test whose assertion is
the bundle number rather than the old port number.

## 1. Row 28 — motion (`src/sim/motion.rs`, `defs.rs`, `unit-stats.json`)

- Mass divisor removed. A Giant at rest toward a 200 px/s goal now moves
  `220/60 = 3.667` px/s on the first tick; before it moved
  `220/sqrt(12)/60 = 1.06` px/s. Time to 90 px/s is 0.41 s, not 1.42 s.
  `motion_for` still carries `mass` for toss and hurled impact
  (`toss.rs:56`, `:110`).
- `tt`'s full dv clamp is transcribed: goal capped at `maxSpeed`,
  `v = (stun > 0 ? min(accel, K) : accel)*dt` with bundle `K = 300`
  (`c3:16709`), and with `decelGrip < accelGrip && |vel| > 1` the along-velocity
  dv is limited to `[-v*decelGrip, v*accelGrip]` and the across component to
  `v*decelGrip`; otherwise the whole dv is limited to `v*accelGrip`. The old
  single uniform budget is gone. Test: at 100 px/s with accel 600, decel grip
  0.5 and a 90-degree goal, one tick gives `(95, 5)`, not `(92.93, 7.07)`.
- `et` vehicle steer now turns by `turnRate/(1 + speed/turnSpeedFalloff)`,
  approaches `min(goal,maxSpeed)*cos²(error)`, applies `accel*he` /
  `decel*de` and decays lateral speed by `max(0, 1 - 8*dt*(de/he or 1))`.
  A Boar at 150 px/s turns `6/(1+150/56.25)/60 = 0.02727` rad per tick,
  against 0.1 rad before. `turnSpeedFalloff` is 70 Cavalry, 56.25 Boar and
  110 Cheetah in `unit-stats.json`, read through a new optional `UnitDef`
  field; all other defs leave it `None` and get infinity.
- Grip mapping: `World` has a live ice field (`world.rs:21-25`), so
  `motion::grip_for` (`motion.rs:175`) maps `Q`/`J` from `c3:17005-17017` to
  `he = max(S=0.2, M=0.35) = 0.35` and `de = 0.2` on live, non-prop,
  non-aquatic ice, and 1/1 elsewhere. **Inputs this sim lacks:** there is no
  oil field in `World` (`src/sim/world.rs:21-25, 92`), so `J`'s slick factor
  is always 1; `UnitDef` has no `iceGrip` (`src/sim/defs.rs:28-111`), so the
  bundle's per-def override (`:17009`, `:17092`) is always the 0.2 default.
  The bundle's separate `face`/`heading` pair also has no counterpart: this
  port's brains write the one drawn angle `facing` directly, so the
  `turnRate*dt` heading turn in `tt` is not a second state (`src/sim/unit.rs:22`,
  `necromancer_seek.rs:168-174`). These are recorded in PARITY row 28, not
  invented as new state.

## 2. Row 30 — modes (`app.rs`, `battle_watch.rs`, `battle.rs`)

- `start_battle` sets `kills.enabled = teams` (`app.rs:124`); it was `true`
  unconditionally. `sync_team_mode` (`app.rs:87-103`) now mirrors the rest of
  `setTeams(t)` where state exists: the kill flag follows the mode and a
  switch back into teams re-holds. On the editor screen `battle` is normally
  `None` (`app.rs:173-176`), so the sim-clear step is inert here; that is
  reported rather than faked.
- `check_win` (`battle_watch.rs:32-38`) and the tick's call site
  (`battle.rs:165-169`) both require `Mode::Team`. A normal battle with both
  sides fielded, one side wiped and the grace elapsed now leaves
  `done == false` and `winner == None`; before it set a winner and reached the
  result card.

## 3. Row 29 — split basis (`app_geometry.rs`, `app.rs`)

`split_at_midline` uses the first point's x (`app_geometry.rs:10-24`), the
bundle's `teamAt(startX)` (`c3:9579-9582`, `:6884-6886`). Before it used the
mean x: a stroke from (0, 300) to (1280, 300) went right; now it goes left,
and x = 640 still goes right. The stamp-level rule at spawn (`:6916-6918`,
`:6925-6926`) only assigns a team when none was passed; this port passes the
team explicitly in `battle_setup.rs:26-28`, so it has no further effect here.

## 4. Row 26 — held clamp (`battle.rs`, `battle_watch.rs`)

`Battle::tick` no longer returns before all work while held: it calls
`clamp_held_to_team_half` (`battle_watch.rs:68-90`) and then freezes the rest.
For live team-0 bodies x is capped at `width/2 - radius`; team-1 bodies are
floored at `width/2 + radius`; the clamped velocity component is zeroed, as
in `c3:17044-17049`. A held left unit at x = 700 now clamps to at most
`640 - radius`; before it stayed at 700. Normal mode is untouched.

## 5. Row 24 — landing damping (`toss.rs`)

`LAND_DAMP = 0.35` (`toss.rs:51`) is applied to `vel.x` and `vel.y` when the
z integration lands (`toss.rs:105-107`), matching `bt` at
`c3:11358-11359`. A Soldier tossed with vx = 200 now lands at 70 px/s and
slides about 21 px during its 0.3 s stun; before it kept 200 px/s and slid
about 60 px.

## 6. Row 27 — clock accumulator (`clock.rs`)

`Clock::advance` (`clock.rs:31-45`) clamps the *frame* to 0.25 before adding,
runs at most four fixed ticks, and caps the accumulator *after* the loop
(`c3:8721-8732`). With 0.25 banked and a 1 s frame the bundle runs four ticks
and then caps the 0.4333 remainder back to 0.25; the old pre-loop cap ran
three ticks and banked 0.05. `run.rs:34-37` already clamps the frame delta.

## 7. Row 25 — mine gate (`blasts.rs`)

`apply_mines` now excludes only `z > 0` (`blasts.rs:55-62`), matching
`c3:1679`. A body at `z = 0, vz = 100` on a mine now arms and consumes it;
before `!airborne()` skipped it.

## 8. Row 23 — evade hop extras (`necromancer*.rs`)

`EVADE_QUERY_PAD = 46` (`necromancer_consts.rs:52`) is added to every `D()`
query (`necromancer_seek.rs:21-36`), so the enemy scan reaches 346 px and the
landing clearance 166 px. An enemy 150 px from the only legal landing now
rejects the hop; before the 120 px query missed it. The two `water_fx::blast`
calls copied from the Mage's flee blink are removed (`c3:18611-18630` raises
no blast); six puffs at each end and the `Teleport` voice stay.

## Fail-on-old proofs

Each new test asserts the bundle value and would fail on the pre-fix source:
the old values are quoted above per item (1.06 vs 3.667 px/s, 0.1 vs 0.02727
rad, uniform vs split dv, centroid vs start x, 700 vs clamped x, 200 vs 70
px/s, 3 ticks/0.05 vs 4 ticks/0.25, no mine trigger, no 166 px rejection).
The production assertions live in `motion_tests.rs`, `battle_tests_motion.rs`,
`battle_tests_bands.rs`, `app_tests.rs`, `toss_tests.rs`, `clock.rs`,
`battle_tests_terrain.rs` and `necromancer_pad_tests.rs`.

Runtime revert demonstration. I reversed the production changes in place,
left the new tests untouched, ran the library suite, then restored the exact
source (`git diff | shasum` matched `36eb6f69ac881eb64b5dde9723b9528e86ad59c1`
before and after the round trip). Against the old code:

```
test result: FAILED. 1444 passed; 14 failed; 17 ignored; 0 measured; 0 filtered out; finished in 99.15s
```

Failing new or motion-sensitive tests were:

```
app::tests::a_cross_midline_stroke_goes_to_its_start_side
sim::battle::tests::bands_tests::a_held_team_unit_is_clamped_to_its_team_half
sim::battle::tests::giant_club_tests::a_tree_club_hits_harder_and_reaches_farther
sim::battle::tests::motion_tests::a_giant_runs_to_its_own_max_speed_not_a_mass_scaled_one
sim::battle::tests::motion_tests::heavy_unit_travels_the_same_distance_when_accel_is_equal
sim::battle::tests::terrain_tests::a_body_starting_a_hop_on_a_mine_still_triggers_it
sim::clock::tests::a_long_frame_carries_the_bundle_remainder
sim::motion::tests::a_giant_gets_its_full_accel_on_the_first_tick
sim::motion::tests::a_boar_turns_at_the_falloff_rate
sim::necromancer::pad_tests::an_enemy_near_the_only_landing_rejects_the_evade_hop
sim::necromancer::pad_tests::the_enemy_query_includes_the_bundle_padding
sim::battle::tests::colony_econ_tests::a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share
sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform
sim::toss::tests::landing_damps_horizontal_velocity
```

The first run of the mode gate revealed that
`a_normal_round_never_declares_a_winner` recorded `over_since` on the same
tick it asserted the grace, so it passed even with the old watch, and that
with the fix the watch never arms that clock at all. It now seeds
`over_since` explicitly and advances the clock past the grace before the tick,
so the old ungated watch declares a winner and the new one cannot. A separate
revert of the two mode lines (`check_win`'s gate and `kills.enabled = teams`)
then gave, one test each:

```
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.00s   (a_normal_round_never_declares_a_winner)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.01s   (the_kill_log_follows_the_mode)
```

Both were restored before the final gate. No assertion was weakened to make
these pass.

## Re-recorded pins

- **Determinism digest** (`sim/determinism_tests.rs`): `0xdc3a382cf068ee97`
  became `0xae8d83c3d656e4e8`, with the attribution comment naming the
  2026-12-16 motion / split / mode-gate / toss / clock / mine / evade-pad fix.
  Same drawing, seed `0x5eed` and 1200 ticks; 40 units. The trajectory now
  ends `done=false`, winner `None`, as a normal round must. No assertion was
  relaxed.
- **E2E journey** (`dev/e2e_tests.rs`): the normal round is no longer played
  to a result; it runs five bounded seconds, is checked to stay in `Battle`
  with `done == false` and no `result` element, then Escape returns to the
  editor. The team round later still reaches the result card.
- **Result fixtures**: shared `ui/result_reconcile_tests.rs::app`,
  `app_tests_report.rs::both_sides`, `app_tests_audio.rs::both_sides`,
  `audio/tests/route_battle.rs::demo_state`, `demo_tests.rs` result fixtures
  and `dev/e2e_hover_tests.rs` now select team mode before Start; each carries
  a 2026-12-16 attribution. `app_tests.rs`, `battle_tests_bands.rs`,
  `battle_stall_tests.rs`, `robustness_tests.rs`,
  `result_reconcile_degenerate_tests.rs` and `battle_tests_stomp.rs` were
  retuned to team mode or to a still victim for the same reason. The binary
  input journey's shared `result()` helper and two key-gate fixtures
  (`run_keys_tests.rs`, `run_keys_tests_gate.rs`) now start a team round and
  release its hold before expecting a card. The
  club-reach fixture moved from 55 px to 78 px (measured: bare lands up to
  70 px, club up to 80 px) and the colony end snapshot was re-recorded from
  5/24 to 6/24 soldiers, both with dated attribution and no weakened assertion
  on the gate itself.
- **Scene outcomes**: `demo::scene_result` and `window_state(Result)` now
  build a team battle so the result scene still exists; a normal demo battle
  is reported as staying in the field instead of being called unfinished. No
  GUI launch or capture was taken in this wave, so no still image is claimed
  to have been re-verified. The result scene's rule changed (it is now reached
  through team mode), and that is reported rather than fudged.

## PARITY and counts

Rows 23-30 in the feature-parity table now carry the audit-confirmed behaviour
and `match`; the two stale citation cells (rows 24, 25, 27, 29, 30) are
corrected, and the deferred grip inputs are named in row 28. The counts table
and bucket table were checked with `awk` over the two table sections:
`124` rows, `93 match / 24 differs / 1 missing / 6 invented`, buckets
`14 accepted divergence / 7 accepted by the rule / 4 deliberate additions`
(25 differs-or-missing rows). All eight rows were already `match` in the
previous table, so the counts are unchanged; the buckets table has no row for
any of them. Script output:

```
rows=124 match=93 differs=24 missing=1 invented=6
bucket rows=25 accepted divergence=14 accepted by the rule=7 deliberate addition=4
```

## Line-cap follow-up

`src/run_keys_tests.rs` reached 203 lines. The shared held/result fixtures
(`held_battle`, `result`) moved intact, with the 2026-12-16 attribution and
every assertion unchanged, to a new `src/run_keys_tests_result.rs` registered
from the hub and re-exported to the key-gate suites. Nothing was trimmed to
fit. Counts: hub 203 -> 181 lines, new module 39 lines,
`run_keys_tests_gate.rs` 94 lines. `cargo fmt` and `cargo fmt --check` both
passed. Every other edited file still over 200 lines was already over at HEAD:
`demo.rs` 1243 -> 1258, `demo_tests.rs` 469 -> 474,
`battle_stall_tests.rs` 227 -> 229, `robustness_tests.rs` 202 -> 204. No
edited file newly crossed the cap.

## Gate

`cargo fmt` then one unpiped `scripts/gate.sh` run into
`/tmp/bd-motion-mode-fixes-gate.log`.

```
GATE_EXIT=0
test result: ok. 1458 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 77.97s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.81s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

No commit, no push, no GUI launch, no worktree. The untracked core-stats briefs
and reports belong to another session and were left untouched.
