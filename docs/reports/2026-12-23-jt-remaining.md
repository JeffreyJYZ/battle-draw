# Remaining Jt unit rotation terms (look spring, gait lean, stun tilt, spin, slipTilt, Bt, jolt, cough)

Branch `fix/jt-remaining`, cut from current main content after `snake-mood-marks` (`133e683`). One tree, no worktree. Bundle source `docs/research/assets/c3e6031.pretty.js` (28233 lines). Every bundle line below was re-read this session; prior reports were checked against the bundle, not trusted.

## 1. Bundle lines verified and factual corrections

| Line | What it actually says |
| --- | --- |
| `:25985` | `const ut = Object(w.e)(u, i, t.time);` where module 489 exports `e = R` (`:12474-12475`): `plague[i] > 0 && time - plagueAt[i] >= 4` (same as `plague::past_onset`). |
| `:26006-26015` | Look spring initialises NaNs to `vt`, then `Ge(this.look, this.lookV, i, this.look[i] + d.b(this.look[i], vt), 260, 26, z.frameDt)`. |
| `:26016-26028` | `bt = look`, `yt = cos(bt)`, `wt` starts from prior facing sign or `yt >= 0 ? 1 : -1`, overrides `yt > 0.2 -> 1`, `yt < -0.2 -> -1` (`Ke = 0.2` at `:25182`), AntHill forces `wt = 1`, sign change adds `5 * wt` to `swayV`, `kt = wt > 0 ? bt : PI - bt`, wrapped with `atan2(sin, cos)` and clamped to +-1.1. |
| `:26143-26158` | `Wt = z.strideSize`, `Kt = z.stridePhase`, `Xt = (gait.heavy ?? 0) * min(1, Wt)`, `Ut = (Kt % PI) / PI`, `Jt = (sin(Kt)*(0.07+0.09*Xt)*Wt + min(0.12, 0.05*Wt) + 0.08*Xt) * wt`. `gait.heavy: 1` exists only on Dragon (`:1504`) and Giant (`:21413`). |
| `:26169-26176` | Daze wobble (already ported), stun tilt `if (B[i] > 0) { t = u.vx[i]*wt; Jt += clamp(t/300, -0.45, 0.45)*wt }`, throw spin `Mt > 0 && (Jt += spin*(V - thrownAt))`, `Jt += zd.slipTilt * wt`, `Jt += Bt`. |
| `:26092-26104` | `Bt` for Rat/Ant/Piranha: `t = wt > 0 ? d.b(0, bt) : d.b(PI, bt)`, `e = min(1, speed/runSpeed*3)`, `Bt = clamp(t, -1.75, 1.75)*e`; Ant and Piranha smooth `tilt += (Bt - tilt)*min(1, 8*frameDt)` then `Bt = tilt`; Rat uses `Bt` directly. |
| `:23884-23922`, `:24185` | Ice slip input `t = vx - goalX`, `e = vy - goalY`, `R = clamp(hypot(t,e)/(0.8*walkSpeed),0,1)`, `L = clamp((t*cos(heading)+e*sin(heading))/walkSpeed,-1,1)` under ice, non-prop, non-aquatic, non-hopper, `(iceGrip ?? 0.2) < 0.5`, `z <= 0`, live ice; `slips += (R - slips)*min(1,8*frameDt)`; `staggers` smooths `H = clamp((I-8)/(0.6*walkSpeed),0,1)` while stunned on ground; `slipTilt = 0.35 * -L * N`; stride target also takes `max(..., 0.9*slip, 0.9*staggers)`. |
| `:26178-26199` | Hit trigger `hitAt > seenHit`, `joltV += hitDx*hitPow*9`, `squashV -= 6*hitPow`, `swayV -= hitDx*hitPow*9*1.5`; `Ge(jolt,joltV,0,260,13,dt)`, `Ge(squashA,squashV,0,320,12,dt)`, `swayV -= 0.045*(vx-lastVx)`, `Ge(sway,swayV,sin(2*Kt)*Wt*0.12,90,6,dt)`, sway clamp +-0.9, `Jt += jolt`, AntHill `Jt = 0`. |
| `:26201-26204` | Cough `$t = ut && coughAt > 0 ? (V - coughAt) / w.a : Infinity`, `w.a = 0.8` (`:12460`), `te = $t < 1 ? Ie($t) : 0`, `Jt += (0.12*sin(PI*$t) + 0.32*te) * wt`; `Ie` at `:25137-25146` with pulses `[0.05,0.36,0.62]`, width `0.18`, 0.03 rise, 0.15 fall, and `(1 - 0.3*t)`. |
| `:11012-11015` | `T` stamps `hitAt = time`, `hitPow = min(1, (M/maxHp)*2.5)`, `hitDx = x/A` from the explicit blast origin, else attacker, else self. |
| `:11340-11347`, `:11357`, `:21456-21457` | Toss `d = (vz + h + sqrt(vz^2 + 2*g*z))/g`, `spin = 2*m*PI/max(0.2,d)` with `m = |dirX|>0.2 ? sign(dirX) : rng.next()<0.5 ? -1 : 1`, `thrownAt = time`; landing zeroes `spin`; Giant hurl `spin = 2*(d>=0?1:-1)*PI/l`, `thrownAt = time`. |
| `:26249`, `:22207` | `Y[he + 2] = Jt`, and the vertex shader turns the quad about `a_pos` (feet) by `a_angle`. |
| `:25988-25990` | Snake takes `writeSnake` and continues before the general `Jt` block, so general lean/spin does not apply to Snake. |

Factual corrections to the brief and prior records:

- The brief cites slip tilt springs at `:26070-26104`; those lines are `Ct`/`Gt` body-size coefficients (`:26070-26091`) and `Bt` look tilt (`:26092-26104`). Slip/stagger springs and `slipTilt` are `:23884-23922`, `:24185`, and the add is `:26175`.
- The brief's "`Wt` meaning, likely stride or state factor": `Wt = z.strideSize` (`:26143`), already published by the port as `anim.stride_size`; it is not a state factor.
- AntHill zero (`:26200`) is unreachable through the unit path: `Snapshot::rebuild` skips `u.is_prop()` into `Snapshot::hills` (`src/sim/snapshot_rebuild.rs:24-41`), and `step::step` returns for props before `anim::step_march` (`src/sim/step.rs:57-60`). Still implemented in `anim_fx` and tested.
- Prior animation report `docs/reports/2026-12-22-unit-animation-walk-fix-main.md` said the bundle's `9 * slip`/`9 * stagger` stride terms had no port spring; now `anim_fx` carries them and `anim_gait` reads them.
- Old production `damage.rs` computed hit power as `dmg/maxHp` without the bundle's `* 2.5` and had no `hitDx` storage; `fire.rs` stamped `hit_at` every burn tick though burn drain is not a `T` hit. Both corrected.
- Old production `sway.rs` targeted `sin(2*phase)*0.12*amp` with `amp = speed/walk`; the bundle target is `sin(2*Kt)*Wt*0.12`. Corrected.
- Production has one drawn angle `facing`, not the bundle's separate `face`, `heading`, `pheading`: `face` is the fallback target in the bundle for non-Ant shapes (`:26005`), while `heading`/`pheading` are movement headings. The port therefore uses `facing` as the look target and as the slip heading `cos/sin(heading)`. This is the one non-byte-exact input adaptation; it follows the port's documented one-angle representation (`src/sim/motion.rs:20-22`).
- `Mt` is `pz + (z - pz)*e` (`:26029`), not just `z`; the port has no `pz`/render interpolation and uses `u.z > 0` at snapshot time. `V` is `time + e*h.a` (`:25880`); the port uses `w.time`.
- `pushX`/`pushY` are not carried; `I` for stagger uses production velocity (which already carries direct knockback impulses).

## 2. Production changes and bounded skips

- `src/sim/anim_fx.rs` (new): `Fx` per-unit state (`look/look_v/wt/aim/tilt/slip/stagger/jolt/jolt_v/squash_a/squash_v/seen_hit/lean`, plus sim inputs `hit_pow/hit_dx/spin/thrown_at/goal_vel`) stored in `Anim::fx`, so it steps once per tick with the existing animation clock and does not touch positions, health or RNG outside the bundle's small-`dir_x` toss sign draw. `Env` carries `time`, live-ice-under-unit and plague past onset. Helpers `hit_stamp`, `arm_toss`, `arm_throw`, `spin_turn`, `aim_or`.
- `src/sim/anim_fx_step.rs` (new): full order: generation reset, look spring/`wt`/`aim`, `Bt`, slip/stagger, gait lean, stun tilt, hit impulse, 260/13 jolt, 320/12 squash, velocity kick, 90/6 sway to `sin(2Kt)*Wt*0.12` with +-0.9 clamp, jolt add, AntHill zero, cough curve.
- `src/sim/anim_fx_math.rs` (new): exact angle wrap `c`, `d.b`, `Ge` spring integrator (max 8 substeps of 1/120 s), `Ie` cough envelope.
- `src/sim/anim_fx_reset.rs` (new): generation reset (`pose` gen reset plus `restSprings`) and brush predicates (`Rat|Ant|SoldierAnt|Piranha`, smoothing for Ant/SoldierAnt/Piranha).
- `src/sim/anim.rs`: `Anim::fx`, `step_march_env` (gait, mood, windup, eat, sway phase advance, then `fx::step_unit`); `step_march` wraps neutral env. `src/sim/sway.rs`: split `advance_phase` and `integrate_sway`; target corrected to `sin(2*walk_phase)*stride_size*0.12`; `step_march` API kept for existing callers.
- `src/sim/anim_gait.rs`: stride target takes `max(..., 0.9*fx.slip, 0.9*fx.stagger)`.
- `src/sim/damage.rs`: uses `anim::fx::hit_stamp` with source = blast origin, else attacker, else target; `hit_pow = min(1, dmg/maxHp * 2.5)`, `hit_dx = dx/d`; removed duplicate inline sway kick so the one impulse runs in `fx`.
- `src/sim/fire.rs`: clears `hit_pow`/`hit_dx` on its `hit_at` stamp so burn drain produces no jolt.
- `src/sim/toss.rs`: `arm_toss` sets `spin`/`thrown_at` from the bundle denominator and sign draw; landing clears `spin`. `src/sim/giant_throw.rs`: `arm_throw` sets Giant hurl spin and `thrown_at`.
- `src/sim/motion.rs`: `motion::apply` stores `goal_vel` for slip; `src/sim/step_move.rs::brake` zeroes it; `src/sim/step.rs` calls `anim::step_march_env(..., Env::of(w, i))` and zeroes `goal_vel` on stunned/airborne early returns.
- `src/sim/snapshot_motion.rs`: `SnapMotion::lean` (non-daze Jt terms plus spin at `w.time`) and `squash_a`; `aim` docs now point at the spring. `src/sim/snapshot_motion_row.rs` (new): motion-row construction moved out of `snapshot_rebuild.rs` to keep the latter under 200 lines; `aim: fx.aim_or(facing)`, `lean` zeroed for Snake (`:25988`), spin included only while `u.z > 0`. `src/sim/snapshot.rs` declares the row module.
- `src/visuals/motion.rs` / `motion_part.rs` / `motion_from.rs`: `Motion::lean` and `Motion::squash_a`; `Motion::unit_turn() = lean + daze_turn()`; `meal()` moved to `motion_part.rs` to keep `motion.rs` under 200.
- `src/visuals/frame.rs`: `Frame::hit_squash(oe)` clamps `squash_a` to +-0.35 and applies width `1 - 0.6*oe`, height `1 + oe` about feet (identity at 0). `src/visuals/draw.rs`: `f.turn(m.unit_turn())` and `hit_squash(m.squash_a)`. `src/battle/field_bench.rs`: fixture fields added.
- `PARITY.md`: section 9 records the port; no row, status or bucket moved.
- Remaining pre-existing divergences not changed here: port single `facing` vs `face`/`heading`; no `pz`/sub-frame interpolation; sway is still published raw (`u.anim.sway`) rather than `sway*wt` (`:26405`); `pushX/pushY` absent; Snake general Jt suppressed to match the bundle's early continue; no dead-snake renderer and Snake eye lid remain as previously recorded.

## 3. Tests

New deterministic tests, all driving the production functions:

- `src/sim/anim_fx_look_tests.rs`: look spring two-substep numeric response, settle, aim mirror/clamp, gait lean exact for light/Giant/Dragon/Boar/left, snapshot aim from spring and Snake zero lean.
- `src/sim/anim_fx_stun_tests.rs`: `wt` hysteresis and exact `5*wt` sway kick, AntHill `wt=1` and zero lean, stun tilt clamp/sign/gate.
- `src/sim/anim_fx_bt_tests.rs`: Rat direct vs Ant/Piranha 8/s tilt, PI mirror, clamp 1.75 via hysteresis, speed ramp, Soldier no Bt.
- `src/sim/anim_fx_tilt_tests.rs`: slip `0.35*-L*N` at full/half speed, off-ice and prop/aquatic/hopper/iceGrip gates, Cavalry slip, cough pulse literals, cough tilt curve/gates/mirror, plague 4 s onset, `motion::apply` goal velocity.
- `src/sim/anim_fx_hit_tests.rs`: `damage::apply` stamps `hitPow`/`hitDx` (including saturation and sign), hit impulse produces exact 260/13 jolt, 320/12 squash, 90/6 sway, no retrigger and decay; sway target and velocity kick.
- `src/sim/anim_fx_spin_tests.rs`: production `toss::toss` spin/thrownAt, denominator, sign branch with RNG draw, landing clear, `spin_turn`, Giant `arm_throw`, snapshot lean with spin, `squash_a`/lean row.
- `src/sim/anim_gait_tests.rs`: slip/stagger raise stride target.
- `src/visuals/tests/turn_lean.rs`: lean turns drawn unit, zero identity, hue preserved; hit squash changes extents, zero identity; `from_snap` maps lean/squash and `unit_turn` adds daze.

Foreground targeted runs, raw output (redirected only because output is large; summaries read back):

```
cargo test --lib anim::fx::            19 passed; 0 failed; 2001 filtered out
cargo test --lib sim::anim::gait_tests  7 passed; 0 failed; 2013 filtered out
cargo test --lib visuals::tests::layers 186 passed; 0 failed; 3 ignored; 1831 filtered out
cargo test --lib daze                  18 passed; 0 failed; 2002 filtered out
cargo test --lib draw                  155 passed; 0 failed; 3 ignored; 1862 filtered out
cargo test --lib battle::field         23 passed; 0 failed; 1 ignored; 1996 filtered out
cargo test --lib motion                32 passed; 0 failed; 1988 filtered out
cargo test --lib snapshot              21 passed; 0 failed; 1999 filtered out
cargo test --lib battle                394 passed; 0 failed; 7 ignored; 1619 filtered out
cargo test --lib determinism           2 passed; 0 failed; 2018 filtered out
cargo fmt --check                      clean, exit 0
cargo clippy --all-targets             zero warnings
```

No full gate or `scripts/gate.sh` was run.

## 4. Fail-on-old (sequential, own backup restored, sha256 before/after)

Every round changed one behaviour, ran one owning test, restored the saved bytes with `cp`, and re-hashed.

| # | File and reverted behaviour | sha256 before and after | red output |
| --- | --- | --- | --- |
| 1 | `src/sim/anim_fx_step.rs`: `LOOK_K` 260 -> 0 | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `look 0 want 0.044935767` at `anim_fx_look_tests.rs:35` |
| 2 | `src/sim/anim_fx_step.rs`: gait `0.08*xt` -> `0.09*xt` | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `giant 0.2736898` at `anim_fx_look_tests.rs:94` |
| 3 | `src/sim/anim_fx_step.rs`: stun `/300` -> `/3000` | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `assertion failed: (tilt(1.0, 300.0, 0.0) - want).abs() < 1e-6` at `anim_fx_stun_tests.rs:70` |
| 4 | `src/sim/anim_fx.rs`: arm toss spin -> 0 | `2f54cc0d30dbbe8afce8f5305403518c97ad796c7e52b41a6951f0dfed8dd9ac` both | `spin 0` at `anim_fx_spin_tests.rs:26` |
| 5 | `src/sim/anim_fx_step.rs`: slip `0.35*-l*slip` -> 0 | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `slip tilt 0` at `anim_fx_tilt_tests.rs:30` |
| 6 | `src/sim/anim_fx_step.rs`: `raw.clamp(-1.75,1.75)*e` -> `0*e` | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `rat 0` at `anim_fx_bt_tests.rs:26` |
| 7 | `src/sim/anim_fx_step.rs`: cough curve -> 0 | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `cough 0` at `anim_fx_tilt_tests.rs:80` |
| 8 | `src/sim/anim_fx_step.rs`: jolt impulse *9 -> 0 | `edfb01f2815340aabc0e5e15ef708c7b8d490a79da7af326f1405151c1689862` both | `jolt 0` at `anim_fx_hit_tests.rs:65` |
| 9 | `src/visuals/draw.rs`: `turn(m.unit_turn())` -> `turn(m.daze_turn())` | `6aa5ae73ba6b3dd4e5ade555fa7b25b876249acbf9794c560bc2997d937093ed` both | `lean moved no part` at `visuals/tests/turn_lean.rs:29` |
| 10 | `src/visuals/draw.rs`: drop `hit_squash(m.squash_a)` | `6aa5ae73ba6b3dd4e5ade555fa7b25b876249acbf9794c560bc2997d937093ed` both | `hit squash moved no part` at `visuals/tests/turn_lean.rs:55` |

Round 4 was re-run after the module move (`anim_fx` nested as `anim::fx`); the hash quoted is the final restored file. Full panic outputs also carried `test result: FAILED. 0 passed; 1 failed`.

## 5. Golden, determinism and line counts

`determinism` passes both tests including `golden_trajectory_is_the_same_on_every_platform`; the digest is unchanged at `0xee3634710035aa4f`. No golden file was edited or re-recorded: the new state is render-only and the toss RNG branch was not hit by the golden drawing.

`wc -l` after the final edits (changed or new files):

```
194 src/sim/anim_fx.rs
182 src/sim/anim_fx_step.rs
 59 src/sim/anim_fx_math.rs
 44 src/sim/anim_fx_reset.rs
191 src/sim/anim.rs
 86 src/sim/anim_gait.rs
117 src/sim/anim_gait_tests.rs
126 src/sim/sway.rs
197 src/sim/damage.rs
162 src/sim/fire.rs
198 src/sim/toss.rs
200 src/sim/giant_throw.rs
172 src/sim/snapshot_motion.rs
 63 src/sim/snapshot_motion_row.rs
162 src/sim/snapshot_rebuild.rs
195 src/sim/snapshot.rs
200 src/sim/mod.rs
315 src/sim/step.rs
564 src/sim/step_move.rs
190 src/sim/motion.rs
198 src/visuals/motion.rs
 66 src/visuals/motion_part.rs
 88 src/visuals/motion_from.rs
189 src/visuals/frame.rs
191 src/visuals/draw.rs
179 src/battle/field_bench.rs
144 src/sim/anim_fx_look_tests.rs
 75 src/sim/anim_fx_stun_tests.rs
107 src/sim/anim_fx_bt_tests.rs
137 src/sim/anim_fx_tilt_tests.rs
126 src/sim/anim_fx_hit_tests.rs
111 src/sim/anim_fx_spin_tests.rs
 76 src/visuals/tests/turn_lean.rs
114 src/visuals/tests/layers.rs
315 PARITY.md
```

All new files are at or under 200 lines. `src/sim/step.rs` (was 312) and `src/sim/step_move.rs` (was 563) are pre-existing over-cap files and received only the minimal env and goal-zero edits; `giant_throw.rs` is exactly 200 after removing one blank line. `PARITY.md` is the record.

## 6. Changed files

Modified: `PARITY.md`, `src/battle/field_bench.rs`, `src/sim/anim.rs`, `src/sim/anim_gait.rs`, `src/sim/anim_gait_tests.rs`, `src/sim/damage.rs`, `src/sim/fire.rs`, `src/sim/giant_throw.rs`, `src/sim/motion.rs`, `src/sim/snapshot.rs`, `src/sim/snapshot_motion.rs`, `src/sim/snapshot_rebuild.rs`, `src/sim/step.rs`, `src/sim/step_move.rs`, `src/sim/sway.rs`, `src/sim/toss.rs`, `src/visuals/draw.rs`, `src/visuals/frame.rs`, `src/visuals/motion.rs`, `src/visuals/motion_from.rs`, `src/visuals/motion_part.rs`, `src/visuals/tests/layers.rs`.
New: `src/sim/anim_fx.rs`, `src/sim/anim_fx_step.rs`, `src/sim/anim_fx_math.rs`, `src/sim/anim_fx_reset.rs`, `src/sim/anim_fx_look_tests.rs`, `src/sim/anim_fx_stun_tests.rs`, `src/sim/anim_fx_bt_tests.rs`, `src/sim/anim_fx_tilt_tests.rs`, `src/sim/anim_fx_hit_tests.rs`, `src/sim/anim_fx_spin_tests.rs`, `src/sim/snapshot_motion_row.rs`, `src/visuals/tests/turn_lean.rs`, this report.

Pre-existing and untouched: modified `docs/reports/2026-12-14-hud-pass.md`, untracked `crops/`, and the brief `docs/briefs/2026-12-23-jt-remaining.md` (all present before this lane).

Process note: one attempted `sed -n` source read was blocked by the shell guard; no file was changed by it and every later edit used the edit/write tools or `sd` with backup restoration. The auto penalty for that banned command is accepted.

## 7. Remaining blockers / full gate

No bounded Jt term remains unported. The remaining exactness gaps are representation gaps recorded above: the port's single `facing` angle stands in for the bundle's `face`/`heading`/`pheading`, the render clock has no sub-frame `e`/`pz` interpolation, and `pushX/pushY` are not separate fields (direct knockback velocity is used). The full gate (`scripts/gate.sh`) is left to the coordinator as instructed.
