# Unit animation walk fix (Slice A): stride size and limp

Branch `fix/anim-walk`, cut from current main. One tree, no worktree. No commits or
pushes. The full gate is left to the coordinator.

## Bundle sources (verified by reading `docs/research/assets/c3e6031.pretty.js`)

- `:22213` `beanFeet`: `amp = clamp(walk.y, 0, 1)`; foot a is
  `footStep(walk.x) * vec2(BEAN_REACH, 0.16) * amp` at `-0.22 + a.x - 0.2*walk.z`,
  foot b is `footStep(walk.x + PI) * vec2(BEAN_REACH, 0.16*(1-walk.z)) * amp` at
  `0.42 + b.x`. Both y are `-0.18 - lift`.
- `:23871-23873` `A = flee ? 1.6 : 1`; `S = clamp((0.45 - hp/maxHp) / 0.3, 0, 1)`.
- `:23874-23881` the `M` undead test and `M && (0.618034*i)%1 < 0.3` raising limp to `0.7`.
- `:23951-23961` `at = max(min(1.3, max(0, speed-8) / (0.6*max(1, walkSpeed))), 0.9*slip,
  0.9*stagger)`; `st` eases to it at `8 * frameDt`.
- `:24186-24188` `stridePhase = phase`, `strideSize = st * A`, `limp = S`.
- `:26293-26296` publication as `v_walk.x/y/z/w`.
- `:2787` weapon bob reads `min(walk.y, 1)`; `motion.rs` already matched it.

## Production changes

- `src/sim/anim.rs`: `Anim` gains `stride_size`, `stride_amp` (the bundle's `st`)
  and `limp`. `anim::step` calls the new `gait::step` before mood and sway.
- `src/sim/anim_gait.rs` (new, 84 lines): the exact target/smoothing above. Flee is
  applied after smoothing, as the bundle does at `:24187`. Stun zeroes the speed.
- `src/sim/snapshot_motion.rs` / `snapshot_rebuild.rs`: publish `stride_size` and
  `limp` on `SnapMotion`.
- `src/visuals/motion.rs`: `Motion` gains `limp`; `part` moved to the new
  `motion_part.rs` (54 lines) so both files stay under the cap.
- `src/visuals/walk.rs`: `limb_shift` applies `1 - limp` to limb 1's lift and
  `-0.2 * limp` to limb 0's x, on top of the existing `amp` scaling.
- `src/battle/field.rs`: the binary pose/state heuristic is replaced by
  `m.stride_size.clamp(0, 1)` and `m.limp.clamp(0, 1)`.
- `PARITY.md` row 85 wording updated; no row, count or bucket moved.

## What is not ported, and why

- The bundle's `0.9 * slip` and `0.9 * stagger` terms need springs this port does
  not carry; both stay zero and are named in `anim_gait.rs`.
- The `I` pushed speed is not available here, so the target reads velocity only.
- Only stun zeroes the stride; the bundle also zeroes it for a leaping body.
- The undead limp roll uses the stable `Unit::id`; the bundle uses the slot index.
  Same distribution, not the same body.
- `gait::step` runs before movement, so it reads last tick's velocity: one tick of
  lag, the same lag the existing sway has.

## Factual errors in the animation reports

- The recipe's `(speed/max_speed).clamp(0,1)` is not the bundle formula: it is
  `(speed - 8) / (0.6 * walkSpeed)` capped at `1.3`, smoothed at `8/s`, then
  `* 1.6` while fleeing. `maxSpeed` is not the divisor.
- The recipe says the limp source is absent and suggests publishing 0 or
  `1 - hp_ratio`. The bundle does carry it: `clamp((0.45 - hpRatio)/0.3, 0, 1)`
  plus the undead floor, so it is implemented now.
- The recipe's "add `Motion.stride_size`" would duplicate the existing
  `Motion.stride`, which is already documented as `walk.y`. `stride` now carries
  the published value instead, and only `limp` is new.
- The brief's "rest=0/run=1 as bundle" is true at a normal run, but the channel is
  not bounded by 1: it caps at `1.3`, and at `2.08` while fleeing. Consumers
  clamp, exactly as `beanFeet` and the weapon bob do.

## Tests

New/updated:

- `src/sim/anim_gait_tests.rs` (new): standing is 0/0; half speed gives half a
  stride; a slower body is between; a run saturates; flee multiplies; limp is
  0/0.5/1 at 45/30/15 HP and clamps; the undead roll varies.
- `src/visuals/walk.rs`: stride size scales the foot offset; limp shifts foot 0 by
  `-0.2` and removes foot 1's lift.
- `src/sim/snapshot_tests.rs`: the row publishes stride size and limp.
- `src/sim/anim_tests.rs`: stride size and limp are deterministic.
- `src/battle/field_pose_tests.rs` (new, moved from `field_unit_tests.rs` with
  `field_pose_tests` declared in `battle/mod.rs`): the walk-step assertion now
  publishes a stride row, since pose alone no longer moves a foot. The Giant
  wind-up/attack test moved with it.

Foreground targeted runs, raw output:

- `cargo test --lib anim`: 16 passed.
- `cargo test --lib walk`: 30 passed.
- `cargo test --lib legs`: 6 passed.
- `cargo test --lib field`: 73 passed, 2 ignored.
- `cargo test --lib snapshot`: 12 passed.
- `cargo test --lib determinism`: 2 passed.
- `cargo fmt --check`: clean, exit 0.

## Fail-on-old

Temporarily restored the old behaviour (binary `stride_size` from pose/state, and
`limp = 0`), then `sha256`:

```
before/after
bb4eb9bbb7ef8f6110ac0845ffefca102baace1b675a00c79c216578c3222e9d  src/sim/anim_gait.rs
20f7707287f7442f3429351697393216f69d6b028434445fefd9d0c32d85eba7  src/visuals/walk.rs
```

Both hashes are identical before and after the temporary edit, restored with
`cp` from the saved byte copies.

Red output:

```
thread 'sim::anim::gait_tests::stride_ramps_with_speed_instead_of_snapping' panicked at src/sim/anim_gait_tests.rs:37:5:
half speed should be half a stride, got 0
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1817 filtered out
```

```
thread 'visuals::walk::tests::limp_shifts_the_first_foot_and_shortens_the_second' panicked at src/visuals/walk.rs:187:9:
first foot (0.75, -0.0) -> (0.75, -0.0)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1817 filtered out
```

After restore, `anim`, `walk` and `field` are green again.

## Golden digest

`golden_trajectory_is_the_same_on_every_platform` passed unchanged at
`148fa57c4e25376f`: stride size and limp are render-only channels and touch no
position, health or RNG, so no re-record was needed or made.

## Files and line counts (`wc -l`)

| File | Lines | State |
| --- | ---: | --- |
| `src/sim/anim.rs` | 173 | changed |
| `src/sim/anim_gait.rs` | 84 | new |
| `src/sim/anim_gait_tests.rs` | 106 | new |
| `src/sim/anim_tests.rs` | 164 | changed |
| `src/sim/snapshot_motion.rs` | 102 | changed |
| `src/sim/snapshot_rebuild.rs` | 199 | changed |
| `src/sim/snapshot_tests.rs` | 137 | changed |
| `src/battle/field.rs` | 238 | changed (was 243; pre-existing over-cap, reduced) |
| `src/battle/field_unit_tests.rs` | 173 | changed (was 243) |
| `src/battle/field_pose_tests.rs` | 86 | new |
| `src/battle/field_bench.rs` | 171 | changed |
| `src/battle/mod.rs` | 57 | changed |
| `src/visuals/motion.rs` | 176 | changed (was 217; split to `motion_part.rs`) |
| `src/visuals/motion_part.rs` | 54 | new |
| `src/visuals/walk.rs` | 196 | changed |
| `PARITY.md` | 295 | wording only |

`docs/reports/2026-12-14-hud-pass.md` and `crops/` were already dirty in the
checkout and were not touched. No Cargo, vendor, HUD report, crop or existing
report/brief was edited.

## Left to the coordinator

- The full gate `scripts/gate.sh`.
- Any commit or push of this tree.
