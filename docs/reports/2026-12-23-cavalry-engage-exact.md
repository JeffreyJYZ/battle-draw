# Cavalry Engage exactness: stop-at-contact steering and melee RNG/recoil

2026-12-23 · branch `fix/cavalry-engage-exact` · based on `db2959e` (Roman marching)

## Bundle lines verified

Read directly from `docs/research/assets/c3e6031.pretty.js`:

- Cavalry brain `15664-15769`, hold branch `15701-15720`, wet Engage `15729-15743`.
- `X` melee helper `15888-15900`.
- `H.runSpeed = 150` and `H.walkSpeed = 75` in the Cavalry def `15605-15628`.
- The movement helper `h` is module 440 (`15556`, `11810`): `c` is `f`
  (`11827-11848`), which sets `goalX/goalY` toward a point at the given speed
  (with a nav/mine detour only when the line is blocked). It has no stop logic
  of its own.
- Vehicle steering is `et` (`17142-17173`): the desired speed is
  `min(len(goal), maxSpeed) * cos²` (`17151-17157`), so a zero goal means a
  desired speed of 0 and the body decelerates (`17163-17167`). That is why
  "the bundle does not call `h.c`" is equivalent to "brake", not "keep the
  previous goal".

Wet Engage `15733-15742` is exactly: if `d > radius[i] + radius[n] + 8`, call
`h.c` at `walkSpeed`; otherwise do nothing but `cooldown <= 0 && X(...)`. The
brain clears `goalX/goalY` at `15667-15668`, so inside that ring the goal stays
zero.

`X` (`15888-15900`) resolves the target with `r.B`, applies `r.h(t, e, 32, i)`
damage and gets the shield multiplier `c` back, pushes with `r.p(...,
100 * c, 0.25 * c)`, runs the block spark `r.g(..., c)`, emits Strike when
`c >= 1`, sets `attack = 1`, then draws:

1. `cooldown = 1 * rng.range(0.8, 1.25)`
2. `rng.next() < 0.5`, and if true `subState = 2`, `timer = time + 1 * rng.range(0.8, 1.25)`

The hold branch then applies to any live sub-state: `1` walks along the heading
at `N = 290` (`15704-15705`), while `2` walks away from the target at
`runSpeed = 150` (`15706-15711`).

## Production changes

`src/sim/step_move.rs` (509 lines, pre-existing over-cap, minimal edit):

- Added `within_melee` (`radius + radius + ENGAGE_PAD`).
- In the `ADVANCE | ENGAGE` arm, a wet Cavalry in Engage now gets a zero goal
  inside that reach instead of a `toward` goal, and still runs `seek` so flock
  and standoff apply as in the bundle. Outside the ring it keeps walking at
  `walkSpeed`; a live hold still wins. Dry Charge, Advance, Flee and every
  non-Cavalry path are untouched.

`src/sim/cavalry.rs` (200 lines):

- Added `RUN_SPEED` 150, `MELEE_COOLDOWN` (0.8, 1.25), `RECOIL_CHANCE` 0.5 and
  `RECOIL_HOLD` (0.8, 1.25).
- `charge_goal` now splits the hold by sub-state: `1` keeps the heading goal at
  `FULL_SPEED`, `2` steers away from the target at `RUN_SPEED` through the
  existing `step_move::toward` helper.
- `melee` now sets the cooldown and the recoil from the shared RNG in the
  bundle's exact order instead of a fixed `attack_cooldown_s.unwrap_or(1.0)`.

No `src/sim/step.rs` change was required.

## Skipped / remaining

- `X`'s hardcoded 32 damage, its `100 * c` push with `0.25 * c` stun, its
  blocked-hit spark (two extra RNG draws at `11264`) and its `r.B` perched-target
  redirect are not ported here. The port's melee still applies the brush's
  `damagePerHit`, which for Cavalry is the trample profile's 55, not `X`'s 32.
- A live hold is honoured in Engage and Charge through `charge_goal`. A hold in
  Advance is not steered, but it is unreachable from these arms: `X` only runs at
  `d <= radius + radius + 10 < 380`, where a dry Cavalry stays Charge and a wet
  one stays Engage.

## Tests (`src/sim/cavalry_engage_exact_tests.rs`, 7 tests)

- `wet_engage_stops_steering_inside_melee_reach` – no closing, no steering at
  the target, no blow while cooling down.
- `wet_engage_still_closes_outside_melee_reach` – 40 px away it still walks.
- `wet_engage_lands_exactly_one_blow_per_cooldown_at_contact` – one blow, then
  none inside the cooldown, cooldown inside [0.8, 1.25].
- `melee_draws_cooldown_then_recoil_in_the_bundle_order` – seed 2; asserts the
  exact cooldown, `sub_state = 2`, `timer = time + hold`, and that the RNG stream
  ends at the same position (three draws).
- `a_high_recoil_roll_leaves_the_substate_alone` – seed 1; two draws only, no
  recoil.
- `the_recoil_hold_steers_away_at_run_speed` – goal is away and 150 long.
- `the_contact_brake_is_cavalry_wet_engage_only` – a dry Charge and a Boar
  Engage still steer in.

Targeted suites, all raw and green on the final tree: `cavalry` 33 passed,
`trample` 19, `attack` 45, `state` 46, `step_move` 9, `determinism` 2, golden 1.
`cargo fmt --check` clean; `cargo clippy --all-targets` finished with no
warnings.

## Fail-on-old (sequential, each restored byte-identically)

Old production was `git show HEAD:<path>`; the new test module was registered in
the old `cavalry.rs` only for the run. Restored files hash to:

```
2b84b06a75e86e8fee32eea71e7eb45ec9cbc83aa4acd8d844ef0781b7118c54  src/sim/cavalry.rs
8b95650ad7a35e8e11e6b6c0e52e1d06016263b93e92270d58f29db04f8f2523  src/sim/step_move.rs
adf8a8f20d8c6d46726c9adc1cc857f09f727157703ca974532a21136fda6ecb  src/sim/cavalry_engage_exact_tests.rs
```

1. Stop at contact (old `cavalry.rs` + old `step_move.rs`):
   `closed in inside reach: 100 -> 100.094444` (tests:48).
2. Exact melee draws (old `cavalry.rs`):
   `assertion left == right failed: wrong cooldown draw · left: 1.0 · right: 0.8395843` (tests:101).
3. Recoil steering (old `cavalry.rs`):
   `the recoil did not steer away: Vec2 { x: 290.0, y: 0.0 }` (tests:133).

## Golden

Unchanged and re-recorded to nothing:
`golden trajectory digest 148fa57c4e25376f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`.
No assertion was relaxed and the drawing contains no Cavalry, so the new draws
never enter it.

## Line counts

```
200 src/sim/cavalry.rs
509 src/sim/step_move.rs
172 src/sim/cavalry_engage_exact_tests.rs
```

## Changed files

- `src/sim/cavalry.rs`
- `src/sim/step_move.rs`
- `src/sim/cavalry_engage_exact_tests.rs` (new)
- `PARITY.md` (section 9 paragraph)
- `docs/reports/2026-12-23-cavalry-engage-exact.md` (this report)

The full gate (`scripts/gate.sh`) was not run; it is left to the coordinator.

## Factual notes on prior claims

- `state.rs`'s `CHARGE_HOLD` doc says the extract shows `timer = time + 0.95`
  next to `subState = 2`. The bundle's sub-state 2 timer is
  `time + 1 * rng.range(0.8, 1.25)` (`15899`), not a fixed 0.95. The constant is
  not read on the Cavalry hold path (which uses `sub_state`/`timer`), so it was
  left untouched as out of scope.
- The brief's own bundle citations (`15733-15742`, `15701-15720`,
  `15888-15900`) and its description of `h.c` and of the current port behaviour
  all checked out.
