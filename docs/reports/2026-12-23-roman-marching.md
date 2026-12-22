# Roman marching: drilled Advance/Idle branch and stride phase

Branch `fix/roman-marching`, cut from `origin/main` `afb04da`. Brief:
`docs/briefs/2026-12-23-roman-marching.md`. Bundle source:
`docs/research/assets/c3e6031.pretty.js`.

## Bundle lines read

- `:5599-5727`, the drilled brain. `:5679-5710` is the formation branch:
  `u.face[i] = front`; `marching == 0` sets `inContact ? Advance : Idle` and no
  goal; `marching != 0` sets `Advance`, then walks toward `objX/objY` at
  `walkSpeed` when a wall has no line of sight or a mine blocks the segment,
  else writes `goalX/Y = (cos, sin)(front) * walkSpeed`.
- `:5616-5678`: close-contact Engage at `d <= radius[i] + radius[n] + 14 + 10`
  and the Charge branch, both returning before the formation branch. They are
  preserved untouched.
- `:8413-8627`: the footstep pass. `:8417-8424` skips a Roman's step while
  `marchHeard`, its cohort marches and is not charging. `:8613-8627` counts
  living Romans in marching, non-charging cohorts. `:8628-8639` sets
  `marchHeard = count >= 4 && amb-march buffer exists` and drives the
  `amb-march` and `amb-march-crowd` beds at 4 and 11.
- `:23762` `U = 2 * PI`. `:23830-23847` is the animation system's per-cohort
  marching copy and `stampAt` write. `:24172-24175` reads `stampAt` for a
  0.22 s size bob. `:23934-23940` forces `phase = clock * walkSpeed /
  (gait.stride * radius) * U` when `gait.inStep`, the cohort is drilled and
  marching. `:5587-5593` gives the Roman `gait.stride = 3` and `inStep: true`,
  the only `inStep` in the bundle.

## Brief and prior-record corrections

- `marchHeard` is a footstep-emitter flag, not a sim state, and the Roman
  count is at `:8613-8627`, not `:8622` alone (that line is the marching test
  inside the count). The audio triggers are `:8628-8639`.
- `stampAt` does not time footsteps. It feeds the drawn size bob in `pose`
  (`:24172-24175`), and the marching array at `:23830-23847` is the animation
  system's own per-cohort copy, separate from the sim's `groups.marching`.
- `inStep` and `stride` belong to the per-brush gait block, not to `drilled`.
  The port has no gait table, so `drilled` stands in for `inStep`; `STRIDE_RADII`
  is 3, which equals the Roman's own gait stride, so the denominator is exact
  for the Roman.
- Prior PARITY text called `marching` purely internal wheel state. That was
  true before this change and is now updated.

## Production changes

- New `src/sim/roman_march.rs` (143 lines): `drilled` ports `:5679-5710`,
  `stride_clock` ports the `:23934-23940` condition, `MINE_REACH` is the
  extracted `32.908` (`:14405`). Wall line of sight reuses the existing
  `giant_attack::line_clear` (`:1804` sampling), mine blocking ports the
  segment-distance test of `mines.blocks` (`:14521-14558`).
- `src/sim/step.rs`: `drilled` is called after the reaction gate and before the
  generic `move_by_state`, and owns the body when it returns true. The anim
  step now receives `stride_clock`.
- `src/sim/sway.rs`: `step_march(u, dt, march_clock)` replaces the phase advance
  with the forced clock phase when given; `step` is the old signature.
- `src/sim/anim.rs`: `step_march` passes the clock through; `step` unchanged.
- `src/sim/mod.rs`: module registration.
- `src/sim/world.rs`: `Cohort::marching` doc now names what is ported and what
  is not (same line count).
- `PARITY.md` section 9: the marching divergence is narrowed, and a new
  paragraph records exactly what landed and what remains.

## Tests

New `src/sim/roman_march_tests.rs` (166 lines), 9 tests driving production
functions: marching Roman faces the front and goals along it; non-marching
Roman idles without contact and advances in contact with no goal; charging,
engaging and fleeing keep their branch; a non-drilled Soldier never enters;
a wall and a mine each turn the walk toward the object; the stride clock is
only a marching drilled cohort's; the forced phase is the bundle's clock law;
and `step::step` wires both the branch and the stride clock.

Targeted suites, raw output:

```
cargo test --lib -- formation flock charge step_move battle anim determinism step_sound
test result: ok. 468 passed; 0 failed; 7 ignored; 0 measured; 1406 filtered out
```

`cargo test --lib roman_march`: 9 passed, 0 failed.

Golden: `cargo test --lib determinism` ran inside that set and passed
(`sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform`),
so the golden digest did not move.

`cargo fmt --check`: clean. `cargo clippy --all-targets`: finished with no
warnings.

## Fail-on-old

Each mutation was applied alone, the named test run, then `step.rs` restored
from a temp copy. `step.rs` sha256 before and after both runs:
`b0081cc37df8aeb811b08ad761a2fd22d41ebdcb2fbe67b397fec17ebbbfe5e3`.

1. Drilled wiring, `if super::roman_march::drilled(w, i, next, dt) {` changed to
   `if false {`, then
   `cargo test --lib sim::roman_march::tests::step_wires_the_marching_branch_and_its_stride_clock`:

   ```
   assertion `left == right` failed: front facing not wired
     left: 0.0
    right: 1.5707964
   test result: FAILED. 0 passed; 1 failed
   ```

2. Stride wiring, `let march = super::roman_march::stride_clock(w, i);` changed
   to `let march = None;`, same test:

   ```
   stride clock not wired
   test result: FAILED. 0 passed; 1 failed
   ```

   With the mutation in place `step.rs` was
   `fbbdb5fd1ed565bd827c986ca2a24ebcbc2f81017d715b8cf9030df0f65de1ee`; after the
   restore it is the value above, identical to the copy.

## File sizes

```
143 src/sim/roman_march.rs
166 src/sim/roman_march_tests.rs
296 src/sim/step.rs
119 src/sim/sway.rs
180 src/sim/anim.rs
281 src/sim/world.rs
299 PARITY.md
```

`step.rs`, `world.rs`, `sway.rs` and `anim.rs` were already near or over the
200 line cap; each got a minimal edit and no unrelated reorder.

## Remaining divergences

- The blocked-object arm has no `nav.direction` route: the sim has no nav grid,
  and `pathing` is only set by a dodge run here, so a Roman walks straight at
  the object instead of around the obstacle.
- Heard-march audio is not ported. Production audio synthesises neither
  `amb-march` nor `amb-march-crowd`, so `marchHeard` cannot become true and the
  Roman footstep skip does not apply. The count itself is audio-only.
- The `stampAt` size bob has no snapshot channel, so the 0.22 s stamp is not
  drawn.
- `sync_cohorts` runs in `battle::tick`'s lifecycle after the per-unit step, so
  the branch reads the previous tick's `marching` and `inContact`, while the
  bundle updates groups before brains. One tick of lag.
- The `inStep` gait flag is approximated by `drilled`.

Full gate (`scripts/gate.sh`) is left to the coordinator.
