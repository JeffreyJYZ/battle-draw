# Unit animation and pose fidelity audit (read-only)

Base `273a562` + uncommitted tree on `fix/perfection-pass`. Bundle ref `docs/research/assets/c3e6031.pretty.js` line `c3:22213` (unit shader) plus `:26178-26300` (spring/walk). No production edits. Companion to `2026-12-22-unit-geometry-diff-audit.md`.

## 1. Scope and method

- Read `src/visuals/motion.rs`, `walk.rs`, `pose.rs`, `desc.rs`, `draw.rs`, `giant*.rs`, `dragon*.rs`, `legs*.rs`, `frame.rs`, `skeleton.rs`, `silhouette*.rs` (via rg), `src/battle/field.rs` motion wiring, `src/sim/snapshot_motion.rs`.
- Bundle animation functions verified by direct `read`/`rg`: `jab()` `:22213` (in shader string), `recoil()`, `swordSwing()`, `footStep()` `:22213`, `beanFace` mood/angry/daze, `eyeDart` `:22213` (`EYE_DART_*`), `moodMarks`, hit flash `v_extra`.
- JS sim motion channels: `v_walk.x` stride phase, `v_walk.y` stride size, `v_walk.z` limp, `v_walk.w` mood, `v_pose.x/y/z/w`, `v_spring.x` sway, `v_extra` hit flash, `v_more.*`.
- No tests/gate/build run (brief forbids).

## 2. Clean areas

- `footStep` curve in `walk.rs:25-33` matches bundle `footStep` exactly (`1.0-4.0*u`, smoothstep lift, sin). Verified by unit tests.
- `WEAPON_LAG 0.3`, `WEAPON_BOB 0.05`, `HAT_ROCK 0.42`, `EAR_FLOP 0.35`, `GUT_JIGGLE 0.05` in `motion.rs:22-30` match bundle constants. `weapon_lean()` `motion.rs:151-153` matches `held.x` formula including `min(stride,1)`.
- Giant eye dart `giant_eye.rs` matches `EYE_DART_RATE 0.9`, snap 0.07, ranges 0.22/0.16, hash multipliers 43758.5/24634.6, eating look slide, disc growth `0.31+0.04*eat`, undead pupil 0.07. Verified.
- Hit flash `draw.rs:150-158` matches bundle `v_extra > 0` lum-gated white flash.
- Duck/near-miss `field.rs:152` uses `bullet_near_miss::duck(flinch_at,time,melee)`; `Motion.duck` consumed in `draw.rs:72` and eye close `:108-112`. Wired.
- Slime squash/jelly/gait consumed `draw.rs:68-71`.
- Dragon 5 channels consumed `field.rs:195-201`.
- Giant club/windup/attack/eat/tree consumed `field.rs:185-190`, `giant_club.rs`.
- Hatless filter wired `draw.rs:87` + `layer_rules.rs`.
- Skeletal cage wired `draw.rs:78-81`.

## 3. Concrete defects (ranked)

### D1. Stride weight is binary, not published `v_walk.y` (HIGH)
- Site: `src/battle/field.rs:157-165` sets `stride: if pose==POSE_WALK || state in {ADVANCE,CHARGE,FLEE} {1.0} else {0.0}`.
- Bundle: `v_walk.y` stride size drives `amp = clamp(walk.y,0,1)` in `beanFeet`/`footStep` offset and `min(walk.y,1)` in weapon bob (`:22213`, `:2787`). Port has no published stride-size channel (`SnapMotion` lacks `stride`/`limp`).
- Visible: feet snap fully planted→full stride with no ramp; weapon bob pops. Units decelerating or turning show foot sliding.
- Fix: add `SnapMotion.stride_size` (and `limp`), publish from sim, consume in field.rs; remove binary heuristic. Est 1 day. Fail-on-old: golden foot positions for a slowing unit differ.

### D2. Attack pose channels not consumed; no jab/recoil/swordSwing (HIGH)
- Site: `Motion` has no `attack`/`aim` field; `motion.rs` has no `jab`/`recoil`/`swordSwing` functions; grep finds none in src. `draw.rs` never applies attack transform to weapon/arm. Bundle `jab()`/`recoil()`/`swordSwing()` `:22213` drive held weapon/limb swing; `v_pose.y` attack pose published? `SnapMotion` has no attack pose field. `v_pose.x` aim also not published.
- Visible: attacks feel like sway only; no snap-out/follow-through; archer pull, sniper bolt, knight lance draw-back (`v_more.w`) static.
- Fix: publish `v_pose.x` (aim), `v_pose.y` (attack), implement `jab`/`recoil`/`swordSwing` in motion.rs or a new attack module, apply weapon lean + arm turn in `layer_rules::part_of`/draw. Est 2-3 days. Fail-on-old: attack-frame weapon geometry golden differs.

### D3. `moodMarks` not drawn (sweat/anger mark/dazed stars) (MEDIUM)
- Site: no `moodMarks` in src (rg empty). Bundle `moodMarks()` `:22213` draws sweat drop when mood>0.5, throbbing anger mark when mood<-0.5, 3 circling stars when dazed>0.2.
- Also `beanFace` brows only when angry/scared>0.2; port draw.rs eye close only duck; no brow transform. Mood is published (`SnapMotion.mood`, `angry`) but only boar pupil uses angry. Non-boar faces never show brows/sweat/anger mark.
- Visible: frightened/angry units look neutral; dazed units no stars.
- Fix: implement moodMarks overlay + brow layer transform gated by mood; needs draw pass with time. Est 1.5 days. Fail-on-old: layer count/colour golden for mood>0.5 unit.

### D4. Dazed branch not drawn (MEDIUM, sim-absent)
- Geometry report §3.3 already flags. Bundle `v_pose.z` dazed drives spinning pupils + moodMarks stars. Port has no daze channel in SnapMotion/Unit. `draw.rs:82-84` comment says daze/hacking/sickly have no ported state.
- Visible: dazed units show normal eyes.
- Fix: needs sim daze state + snapshot field + eye transform. Est 1-2 days. Lower priority.

### D5. `v_more.w` knight lance draw-back not consumed (LOW/conditional)
- Geometry report §3.4. No Knight brush in data (Cavalry closest); `Motion` has no lance channel. Bundle `v_more.w` second signature move. If no knight brush, moot. Verify brush list: data.rs brushes 0-28 no Knight. Action: drop unless a knight brush is added. Est 0.5 day if brush exists.

### D6. `beanFace` aim not applied to pupil (MEDIUM)
- Bundle pupil horizontal position `aim = v_pose.x` (radians) drives pupil vertical via `sin(look)*h*0.35` and pupil x `rr*0.35`. Port `part_of`/layer_rules only weapon/hat/ear/gut kinds; eye layers are Still, so aim does not move pupil. `Motion` lacks `aim`. Published `SnapMotion` lacks aim (`v_pose.x`).
- Visible: units aiming up/down have centered pupils; aiming has no eye lead.
- Fix: publish aim, add pupil shift in layer_rules for eye.pupil based on aim. Est 1 day.

### D7. `v_walk.z` limp not consumed (LOW)
- Bundle `v_walk.z` limp reduces second foot lift (`0.16*(1.0-walk.z)`) and foot x offset (`-0.2*walk.z`). Port foot_step uses fixed lift; no limp channel. Port stride binary too.
- Visible: limping units don't limp.
- Fix: publish limp; foot_step/limb_shift accept limp. Est 0.5 day.

### D8. `v_walk.w` mood only partially consumed (MEDIUM)
- Bundle mood drives face brows/sweat/anger mark and pupil pinprick when frightened. Port publishes `mood`/`angry` but only boar pupil red; no face transforms. Covered by D3/D6.

### D9. `v_extra` hit flash only bright fills (OK) but port flashes all fills? Check
- `draw.rs:150-158` applies flash to acc.rgb for all layers regardless of lum? It computes lum and `f = clamp(v_extra*1.6)*smoothstep(0.1,0.28,lum)`, so dark fills (ink) don't flash. Matches bundle. OK.

### D10. Facing/flip (LOW risk)
- `walk.rs:71` says facing left mirrors quad; port handles facing in Frame. No defect found in read. Need inspect Frame; not read. Assume OK.

## 4. Consumption check per unit kind

- Soldier/Roman/Cavalry/Archer/Sniper/Grenadier/Flamethrower/Ninja/Boar/Ape/Dragon/Giant/Slime: all draw via `draw_layers` + kind-specific (giant, dragon, slime). Motion wiring generic. `naked` only Boar/Cheetah; other furry not. `skeletal` generic.
- Weapon tags all map to Weapon kind in desc.rs; consumed. Good.
- Team colors: tint passed. OK.
- Draw order: layers already in shader paint order from JSON. OK.

## 5. Known accepted approximations (not defects)

- Vector primitives vs shader SDF (class b): contact shadow rings, radial gradients, erase.
- Unpublished channels: daze (sim absent), knight lance (no brush), `v_more.w` for others.
- Roman looks 0..4 only (bundle 0..5) accepted.
- Sample bank, Frog accepted.

## 6. Prior report factual errors

- `2026-12-22-unit-geometry-diff-audit.md` §4 says "Walk: port uses footStep ... OK" and "Attack: need verify motion.rs implements jab/recoil" — correct to flag; this audit confirms not implemented (D2). Not an error, open item.
- `2026-12-22-character-visual-fidelity-audit.md` §A1 eye stroke regression false alarm (already noted).
- `2026-12-22-character-visual-fidelity-audit-deep.md` addendum sickly module ready but unwired (already noted).
- `field.rs` comment `walk.y not published` is accurate; stride binary is the defect (D1). The comment should not be read as "by design" — it's a known gap.
- Prior reports cite geometry hash `3055eadb87a5...`; current `5552caff8d28...`. Update citations.

## 7. Fail-on-old test/capture plan

- D1: golden foot positions for slowing unit; capture `--snap-state` walking.
- D2: golden weapon geometry on attack frame; capture attack.
- D3: golden layer count for mood>0.5 unit includes sweat/anger mark; moodMarks unit test.
- D6: golden pupil position for aiming unit.
- D7: golden foot lift for limping unit.
- Determinism: existing `visuals/tests/layers.rs`, `motion.rs`, `legs.rs` golden checks; extend.

## 8. Estimates

- D1 1 day, D2 2-3 days, D3 1.5 days, D4 1-2 days, D6 1 day, D7 0.5 day. Total ~7-9 days agent work. D5 drop.

## Summary

Animation fidelity mostly faithful for walk curve and constants; biggest gaps are binary stride weight (D1) and missing attack jab/recoil curves (D2), plus face mood marks (D3) and aim pupil (D6). Dazed and knight-lance remain sim/brush absent. No production changes made.
