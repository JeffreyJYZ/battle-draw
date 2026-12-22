# Cavalry follow-up: Engage cooldown and hold movement

Date 2026-12-22. Branch `fix/cavalry-engage-cooldown` at `01edc72`, one tree, no worktree.
Findings 1 and 3 of `docs/reports/2026-12-22-sweep-fix-review.md`, on top of the wet Engage fix.

## Bundle facts (read directly)

`docs/research/assets/c3e6031.pretty.js`, Cavalry brain `:15664-15769`, `X` at `:15888-15900`.

- Stun returns first (`:15670-15672`), then the hold branch (`:15701-15720`), then water
  (`:15729-15743`): so the order is stun, hold, cooldown, blow.
- Wet Engage gates the blow with `u.cooldown[i] <= 0 && X(t, i, n, o / d, c / d)` (`:15742`).
- `X` sets `u.cooldown[i] = 1 * t.rng.range(0.8, 1.25)` (`:15896`).
- A live hold sets `goalX/Y = cos/sin(heading) * N` (`:15704-15705`) and returns at `:15713-15717`,
  before the wet branch. `subState == 2` instead sets an away-from-target goal at `runSpeed`
  (`:15706-15711`), which is the pre-existing `charge_goal` approximation.

## Finding 1: confirmed and fixed

`engage` gated only stun and the hold, then called `melee` every tick; `melee` wrote the cooldown but
never read it. A wet Cavalry in contact therefore landed a 55-damage blow every tick.

- `src/sim/cavalry.rs`: after the stun and hold checks, `if w.units[i].cooldown > 0.0 { return; }`
  before `melee`, matching `:15742`. Stun and hold still come first, as in the bundle.
- New test `wet_engage_melee_respects_the_cooldown` (`src/sim/cavalry_followup_tests.rs`): a 1e6 hp
  victim held in reach for 30 ticks (0.5 s) takes exactly one blow. Existing single-blow and
  no-trample tests stay green.

Fail-on-old, controlled by removing only the cooldown block from the fixed file:

```
running 1 test
test sim::cavalry::followup_tests::wet_engage_melee_respects_the_cooldown ... FAILED

---- sim::cavalry::followup_tests::wet_engage_melee_respects_the_cooldown stdout ----
thread 'sim::cavalry::followup_tests::wet_engage_melee_respects_the_cooldown' panicked at src/sim/cavalry_followup_tests.rs:53:5:
assertion `left == right` failed: wet Engage landed 30 blows in half a second
  left: 30
 right: 1

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1868 filtered out
```

Restore evidence: `src/sim/cavalry.rs` sha256 `c902e8f47f704dd91973081e09e6fc5faca70df6431bc7bed025fddf2c55b379`
before the controlled revert and the same digest after restoring it; the test then passed.
(`01edc72`'s own `cavalry.rs` is `e8780e5baa37b27613921d178b8e70d49dc4da406e89ce483532ae0dd0612a28`,
the same gate-less behaviour.)

## Finding 3: confirmed and fixed

`step_move` ran the Engage walk speed before `engage` could see a live hold, so a Cavalry that
armed a hold on land and then entered water walked at 75 toward its target instead of heading at
`N`.

- `src/sim/step_move.rs`: in the `ADVANCE | ENGAGE` target arm, a Cavalry in `ENGAGE` with
  `sub_state != 0 && time < timer` takes `cavalry::charge_goal` (heading at `FULL_SPEED`); otherwise
  it keeps the wet Engage `walkSpeed`. An expired timer falls through to the walk on that same
  tick, matching `:15719` then `:15739`.
- New test `engage_movement_honours_a_live_trample_hold`: a wet Cavalry faces east with a hold armed
  and its target 300 px south. After 20 ticks speed is above 150 (the hold ran at `N`); with the
  timer expired and the target moved straight ahead, 60 ticks settle the speed into `50..100`
  (walkSpeed 75).

Fail-on-old, controlled by removing only the hold arm from the fixed file:

```
running 1 test
test sim::cavalry::followup_tests::engage_movement_honours_a_live_trample_hold ... FAILED

---- sim::cavalry::followup_tests::engage_movement_honours_a_live_trample_hold stdout ----
thread 'sim::cavalry::followup_tests::engage_movement_honours_a_live_trample_hold' panicked at src/sim/cavalry_followup_tests.rs:68:5:
a live hold moved at 0.00000000037362033, not full speed N

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1868 filtered out
```

Restore evidence: `src/sim/step_move.rs` sha256
`e4aef99d144dc276eb3dd642624ffb8ddabe074ab17d21587e18480e05acfd46` before the controlled revert and
the same digest after restoring it; the test then passed.

## Targeted runs on the fixed tree

Raw `cargo test --lib` per filter, foreground, no pipe:

- `cavalry`: 26 passed, 0 failed.
- `trample`: 19 passed, 0 failed.
- `attack`: 45 passed, 0 failed.
- `state`: 45 passed, 0 failed.
- `step_move`: 9 passed, 0 failed.
- `determinism`: 2 passed, 0 failed, golden trajectory unchanged (not re-recorded).

`cargo fmt --check` clean. `cargo clippy --all-targets` finished with zero warnings.

## Line counts (`wc -l`)

```
182 src/sim/cavalry.rs
 87 src/sim/cavalry_followup_tests.rs
495 src/sim/step_move.rs
```

`step_move.rs` is a pre-existing over-cap file with a minimal edit; the two files that carry the
new work are under 200.

## Changed files

- `src/sim/cavalry.rs`
- `src/sim/cavalry_followup_tests.rs` (new)
- `src/sim/step_move.rs`
- `docs/reports/2026-12-22-final-sweep-cavalry-followup.md` (this report)

No prior report or brief was edited. Full gate left to the coordinator.
