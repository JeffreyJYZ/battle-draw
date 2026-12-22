# Unit animation Slice B: attack and aim pose channels

Branch `fix/anim-attack`, cut from `fix/anim-walk` (Slice A at `0eaf837`). One tree, no worktree.
Source of truth: `docs/research/assets/c3e6031.pretty.js`, the unit shader at `:22213` and the pose
writer at `:26006-26296`. Companion reports: `2026-12-22-unit-animation-channel-recipe.md` and
`2026-12-22-unit-animation-fidelity-audit.md`.

## 1. Bundle facts verified

- **Pose meaning** (`:22213` shader comment): `pose: x = aim (radians, + = down), y = attack pose
  (1 at the attack, falling to 0), z = dazed (0..1), w = signature move`. So `v_pose.x` is the aim
  angle, not the unit's facing.
- **Pose writer** (`:26024-26028`): `let kt = wt > 0 ? bt : PI - bt; kt = clamp(atan2(sin kt, cos
  kt), -1.1, 1.1)`, where `bt = this.look[i]` (`:26016`) and `wt` is the facing sign. `this.look`
  is a spring toward the facing or movement angle, stiffness 260, damping 26 (`:26006-26015`).
- **Pose row packing** (`:26287-26296`): `Y[he+8] = kt` (aim), `+9 = z.attack`, `+10 = Qt`,
  `+11 = z.signature`, `+12 = Kt` (walk phase), `+13 = Wt` (stride), `+14 = z.limp`,
  `+15 = z.mood`. The `v_pose` texel is `(kt, z.attack, Qt, z.signature)`.
- **Curves** (`:22213`): `jab(a)` = `t = 1-a`; `t < 0.2` -> `1-(1-s)^3`, `s = t/0.2`; else
  `(1-u)^2 cos(4.71239 u)`, `u = (t-0.2)/0.8`. `recoil(a)` = `(1-t)^2 cos(4.71239 t)`, `t = 1-a`.
  `swordSwing(t)` = `<0.12: (t/0.12)^2*1.08`; `<0.25: 1.08-0.08*smoothstep(0.12,0.25,t)`;
  else `1-smoothstep(0.35,1.0,t)`.
- **Weapon lean** (`held.x`, `:2787`): `pose.x += WEAPON_LAG*sway + WEAPON_BOB*sin(2*walk.x)*
  min(walk.y,1)`, already `Motion::weapon_lean`.
- **Per-branch use of `held.x` / `pose.y`** (`:22213`, all read directly):
  - rifle (shapes 0 Soldier, 6 Sniper): `rot(g-HAND, pose.x - kick*0.35) + vec2(kick*0.35,0)`,
    `kick = recoil(pose.y)`.
  - Roman spear (shape 7, lowered): `rot(g-HAND, pose.x*0.7) - vec2(0.4*thrust, 0)`,
    `thrust = jab(pose.y)`.
  - bow (shape 11): `rot(g-HAND, pose.x - 0.12*draw + shake)`.
  - katana (shape 46): `rot(g-(HAND-(0.05,0.05)), -0.75 + pose.x*0.4 + (-0.95+2.15*swordSwing(t)))`,
    `t = 1-pose.y`.
  - Cavalry lance (`cavalryBean`): `rot(g-(0.3,-1.78), ...) - vec2(thrust-drawn, 0)`,
    `thrust = jab(pose.y)*LANCE_THRUST`, `LANCE_THRUST = 0.5`.
  - Zombie arms (`zombieArm`): `rot(g-HAND, pose.x*0.5 + pose.w*0.5 + limp)` and
    `halfLen = (1.35 + jab(pose.y)*0.35)*0.5`, a box whose near end `x = -0.3` is fixed.

## 2. Production change

- `SnapMotion` now carries `attack` (`u.stance.attack`) and `aim` (`aim_angle(u.facing)`) beside the
  existing channels. `aim_angle` is the writer's own mirror, wrap and +-1.1 clamp.
- `Motion` carries `attack` and `aim`. `Motion::from_snap` moved the field's 46-line motion literal
  into the visuals module (so `field.rs` stays under the cap); it maps every old field identically
  plus the two new ones.
- New `src/visuals/attack_pose.rs`: `jab`, `recoil`, `sword_swing` and `layer_part`, which returns
  the exact `Part` for the verified branches above (rifle, spear, bow, katana, lance shift, Zombie
  arm reach/scale). `layer_rules::part_of` prefers that part when it exists.
- The lance keeps the existing sway turn and adds only the exact `-0.5*jab` shift. The Zombie arm
  scales about its fixed near end `x = -0.3`, matching the shader box, not about the hand.

## 3. Blockers (not invented)

- **Pupil aim shift**: the shader's pupil offset is `sin(aim)*h*0.35` with
  `h = rr*(1 - min(0.7, squint*(1-scared) + 0.4*angry))`. `rr` is an SDF parameter per brush and
  `squint` is a per-call constant (0 default, 0.15 Cavalry rider, 0.3 masked Ninja). The extracted
  pupil geometry is a baked loop, so no exact `rr`/`h` is published. Not implemented.
- **Boar head turn, snake lunge, ape punch, alligator/piranha/cheetah bites**: the moving part is
  baked into the body/skull layer or drawn procedurally, with no separate transformable layer.
- **Mage staff**: the shader turns it about `HAND+(0.25,0)` at an absolute angle with no weapon
  lean; composing that with the existing lean about `HAND` needs two turns per layer, which `Part`
  does not carry, and `frame.rs` is at its 200-line cap.
- **Daze (`v_pose.z`), signature (`v_pose.w`), reload and `v_more`** are still unpublished; the
  Giant's own `giant_attack` channel is unchanged.

## 4. Factual errors in the recipe / audit / brief

1. Recipe §2 (`:66`) says `v_pose.x` is the unit's facing angle and to publish `u.facing`. The
   shader comment and writer say it is the aim angle, mirrored by facing and clamped, from a
   smoothed look spring (`:26006-26028`). This port publishes the steady-state derivation from
   `u.facing`; the spring transient is not reproduced.
2. Recipe §3 (`:56`) and the brief (`:14`) expect new snapshot fields to change the determinism
   digest. They do not: the golden `digest` hashes world unit positions/HP and round state only
   (`src/sim/determinism_tests.rs`), never `SnapMotion`. Measured unchanged: `148fa57c4e25376f`.
3. Recipe §2 still lists stride size and limp as "missing entirely", and audit D1/D7 as open. Both
   are stale after Slice A (`0eaf837`): `SnapMotion::stride_size`/`limp`, `Motion::stride`/`limp`,
   the field ramp and `limb_shift` limp are all present and tested.
4. Recipe §2 says `Unit::aim` is only the ants'/colony/Dragon target. `Unit::aim` is also the
   hill's size/entrances, the Giant's throw target and the Necromancer's spell point
   (`src/sim/unit.rs:93-97`), so "not radians; do not confuse" is right but the scope is short.
5. Audit §6 says the geometry hash is `5552caff8d28...`; not re-verified here, no claim either way.

## 5. Tests

All run in the foreground, raw output (no filter), on the shared tree.

- `cargo test --lib attack_pose`: 16 passed, 0 failed (11 of them the new attack-pose tests; the
  filter also matches stance, audio and specials tests by name).
- `cargo test --lib visuals::tests::layers`: 141 passed, 3 ignored, 0 failed (includes the existing
  `motion` suite and `kit_untouched`, which holds every untouched brush byte-identical at rest).
- `cargo test --lib sim::snapshot::tests`: 5 passed, 0 failed (includes the new
  `the_motion_row_publishes_attack_and_aim`).
- `cargo test --lib battle::field`: 22 passed, 1 ignored, 0 failed.
- `cargo test --lib golden_trajectory -- --nocapture`: 1 passed. Printed
  `golden trajectory digest 148fa57c4e25376f · 40 units · 1200 ticks · done=false · winner=None ·
  macos aarch64`, the recorded digest, unchanged.
- `cargo fmt --check`: clean.

## 6. Fail-on-old

Disabled the new transform by inserting `return None;` at the top of `layer_part` in
`src/visuals/attack_pose.rs`, then ran the rifle test.

- sha256 before: `0e2a8c50870161d967df06c006c61ed2aa3ca709d8551a6db54d1112c02594b8`
- Red output: `thread 'visuals::tests::layers::attack_pose::a_rifle_kicks_back_and_follows_the_aim'
  panicked at src/visuals/tests/attack_pose.rs:60:49: no rifle transform`, `test result: FAILED. 0
  passed; 1 failed`.
- Restored from a byte copy, then sha256 after:
  `0e2a8c50870161d967df06c006c61ed2aa3ca709d8551a6db54d1112c02594b8` (identical). The targeted
  suite was re-run green afterwards.

## 7. Changed files (`wc -l`)

| file | lines |
| --- | ---: |
| `src/sim/snapshot_motion.rs` | 127 |
| `src/sim/snapshot_rebuild.rs` | 194 |
| `src/sim/snapshot.rs` | 171 |
| `src/sim/snapshot_tests.rs` | 170 |
| `src/battle/field.rs` | 195 |
| `src/battle/field_bench.rs` | 173 |
| `src/visuals/motion.rs` | 189 |
| `src/visuals/motion_from.rs` (new) | 53 |
| `src/visuals/attack_pose.rs` (new) | 122 |
| `src/visuals/layer_rules.rs` | 40 |
| `src/visuals/tests/layers.rs` | 88 |
| `src/visuals/tests/attack_pose.rs` (new) | 170 |

Every changed or new source/test file is at or under 200 lines. No Cargo/vendor, existing
report/brief, HUD report or `crops/` file was touched. The full gate is left to the coordinator.
