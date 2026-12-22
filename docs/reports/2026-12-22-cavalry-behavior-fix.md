# Cavalry behavior fix

Branch `fix/cavalry-behavior`, based on `e569ee6` (Rune upgrade and Roman formation fix). One tree, no worktree. Scope: the Cavalry stall/Charge port from `docs/reports/2026-12-22-cavalry-behavior-audit.md`. No HUD report, `crops/`, Cargo, vendor, existing report or brief was touched.

## Bundle authority (`docs/research/assets/c3e6031.pretty.js`)

- Def block `H` starts at `:15605`, `type: Cavalry` `:15606`, ends `:15660`. `locomotion Vehicle` `:15620`, `walkSpeed 75` `:15621`, `runSpeed 150` `:15622`, `maxSpeed 300` `:15623`, `accel/decel 340` `:15624-15625`, `turnRate 3` / `turnSpeedFalloff 70` `:15626-15627`, `sightRange 380` / `alertSightRange 420` `:15628-15629`, `reactionTime 0.25` `:15631`, `huntRange 1/0` `:15632`, `minDistance 0` `:15633`, `intelligence Animal` `:15635`. Profile `N = 290`, `P = { fullSpeed: N, minSpeed: 130, damage: 55, ... slowdown: 0.72 }` `:15575-15587`.
- Brain `:15664-15769`. Order: stun return `:15670-15672`; burn -> Flee `:15675-15684`; startle `y.a` -> Flee `:15685-15690`; near fire `W` -> Flee/smoke `:15691-15698`; role smoke `K` `:15692-15694`; already Flee -> move `:15699-15700`; subState hold `:15701-15720`; no target -> idle wander `h.a` or Idle `:15721-15724`; wet and `d <= 380` -> Engage `:15729-15743`; `(!m && d > 240) || d > 380` -> Advance `:15744-15755`; else Charge `:15756-15769`.
- Charge base: `w = min(d/N, 0.4)`, `x = o + vx[n]*w`, `k = c + vy[n]*w`, `A = hypot(x,k) || 0.001`, goal `= (x/A)*N, (k/A)*N` `:15757-15762`. At `speed >= minSpeed && !wet`, a trample that returns `> 0` sets `subState = 1` and `timer = time + 0.8 * rng.range(0.8, 1.25)`; otherwise `cooldown <= 0 && d <= radius + radius + 10` runs the melee `X` `:15763-15769`.
- Hold: while `time < timer` and `subState == 1`, goal `= cos/sin(heading) * N`, then the same trample gate `:15704-15717`.
- Advance and the wet Engage walk use `walkSpeed` (`h.c`, `:15747-15753`, `:15739`); Charge sets the goal directly and the vehicle steer turns it.

## Production summary

- New `src/sim/cavalry.rs`: `next_state` (Cavalry has no Alert; wet -> Engage; Charge hysteresis 240/380; burn/Flee); `charge_goal` (lead vector, or heading while the hold runs); `strike` (trample at speed, arm the hold on a hit, melee at contact when slow or wet).
- `src/sim/step.rs`: after `decide_full`, Cavalry's answer is mapped through `cavalry::next_state`. After movement, `cavalry::strike` runs for Cavalry in Charge, beside the existing Engage dispatch.
- `src/sim/step_move.rs`: the Charge arm uses `cavalry::charge_goal` for Cavalry; every other unit keeps `runSpeed * 1.5` toward its target.
- `src/sim/mod.rs`: one line, `pub mod cavalry;` before `charge`.

The real stall path was the Alert brake: the port's generic machine put Cavalry in Alert and `move_by_state` fell to `_ => brake` for 0.4 s, repeatable every perception cycle. Cavalry's own brain never enters Alert.

## Factual errors found in the brief/audit

1. The audit says "bundle's Alert is a brief stand" and recipe D proposes moving during Alert at `walkSpeed`. Cavalry's brain has no Alert branch at all (`:15664-15769`), so the correct fix is that Cavalry is never in Alert; moving during Alert would keep a state the bundle never gives it.
2. The brief cites the Cavalry def/brain as `15606-15720`. The brain ends at `:15769`; `:15720` is mid-hold-handling.
3. The audit's Charge band `33 < d <= 240` is not the bundle's rule. Charge starts at `d <= 240` regardless of engage range, and once `m` (already Charge) is true it continues to `380` (`:15744`). This port follows it: a dry Cavalry is in Charge even at contact, and `cavalry::strike` dispatches the trample or the contact blow; wet Cavalry still Engages.
4. The hold timer is not armed on Charge entry. The bundle arms it only when a trample hits (`:15763-15766`), and the hold is `0.8 * [0.8, 1.25]` = `[0.64, 1.0]` s, not the "0.8-1.0 s" the audit states.
5. "Bundle tramples during Charge/Engage" is imprecise: trample is Charge (plus the burn/startle/fire pre-branches); the wet Engage branch uses the ordinary melee `X` (`:15742`), not the trample.
6. The audit's note that `state::decide` gives Idle Cavalry the 380 sight is right, but the post-Alert 420 is `alertSightRange` because `state != Idle` (`ai::sight_for`), so both numbers are correct in different states.

## Tests

New modules `src/sim/cavalry_tests.rs` and `src/sim/cavalry_strike_tests.rs` (registered from `cavalry.rs`):

- bundle constants 290/130/240/380/0.4;
- no Alert: Idle/Alert at 100 px -> Charge, at 500 px -> Advance; no target -> Advance;
- Charge hysteresis: Charge survives at 300, a fresh Advance unit does not; Charge drops past 380;
- wet -> Engage, burning -> Flee, decision Flee preserved;
- an alerted Cavalry charges and has nonzero speed after one tick;
- lead goal: magnitude 290, `(285.79, 49.33)` for a target at 100 px moving 50 px/s;
- hold goal walks along the heading, not at a target behind;
- a 290 px/s trample arms `subState 1` with a hold in `[0.64, 1.0]`;
- a slow Cavalry at contact still deals melee damage and sets cooldown;
- Soldier control: Alert is kept and it brakes (mapping does not leak);
- two three-unit Cavalry lines close and land trample impacts inside 240 ticks.

Foreground runs (all raw, no filter):

- `cargo test --lib cavalry` -> 20 passed, 0 failed.
- `cargo test --lib trample` -> 15 passed, 0 failed.
- `cargo test --lib transition_` -> 12 passed, 0 failed.
- `cargo test --lib step_move` -> 9 passed, 0 failed.
- `cargo test --lib determinism` -> 2 passed, 0 failed.
- `cargo fmt --check` -> clean.

## Fail-on-old

Before: `sha256sum` step.rs `80b328351e8ef557ee462587d8be3d50c6e1408dc5a5b76c7108270aa346a245`, step_move.rs `36219d4881f22a5c8980e96b1621ce00365e296dd2ef5ce9d2a1521993b9655b`. Both files were copied to `$TMPDIR/cavalry-fail-on-old/`, then the two integrations were disabled (`if w.units[i].kind == UnitKind::Cavalry` -> `if false` in both files) and `cargo test --lib cavalry` ran:

```
---- sim::cavalry::tests::an_alerted_cavalry_charges_and_moves_within_one_tick stdout ----
thread '...' panicked at src/sim/cavalry_tests.rs:116:5:
assertion `left == right` failed: Alert must map to Charge, not brake
  left: 1
 right: 4
test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 1790 filtered out
```

`left: 1` is Advance, `right: 4` is Charge. The backup was copied back; `sha256sum` returned the same two hashes above, and `cargo test --lib cavalry` then passed 20/20. The pure-function tests cannot fail on old code because the functions did not exist; the integration test is the one that proves the wiring, and it does.

## Golden

`golden_trajectory_is_the_same_on_every_platform` passes with the recorded `0x148f_a57c_4e25_376f` unchanged. The golden drawing fields Soldier, Archer, Giant and Boar, no Cavalry, and every change here is gated on `UnitKind::Cavalry`, so no digest move was intended and none occurred. No assertion was relaxed.

## Not ported (reported, not guessed)

- Startle (`y.a`, `:15685`) and near-fire flee/smoke (`W`, `:15691-15698`): no counterpart for startle or a near-fire check on the unit.
- Role-based random smoke (`K`, `:15692-15694`) and the idle wander `h.a` (`:15721-15722`); the port advances Idle Cavalry to the team/cohort goal instead.
- `stickyTarget` retention (`:15630`) and the wet Engage's `walkSpeed` movement (`:15733-15742`); the port keeps its Engage speed and sight-based acquire.
- Generic Alert braking for non-holds units remains a port divergence from the bundle's ranged brain, which Advances instead (`:12894-12896`). It is left unchanged for other units on purpose; the report above recommends a separate change with its own tests.

## File sizes (`wc -l`)

```
147 src/sim/cavalry.rs
167 src/sim/cavalry_tests.rs
119 src/sim/cavalry_strike_tests.rs
281 src/sim/step.rs        (was 262; +19)
476 src/sim/step_move.rs   (was 470; +10/-4)
201 src/sim/mod.rs         (was 200; +1)
```

`step.rs` and `step_move.rs` were already over 200 and only took minimal additions. `PARITY.md` was not changed: no row covers Cavalry's brain state, and row 61 (Boar/Cavalry toss) stays accurate because `trample.rs` is untouched, so no status, count or bucket moves.

## Changed files

- `src/sim/cavalry.rs` (new)
- `src/sim/cavalry_tests.rs` (new)
- `src/sim/cavalry_strike_tests.rs` (new)
- `src/sim/step.rs`
- `src/sim/step_move.rs`
- `src/sim/mod.rs`
- `docs/reports/2026-12-22-cavalry-behavior-fix.md` (this report)

Full gate (`scripts/gate.sh` / `bun run gate`) was not run, per the brief; it is left to the coordinator.
