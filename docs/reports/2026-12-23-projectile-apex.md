# Projectile apex: arc height, wall threshold, bounce scaling, spawns and drawn height

Date: 2026-12-23. Branch `fix/projectile-apex`, cut from `a1fc2d5` (current main content after the morale/brain split). Bundle `docs/research/assets/c3e6031.pretty.js`, lines read directly.

## What the bundle does

- `Projectile` carries an `apex` float (`:12611`, array `:12641`, reset to 0 on spawn `:12704`).
- Grenadier launch sets `apex = 0.3 * dist((h,d), (y,w))` after the spread (`:5076`), where `(y,w)` is the muzzle at the body heading and `(h,d)` is the post-spread aim point.
- Grenadier death drop sets `apex = 5` and `bounces = 0` (`:5115-5117`).
- Archer arrow sets `apex = 0.35 * w` (`:22396`), with `w = dist((h,f), (v,y))`, the post-spread aim distance from the muzzle.
- The grenade travel path (`lt`, `:3671-3819`) computes `r = 1 - life/maxLife` (`:3710`) and only takes the wall arm while `4*apex*r*(1-r) < 10` (`:3712`). Otherwise the proposed position is accepted (`:3723`).
- On a ground relight (`:3777-3807`) the velocity and life are refilled and `apex *= ice ? 0.12 : 0.3` (`:3797`), then `trail = -1`.
- A host loss or a host absorb zeroes the apex (`:3687`, `:3761`).
- The renderer (`writeProjectiles`, `:28078-28146`) draws a grenade body at `r - l` with `l = 4*apex*t*(1-t) + (trail<0 ? 0 : 8)*(1-t)` and its shadow at the ground point (`:28113-28119`). An arrow uses `l = 4*apex*c*(1-c) + 8*(1-c)` and pitches by `h = (4*apex*(1-2c) - 8)/maxLife` (`:28122-28128`).

## Brief corrections

1. **`w` at `:22396` is not the shooter-to-target distance.** It is the distance from the arrow's muzzle `(v,y)` to the post-spread aim point `(h,f)` (`:22378`), where `h` and `f` are the smoothed aim plus independent per-axis triangular jitter (`:22373-22374`). The brief's "likely aim distance" is right only in that loose sense.
2. **`t` in the renderer is flight progress, not `life/maxLife`.** `On(t,e,n) = 1 - min(e, t + (1-n)*h.a)/e` (`:28205`), where `n` is the interpolation alpha. The arc and grenade-height formulas are symmetric in `t` and `1-t`, so the brief's numbers survive, but the arrow pitch term `(1-2c)` does not: using `life/maxLife` would flip the pitch. The port uses progress, `r = 1 - life/maxLife`.
3. **The host release and absorb apex zeroing has no counterpart.** This port has no hosted-projectile state (no `host`, `hostGen` or `hostSplit`), so there is nothing to zero. Every other apex write in the bundle is covered (spawn zero, launch, death drop, arrow, ground bounce).
4. The wall gate wording and the 5 / 0 death-drop values check out.

## What changed

Sim channel:

- `src/sim/projectile.rs`: `Projectile::apex` (default 0), `WALL_CLEAR_HEIGHT = 10`, `APEX_BOUNCE_SCALE = 0.3`, `ICE_APEX_BOUNCE_SCALE = 0.12`; `flight()` is `1 - life/maxLife`, `arc_height()` is `4*apex*r*(1-r)`, and `shot_apex(name, distance)` gives the Archer's `0.35 * distance`.
- `src/sim/projectile_step.rs`: the wall arm is gated on `arc_height() < WALL_CLEAR_HEIGHT`. With apex 0 this is always true, so flat shots are unchanged.
- `src/sim/projectile_expire.rs`: a ground relight scales the apex by 0.3, or 0.12 on ice, after the life refill.
- `src/sim/grenadier.rs`: launch sets `apex = 0.3 * dist((h,d), (y,q))`.
- `src/sim/specials_blast.rs`: the death drop sets `apex = 5.0` (its bounces were already 0).
- `src/sim/attack_fire.rs`: the shared shot fills `apex` from `shot_apex`.

Snapshot and renderer:

- `src/sim/snapshot.rs`: `SnapProjectile` gains `apex`, `life` and `max_life`.
- `src/sim/snapshot_rebuild.rs`: publishes those fields, and tags an Archer arrow in `kind`.
- `src/battle/field_projectiles.rs` (new): the projectile streak pass moved out of `field.rs` so both stay under the file cap. It applies the bundle height law, keeps a grenade's shadow on the ground, and pitches an arrow by the arc's descent.
- `src/battle/field.rs`: calls the new module.

## Tests

New or extended, all through production paths:

- `src/sim/projectile_apex_tests.rs` (included from `projectile.rs`): arcing grenade clears a wall mid-arc; near-ground grenade bounces; the strict `< 10` threshold at exactly 10 versus 9.9; ground bounce apex 10 to 3, and to 1.2 on ice.
- `src/sim/snapshot_projectile_apex_tests.rs`: apex, life and max_life reach `SnapProjectile`; an Archer-owned shot is tagged and a dead-owner shot is not.
- `src/battle/field_projectile_height_tests.rs`: exact lifts, arrow pitch sign, drawn direction, ground shadow, and the flat-shot control.
- `src/sim/grenadier_tests.rs`: launch apex equals `0.3` times the control-replayed muzzle-to-aim distance.
- `src/sim/attack_fire_tests.rs`: Archer apex equals `0.35 * 60`, Soldier apex is 0.
- `src/sim/specials_fixes_tests.rs`: every death drop carries apex 5 and bounces 0.

Existing projectile literals in 30 test files gained `apex: 0.0` so they still build; no assertion was relaxed.

## Fail-on-old evidence

Each behaviour was reverted alone, the named test run, then the exact text restored. Restored file sha256 equals the value taken before the revert.

| Reverted behaviour | Test | Result on old | Restored sha256 |
| --- | --- | --- | --- |
| wall height gate | `an_arcing_grenade_clears_a_wall_mid_arc` | FAILED, "cleared shot did not move: 250" | `5fa9a938ddd48503e25b1e07dcac16895656917d1e3bdf610ddeecb319a935cd` |
| bounce apex scaling | `a_ground_bounce_scales_the_apex` | FAILED, "ice false: apex 10 want 3" | `b243e3ea1e1599b15b6e06ff3b1aff88b258a949508d5337e14d05c8531bd300` |
| Grenadier launch apex | `flight_time_and_velocity_are_the_distance_model_near_and_far` | FAILED, "apex 0 want 24.027216" | `c7e8d80be622a015d1144ec1ab4f0bc60d0f7035ada8f39759083c004825c268` |
| Archer apex | `an_arrow_carries_its_arc_and_a_rifle_round_none` | FAILED, "apex 0 want 21" | `ef34d5e5ae71d4320d99fc2be2a138bc7aa83193137ef86aca4c9a1d91ddd3f8` |
| death-drop apex | `a_dropped_grenade_carries_apex_five_and_no_relights` | FAILED, "left: 0.0 right: 5.0" | `782dc48d3bb4398c093537c5938de250155f33146e2274f560e8abddae890509` |
| snapshot apex | `a_grenade_publishes_its_apex_and_flight_clock` | FAILED, "left: 0.0 right: 24.0" | `0be2e4e48720aa1a17e41ce972c2dba1da02b52701e94d6365d9cb02c5366332` |
| renderer height law | `the_lifts_are_the_bundle_formulas` | FAILED on the 24.0 lift | `dad046249d42d1b506d93dbdd56e14382b53d71e5dd4db10eb09e628353a6331` |

These hashes were taken at restore time, before a later `cargo fmt` reflowed some files. The measured fact is that each restore matched byte for byte.

## Remaining gap

The port draws one simplified streak, not the bundle's sprite quads. Landed: the body height, the grenade ground shadow (as an ellipse at the ground point), and the arrow's pitched direction. Not landed, as an art simplification: the bundle's separate 6.5x5 shadow sprite, the grenade head size `14*t` and growth `5*(1+0.012*l)`, the arrow's flame trail when alight, and `On`'s interpolation term `(1-e)*h.a` (the port has no interpolation alpha). The arrow's apex also uses the port's target distance, where the bundle's `w` is measured to the post-spread aim point; the port spreads by angle and does not keep that point, and its `speed * life` is exactly the distance, so the value is exact for the arrow it spawns.

## Verification

- `cargo test --no-run`: clean.
- Targeted suites: `cargo test projectile` 80 passed, `cargo test field::projectiles` 5 passed, `cargo test grenadier` 21 passed, `cargo test an_arrow_carries` 1 passed, `cargo test specials` 28 passed, `cargo test snapshot` 23 passed, `cargo test ice` 102 passed, `cargo test field` 81 passed.
- `cargo test determinism`: 2 passed, including the golden trajectory, so the RNG draw order is unchanged.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: zero warnings.
- The full gate was not run, per the brief.
