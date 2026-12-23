# Port the `m` false branch: Idle, reload gates and idle wander helpers

Branch `fix/m-false-branch`, cut from current main content plus Roman-y `ca8feee`.
One tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`.
Every bundle line and each per-brush false branch was read directly; the
existing call-site report `docs/reports/2026-12-23-contact-reaction-wiring.md`
and `src/sim/contact_reaction.rs` were checked against it.

## Bundle evidence and helper formulas

`m` (`module 440`, `:11849-11878`) returns true after writing `Advance` and a
goal at the call's speed; on false every calling brain writes `Idle` (or the
Ant's shared `m || Idle`), then runs its own idle branch. Every brain clears
`goalX/goalY` at the top, so a pure `Idle` body brakes toward zero velocity.

| Brush | Call | False branch | Idle movement / helper |
|---|---|---|---|
| Dragon | `:1781` | `Idle` `:1783` | module 510 `A.a(t,i,dt, 0.5*walkSpeed=19, 120)` `:1784` |
| Flamethrower | `:4875` | `Idle` `:4876` | reload gate: `ammo < 90 && reload <= 0 -> reload = 2.2` `:4877` |
| Grenadier | `:5088` | `Idle` `:5089` | reload gate: `ammo < 6 && reload <= 0 -> reload = 4` `:5090` |
| shared ranged/Soldier | `:12937` | `O(t,i)` clears cover `:12795-12797`, `Idle` `:12939` | reload gate `ammo < magazine && reload <= 0 -> reload = reloadTime` `:12940-12942`; Soldier block `magazine 8, reloadTime 2.4, contactMemory 4` `:12333-12349` |
| Rat | `:13975` | `Idle` `:13977` | `A.a(t,i, r.a=1/60, 0.5*walkSpeed=30, 7)` `:13978` |
| Ant | `:14805` | `m || Idle` `:14805-14806` | only on colony-invalid arm `!(n >= 0 && col.alive[n])` `:14800-14802`; no wander/reload |
| SoldierAnt | shares Ant brain `:15012-15031` | same as Ant | same `m` call, memory 4 |
| Zombie | `:15344` | `Idle` `:15345` | inline heading wander `:15346-15353`: `wander += 1.2 * sin(time*(0.35 + ((0.618034*i) % 1)*0.4) + 2.39996*i) * dt`; goal `(cos,sin)(wander) * walkSpeed * 0.3`; no RNG |
| Cavalry | `:15722` | `Idle` `:15723` | none |
| Knight | `:15988` | `Idle` `:15989` | absent from production `unit-stats.json` |
| Ape | `:17583` | `Idle` `:17585` | `A.a(t,i,dt, 0.6*walkSpeed=54, 38)` `:17586` |
| Mage | `:19415` | `Idle` `:19416` | none |
| Snake | `:20895` | true: `Advance + O(t,i,dt)` `:20896`; false: `Idle` `:20899` | `A.a(t,i,dt, 0.6*walkSpeed=37.8, 40)` `:20900`, then `O(t,i,dt)` `:20901` |
| Giant | `:21624` | `Idle` `:21626` | `A.a(t,i, r.a=1/60, walkSpeed * J(0.5)=23, Q=45)` `:21627`; constants `J=0.5`, `Q=45` `:21922-21923`; blind branch `:21612-21623` already in `step_move::blind_wander` |
| Archer | `:22321` | `Idle` `:22322` | none |
| Ninja | `:22969` | `Idle` `:22970` | none |

Module 510 (`:13729-13790`) is the single shared helper `A.a`/`x.a`/`E.a`.
Constants: `r = [1.5, 5]`, `c = [1, 3.5]`, `l = 2`, `h = 0.25`, `d = 0.6`,
`f = 1.5` (`:13735-13740`). Formula:

```text
if time >= roamUntil[i]:
  start = (roaming[i] == 0)
  [sx, sy, count] = sum over live same-faction, same-type bodies within
                    reach + radius[i] (and same group when group >= 0) of
                    (x[i]-x[r], y[i]-y[r]) / max(dist, 0.001)
  roaming[i] = start ? 1 : 0
  if start:
    roamUntil[i] = time + rng.range(1, 3.5)
    wander[i] = count > 0 ? atan2(sy, sx) + rng.signed()*0.6
                          : heading[i] + 1.3*rng.signed()
  else:
    roamUntil[i] = time + rng.range(1.5, 5) * (count >= 2 ? 0.25 : 1)
if roaming[i] == 1:
  wander[i] += rng.signed() * 1.5 * dt
  goal = (cos(wander[i]), sin(wander[i])) * speed
```

There are no wall, water or mine checks in module 510; it reads only the
spatial query, type/group/cohort filters, the two roam timers and the RNG.
The query is inclusive at `reach + radius[i]` and skips dead bodies.
RNG order is exact: on a start `range(1,3.5)` then one `signed` (0.6 or 1.3)
then one `signed` for the per-tick advance; on a stop only `range(1.5,5)`.
While resting before `roamUntil` it draws nothing and returns no goal.

Snake `O` (`:21038-21047`, rotation `:21048-21053`, `h.a = 2*PI` module 376
`:10776`): `travelled += hypot(vx,vy) * dt`;
`a = 0.7 * sin((travelled / (12 * radius)) * 2*PI + 1.7*i)`;
rotate `(vx,vy)` by `clamp(a - weave, -0.7, 0.7)`; `weave = a`; rotate the
goal by `a`. It runs on both the true and false Snake branches.

## Production changes

- `src/sim/contact_reaction.rs` (142 lines): added `SoldierAnt` memory 4,
  `reaches_m` (Ant/SoldierAnt only when `colony <= 0`, which is how
  `hill_death::die` marks released ants), Snake true-branch speed
  `runSpeed = 158` and Snake `O`, plus `fallback` delegation.
- `src/sim/contact_false.rs` (new, 136 lines): exact per-brush false branch:
  pure Idle brake (`brake + integrate`), Flamethrower `90/2.2`, Grenadier
  `6/4`, Soldier weapon `magazine/reloadTime`, Dragon/Rat/Ape/Snake/Giant
  wander calls with exact speeds, reaches and dt sources (Rat and Giant use the
  fixed `1/60` brain constant; the others use the passed dt), Zombie inline
  heading wander (no RNG), Snake `O`, and Ant/SoldierAnt colony-invalid Idle.
- `src/sim/contact_wander.rs` (new, 146 lines): exact module 510 wander helper
  with spatial-grid/full-scan neighbour query, RNG order, roam timers, plus
  Snake `O` and the `snake_travelled`/`snake_weave` state.
- `src/sim/unit.rs`, `src/sim/unit_mk.rs`, `src/sim/spawn_unit.rs`: added
  `roam_until`, `roaming`, `snake_travelled`, `snake_weave` defaults.
- `src/sim/step_move.rs`: hook now tries `apply` then `fallback`; non-calling
  brushes and Ant with a live colony fall through unchanged.
- `PARITY.md`: updated the `m` false-branch sentence.

## Factual errors found and flagged

1. Snake's `m` call at `:20895` passes `E.runSpeed` (158), not `walkSpeed`
   (63). The previous port/report said `walkSpeed`; the true branch now uses
   `runSpeed`, while the false-branch wander uses `0.6 * walkSpeed = 37.8`.
2. Snake's true branch is `Advance + O(t,i,dt)`, and `O` was NOT handled
   before this branch: no Snake weave state or call existed in `src/sim`.
   `O` is now ported for both `m` branches; targeted Snake movement outside
   the `m` sites still does not call `O` (remaining blocker).
3. `SoldierAnt` shares the Ant brain (`module 527`, `C = {...R}` at
   `:15012-15031`) and reaches the same `:14805` call with memory 4. It was
   absent from the previous 14-brush table; it is now included.
4. The shared ranged brain's `Idle` + reload fallthrough (`:12938-12942`) also
   runs for a holds-ground Sniper when `hold_alert` (`:12918-12936`) declines.
   Sniper does not call `m` at `:12937`; it is kept as the existing advancing
   hold divergence and is not wired here.
5. Grenadier `assets/data/unit-stats.json` declares `ammo:90, reloadS:2.2`,
   contradicting the bundle: `init ammo = 6` (`:4942`), reload tick refills 6
   (`:4948`), empty-shot reload `4 * rng.range(0.9, 1.15)` (`:5032`), and the
   false gate `ammo < 6 -> reload = 4` (`:5090`). The false-branch gate uses
   the exact bundle `6/4` literals; the existing projectile magazine/reload
   path remains inconsistent (remaining blocker, no data-file edit here).
6. Module 510 has no wall, water or mine rules; those do not belong to this
   helper. The previous report's "Idle plus wander" placeholder was accurate
   as a summary but had no ported implementation.

## Tests

New deterministic production-driving files (all <= 200 lines):

- `src/sim/contact_false_idle_tests.rs`: pure Idle brake for eight brushes,
  Flamethrower `90/2.2`, Grenadier `6/4`, Soldier `8/2.4`, Ant/SoldierAnt
  live-colony gate and invalid-colony `m`/Idle, non-calling Boar/Necromancer/
  Roman/Sniper controls, ungrouped caller Idle, and the `move_by_state` hook
  replacing the centroid fallback only for callers.
- `src/sim/contact_wander_tests.rs`: start no-neighbour RNG order and timer,
  same-group ally `atan2` + 0.6 with excluded other-type/group/team/dead
  controls, stop `range(1.5,5)` with `0.25` factor for two allies and no draw
  while resting, inclusive `reach + radius` boundary, per-brush speeds/dt
  (Dragon 19, Rat 30, Ape 54, Snake 37.8, Giant 23), Zombie heading wander
  with no RNG.
- `src/sim/contact_snake_tests.rs`: `O` travelled/velocity/goal/weave and the
  clamp, plus Snake true branch `runSpeed` 158 and `O`.

Targeted raw runs, all green: `contact_reaction` 28, `cohort` 39,
`step_move` 14, `determinism` 2 (golden + `determinism_1000`), `battle` 394
passed and 7 ignored, `ai` filter 351 passed and 4 ignored, `state` filter 46
passed, `run::tests` 7, `wounded_remnants_at_opposite_edges_end_the_round` 1.
`cargo fmt --check` passed and `cargo clippy --all-targets` finished with zero
warnings.

Two existing test fixtures were updated because the intended false branch
changed their setup, with assertions kept unchanged and dated comments added:
`src/run_tests.rs` held/unheld squads now use Dragon (a wander caller that
moves on the first tick; targetless Soldier now stands in Idle), and
`src/sim/battle_stall_tests.rs` joins each wounded remnant to its team cohort
so hunt intel feeds `m` instead of relying on the removed centroid fallback.

## fail-on-old

Each mutation was applied alone, tested foreground, then restored from a byte
copy; sha256 before and after matched for every file.

| File | sha256 before and after | Mutation | Exact red result |
|---|---|---|---|
| `src/sim/contact_false.rs` | `fc407ab9025670d5a1abcaa0d12f8ffa3dd17d77f5149f453198c0101075bc78` | Grenadier `reload = 4.0` -> `0.0` | `grenadier_reloads_below_six_for_four_seconds` FAILED: `left: 0.0`, `right: 4.0` |
| `src/sim/contact_false.rs` | `fc407ab9025670d5a1abcaa0d12f8ffa3dd17d77f5149f453198c0101075bc78` | `set_idle` guard `!= IDLE` -> `== 255` | `the_hook_replaces_the_centroid_fallback_only_for_callers` FAILED: `left: 1`, `right: 0` |
| `src/sim/contact_wander.rs` | `c8bc935d035abd4b0939ff74cd6103a7f8dfecbd5801be1bf08dad877741c653` | roam start condition `time >= until` -> `if false` | `a_roam_start_without_neighbours_draws_range_then_signed_then_signed` FAILED: `started roaming` (plus unused `until` warning) |
| `src/sim/contact_false.rs` | `fc407ab9025670d5a1abcaa0d12f8ffa3dd17d77f5149f453198c0101075bc78` | Zombie `wander += 1.2 * ...` -> `0.0 * ...` | `zombie_heading_wander_uses_time_and_index_with_no_rng` FAILED: `assertion failed: (w.units[i].wander - angle).abs() < 1e-6` |
| `src/sim/contact_reaction.rs` | `b9e8da7e9dc4613aef612b93dfe9136f96bb189a84b13c4fcc675956c37b7693` | Snake true speed branch `&& false` | `snake_true_branch_uses_run_speed_and_applies_o` FAILED: `Snake uses runSpeed` |
| `src/sim/contact_wander.rs` | `c8bc935d035abd4b0939ff74cd6103a7f8dfecbd5801be1bf08dad877741c653` | `snake_travelled += speed * dt` -> `0.0 * speed * dt` | `snake_o_advances_travelled_rotates_velocity_and_goal_and_records_weave` FAILED: `assertion failed: (w.units[i].snake_travelled - travelled).abs() < 1e-6` |
| `src/sim/contact_reaction.rs` | `b9e8da7e9dc4613aef612b93dfe9136f96bb189a84b13c4fcc675956c37b7693` | `reaches_m` Ant gate `colony <= 0` -> `true` | `ant_and_soldier_ant_only_reach_m_without_a_live_colony` FAILED: `Ant: live colony reached m` |
| `src/sim/contact_false.rs` | `fc407ab9025670d5a1abcaa0d12f8ffa3dd17d77f5149f453198c0101075bc78` | `BUNDLE_DT` `1/60` -> `0.1` | `every_wander_brush_uses_its_own_speed_and_dt_source` FAILED: `Rat` |

## Golden

The digest moved because the golden drawing contains calling brushes
(Soldier, Archer, Giant) whose no-target branch now follows the bundle's
Idle/wander/reload path instead of the centroid fallback, and Giant's wander
consumes RNG. Re-recorded `ee3634710035aa4f` -> `e6fa44fa82807eb9`; drawing,
seed `0x5eed`, 1200 ticks, 40 units, `done=false` and `winner=None` are
unchanged; no assertion was relaxed. `determinism_1000` passes.

## Line counts (`wc -l`)

```text
     142 src/sim/contact_reaction.rs
     136 src/sim/contact_false.rs
     146 src/sim/contact_wander.rs
     171 src/sim/contact_false_idle_tests.rs
     172 src/sim/contact_wander_tests.rs
      82 src/sim/contact_snake_tests.rs
     243 src/sim/unit.rs
     100 src/sim/unit_mk.rs
     106 src/sim/spawn_unit.rs
     600 src/sim/step_move.rs
     199 src/sim/determinism_tests.rs
     236 src/sim/battle_stall_tests.rs
     198 src/run_tests.rs
     316 PARITY.md
```

`unit.rs`, `step_move.rs`, `battle_stall_tests.rs` and `run_tests.rs` were
already over 200; their edits were minimal. All new files are under 200 lines.

## Changed files

- New: `src/sim/contact_false.rs`, `src/sim/contact_wander.rs`,
  `src/sim/contact_false_idle_tests.rs`, `src/sim/contact_wander_tests.rs`,
  `src/sim/contact_snake_tests.rs`
- Modified: `src/sim/contact_reaction.rs`, `src/sim/unit.rs`,
  `src/sim/unit_mk.rs`, `src/sim/spawn_unit.rs`, `src/sim/step_move.rs`,
  `src/sim/determinism_tests.rs`, `src/sim/battle_stall_tests.rs`,
  `src/run_tests.rs`, `PARITY.md`
- New report: `docs/reports/2026-12-23-m-false-branch.md`

Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified),
`crops/`, `docs/briefs/2026-12-23-m-false-branch.md` (untracked). No commits,
pushes, GUI probes, background shells or full gate were run.

## Remaining blockers

- Roman `y` call sites at `:5676` and `:5711` remain as recorded in
  `docs/reports/2026-12-23-contact-reaction-wiring.md`.
- Sniper's post-`hold_alert` Idle + reload fallthrough (`:12938-12942`) is not
  wired; Sniper keeps the port's advancing hold divergence.
- Grenadier's JSON/projectile magazine and reload path still contradicts the
  bundle's `6/4`; the false-branch gate itself is exact.
- Snake `O` outside the two `m` branches (targeted Charge/Advance/sidle
  branches) is still unported; only the `m` true and false branches now run it.
- The bounded hook runs after the generic state machine at targetless
  Idle/Advance/Engage/Alert; brush-specific pre-branch states not carried by
  this port (for example Ape perch/subState and Ninja hop timer) are outside
  this branch's scope.
- Full gate (`scripts/gate.sh`) left to the coordinator.

## Process note

Two shell-guard refusals were hit during reconnaissance: an attempted `|| true`
was blocked by the shell guard and executed nothing, and an attempted
`sed -n` range read was blocked with exit 127 and executed nothing; both were
replaced with allowed tools. A double-quoted `rg` pattern containing backticks
caused a shell `command not found: m` message; the read was redone with the
read tool. No banned tool ran successfully. Test runs for `battle`, `ai` and
`state` were redirected to temp logs and read raw; the temp logs and byte
copies were removed after recording.
