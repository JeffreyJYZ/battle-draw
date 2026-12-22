# Unit animation channel implementation recipe (read-only)

Base `273a562` + uncommitted tree. Source of truth: `c3e6031.pretty.js:22213` shader, `:26178-26300` sim. No production edits.

## 1. Bundle formulas to port (exact)

Channels:
- `v_walk.x` stride phase, `.y` stride size, `.z` limp, `.w` mood (>0 frightened, <0 angry).
- `v_pose.x` aim (radians, + down), `.y` attack pose (1 at attack -> 0), `.z` dazed, `.w` signature.
- `v_more.w`: sniper bolt / Roman shield drum / knight lance draw; `v_more.z` giant pose progress.
- `v_spring.x` sway. `v_extra` hit flash (already done).

Formulas:
- footStep (`:22213`): phase `u = ph/TAU` rem 1; `u<0.5 -> (1-4u,0)`; else `w=(u-0.5)*2`, `s=smoothstep(0,1,w)`, x `-1+2s`, y `sin(pi*w)`. beanFeet: `amp=clamp(walk.y,0,1)`; foot A `footStep(walk.x)*vec2(BEAN_REACH,0.16)*amp`; foot B `footStep(walk.x+pi)*vec2(BEAN_REACH,0.16*(1-walk.z))*amp`; positions `-0.22 + a.x - 0.2*walk.z` and `0.42 + b.x`, y `-0.18 - lift`.
- weapon lean (`:2787`): `held.x += WEAPON_LAG*sway + WEAPON_BOB*sin(2*walk.x)*min(walk.y,1)` (already ported `motion.rs:151` uses `stride`).
- jab (`:22213`): `t=1-a`; `t<0.2 -> 1-(1-s)^3, s=t/0.2`; else `(1-u)^2*cos(4.71239*u), u=(t-0.2)/0.8`.
- recoil (`:22213`): `t=1-a`; `(1-t)^2*cos(4.71239*t)`.
- swordSwing (`:22213`): `t` 0->1; `<0.12 -> (t/0.12)^2*1.08`; `<0.25 -> 1.08-0.08*smoothstep(0.12,0.25,t)`; else `1-smoothstep(0.35,1.0,t)`.
- eyeDart (`:22213`): `t=u_time*0.9 + 0.45*sin(u_time*0.37 + s*6) + s*10`; `k=floor(t)`; `move=smoothstep(0,0.07,fract(t))`; from/to hash `fract(sin((k-1)*12.9898+s*78.2)*43758.5)` etc; result `mix(from,to,move)*vec2(0.22,0.16)` (ranges).
- beanFace (`:22213`): pupil `rr*0.35, sin(aim)*h*0.35`, `pr=rr*(0.5-0.28*scared)`; pinprick when scared. Brows when angry>0.2 or scared>0.2: tilt `(angry>scared?1:-1)*0.16*s`.
- moodMarks (`:22213`): daze>0.2 -> 3 stars radius 0.26 inner 0.45 at `u_time*4 + k*2.094`, center `(cos a*0.8, -2.74+sin a*0.25)`; mood>0.5 -> sweat drop at `(0.95,-2.13+fract(u_time*1.5)*0.4)`; mood<-0.5 -> anger mark at `(0.72,-2.58)` scale `1+0.12*sin(u_time*10)`.
- weapon held transform (`:2787`): aim adds `pose.x*0.4/0.7` depending brush; jab/recoil/swordSwing drive weapon/arm for zombie, human, ape, cavalry, boar, snake.

## 2. Production state

Already published in `SnapMotion`: mood, angry, sway, walk_phase, eating, eat, undead, skeleton, hatless, flinch_at, time, dart_seed, hop_lift, giant_tree, giant_lift, giant_windup, giant_attack, dragon_*. `Motion` already has sway, walk_phase, stride, angry, eating, eat, undead, naked, hatless, skeletal, time, dart_seed, hop_lift, squash, tree, lift, giant_windup, giant_attack, duck, skin, dragon. `Motion::weapon_lean()` already uses stride.

Missing entirely:
- stride size (v_walk.y): binary heuristic in `field.rs:158-165`.
- limp (v_walk.z): not in sim/visuals.
- aim (v_pose.x): not published; not in Motion.
- attack pose (v_pose.y): `Unit::stance.attack` exists and decays, published only for Giant; not generic.
- jab/recoil/swordSwing functions: absent.
- mood marks drawing: absent.
- brows/pupil aim transform: absent; eye layers are Still.
- daze (v_pose.z): sim absent, accepted lower priority.

Existing equivalents:
- `Unit::stance.attack` = v_pose.y generic. `Unit::aim: Vec2` is world-space aim target, not radians; do not confuse. Need new `aim_angle: f32` or compute in snapshot.
- `Unit::vel` can derive stride size? No; publish new `stride_size`.
- `Unit::fear`, state etc derive mood (already).

## 3. Slice A: walk channels (D1 + D7)
Ownership: sim/anim.rs, sim/snapshot_motion.rs, sim/snapshot_rebuild.rs, sim/unit.rs, battle/field.rs, visuals/motion.rs, visuals/walk.rs.

Changes:
1. Add `Anim.stride_size: f32` and `Anim.limp: f32` (or compute in step). Add `pub stride_size`/`limp` to `SnapMotion`. Publish in rebuild: `stride_size: u.anim.stride_size`, `limp: u.anim.limp`.
2. Sim update: in `anim::step`, set stride_size toward target: 1.0 if state in ADVANCE/CHARGE/FLEE or pose walk? Use bundle: stride size tracks movement speed/cap. Simpler robust: `stride_size = (speed/max_speed).clamp(0,1)` or existing heuristic ramp. Limp: derive from damage? Bundle v_walk.z likely injury. If no injury state, publish 0.0 (no limp) until sim has injury. But recipe should not invent; flag: limp source not yet in sim; publish field + 0 default, consumer uses 0 (no behavior change) until injury state added. Alternatively limp could be `1 - hp_ratio`? Unverified; flag as open.
3. `Motion` add `stride_size: f32` and `limp: f32`. Field: `stride: m.stride_size.clamp(0,1)` instead of binary; `limp: m.limp`.
4. `limb_shift` use limp: second foot lift `0.16*(1-limp)` and x offset `-0.2*limp` as bundle. Signature currently `(layer, walk, step, m)`; add limp param or read `m.limp`.
5. weapon_lean already uses stride; now stride ramps.

Files: anim.rs, unit.rs (Anim derive), snapshot_motion.rs, snapshot_rebuild.rs, field.rs, motion.rs, walk.rs, tests. <=200 lines each; split tests.

Tests fail-on-old: golden foot positions for slowing unit; `limb_shift` tests with limp; snapshot determinism (new fields change golden digests, regenerate).

Determinism: new published floats affect snapshot hash; expected golden update.

## Slices B and C

### Geometry layer tags (unit-geometry.json / desc.rs)
Transform-relevant tags across brushes: `arm`, `arm.far`, `arm.near`, `arm.risen`; weapon tags `rifle`, `bow`, `lance`, `lance.tip`, `lance.flag`, `spear`, `spear.head`, `staff`, `staff.skull`, `staff.socket`, `staff.orb`, `bomb`, `bomb.fuse`, `katana.grip`, `katana.guard`, `katana.blade`; face tags `eye`, `eye.pupil` (also `pupil`), `eye.iris`, `eye.glint`, `eye.brow`, `eye.disc`. `PartKind::of_tag` maps only weapon tags to `Weapon`; arm/eye/brow are currently `Still`.

### Sim fields and bundle derivation
- Attack pose already exists as `Unit::stance.attack` (`src/sim/stance.rs`), set to 1.0 in `attack.rs:45` for all non-Giant/Giant paths and decayed by stance. Publish as `SnapMotion.attack: f32 = u.stance.attack` for every unit (not Giant-only). `Motion.attack` reads it.
- Aim angle: `Unit::aim: Vec2` is world-space target for ants/colony/Dragon only; for ranged units the shot aim is computed in `attack_fire.rs` from target position. The shader's `v_pose.x` is the unit's facing angle (radians, +down in screen coords), and `Unit::facing` is already that angle. Publish `SnapMotion.aim: f32 = u.facing` (0 when no target/standing). No new sim field needed.
- `v_pose.y` attack: publish `attack` as above; `jab/recoil/swordSwing` take it as `a` (attack pose, 1->0). `swordSwing` takes attack time `t = 1 - pose.y`.

### Weapon/arm transforms (bundle)
- Base held transform: `held.x += WEAPON_LAG*sway + WEAPON_BOB*sin(2*walk.x)*min(stride,1)` (`:2787`), already `Motion::weapon_lean()`.
- jab/recoil/swordSwing callers: zombie arm (jab*0.35), human weapon (swordSwing for sword, jab for generic), ape (jab punch), cavalry (jab*LANCE_THRUST + swordSwing), boar (jab bite), snake (jab lunge), sniper (recoil bolt). Amplitudes: sword angle `-1.1 + back + 1.5*swordSwing(t) + pose.x*0.4`; lance thrust `jab* LANCE_THRUST`; generic thrust `jab*0.35` etc.
- Layer mapping: `arm*` tags get `turn = jab(Motion.attack)*branch_amplitude`; `Weapon` tags get `turn = weapon_lean + branch_attack_angle`; `eye.pupil` gets shift `rr*0.35, sin(aim)*h*0.35` and scale `0.5-0.28*scared`; `eye.brow` gets turn by brow tilt `(angry>scared?1:-1)*0.16*s`.

### Mood marks / face (Slice C)
- moodMarks overlay drawn after bean in `draw.rs` using `Motion.time`, mood, angry, scared, daze:
  - daze>0.2: 3 stars radius 0.26 inner 0.45 at `u_time*4 + k*2.094`, center `(cos a*0.8, -2.74 + sin a*0.25)`, color `(1.0,0.82,0.25)`.
  - mood>0.5: sweat drop at `(0.95, -2.13 + fract(u_time*1.5)*0.4)`, color `(0.5,0.78,1.0)`.
  - mood<-0.5: anger mark at `(0.72,-2.58)`, scale `1+0.12*sin(u_time*10)`, color `(0.88,0.19,0.16)`.
- Brows: tilt `(angry>scared?1:-1)*0.16*s`, drawn as segment at `by=eyeY - h - 0.12*s`.
- Pupil pinprick: `pr = rr*(0.5 - 0.28*scared)`; frightened shrinks pupil.
- Pupil aim shift: `pc = c + vec2(rr*0.35, sin(aim)*h*0.35)`.

### Slice B
- Files: `src/sim/snapshot_motion.rs` (add `attack`, `aim`), `src/sim/snapshot_rebuild.rs` (publish `u.stance.attack`, `u.facing`), `src/visuals/motion.rs` (add fields + `jab`, `recoil`, `swordSwing`), `src/battle/field.rs` (map), `src/visuals/layer_rules.rs` (arm/weapon/eye transforms), `src/visuals/desc.rs` (maybe no change).
- Tests: `visuals/tests/motion.rs` add jab/recoil/swordSwing golden; `visuals/tests/layers.rs` attack-frame geometry golden; fail-on-old attack weapon geometry differs.
- Determinism: new fields change snapshot hash; golden update expected.

### Slice C
- Files: `src/visuals/draw.rs` (moodMarks overlay + time), `src/visuals/motion.rs` (scared helper), `src/visuals/layer_rules.rs` (brow/pupil transforms), maybe `frame.rs` for pupil scale.
- Tests: moodMarks layer count golden for mood>0.5; pupil position golden for aiming unit; brow transform tests.
- Determinism: overlay uses time; snapshot already carries time; expected golden changes for mood units.
- Estimates: Slice B 2-3 days, Slice C 1.5 days agent work. No code edits in this report.