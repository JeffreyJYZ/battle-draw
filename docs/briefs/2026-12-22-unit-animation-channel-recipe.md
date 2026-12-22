# Unit animation channel exact recipe (read-only)

Turn `docs/reports/2026-12-22-unit-animation-fidelity-audit.md` findings D1/D2/D3/D6/D7 into executable implementation recipes. Work in `/Users/jyz/dev/apps/battle-draw`, one tree, base `273a562` + uncommitted tree; do not modify code/tests/data/reports (write only `docs/reports/2026-12-22-unit-animation-channel-recipe.md`).

## Required findings

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges (never `sed`/`grep`): unit shader at `c3:22213` (`bean`, `beanFeet`, `beanFace`, `jab`, `recoil`, `swordSwing`, `moodMarks`, `eyeDart`, `weapon_lean`/held transform) and JS sim motion channel writers (`v_walk`, `v_pose`, `v_spring`, `v_more`, `v_extra`, `mood`). Quote exact formulas, constants, branch conditions, signs, ordering and which brushes use each.
- Inspect production sim fields/calculations in `src/sim/anim.rs`, `sim/motion.rs`, `sim/unit.rs`, `sim/attack_fire.rs`, `sim/attack.rs`, `sim/weapons?`, `sim/pose.rs`, `sim/snapshot_motion.rs`, `sim/snapshot_rebuild.rs` to determine what is already computed vs needs porting: stride size (`v_walk.y`), limp (`v_walk.z`), mood (`v_walk.w`), aim (`v_pose.x`), attack/jab (`v_pose.y`), weapon recoil phases, daze (`v_pose.z`). Trace exact existing fields and whether `stride`/`limp`/`aim`/`jab` values exist with different names.
- Inspect production visuals `src/visuals/{draw,motion,walk,desc,frame,legs,layer_rules,pose,giant*,dragon*}.rs` and `src/battle/field.rs`: exact missing seams, how layer tags (`weapon`, `arm`, `eye.pupil`, `brow`) are described in `assets/data/unit-geometry.json`/`desc.rs`, how to apply transforms per layer (weapon rotation/offset, arm angle, foot stride/limp, pupil offset, brow/eyelid), how to draw vector moodMarks. Determine if exact bundle curve can be implemented with existing `Frame`/layer transforms or needs new fields.
- Give 3 bounded implementation slices with exact files/functions/formulas/constants/tests/fail-on-old against current tree, <=200-line splits, ownership, golden/digest impact (publishing new snapshot fields may change determinism/golden; state expected):
  Slice A: walk channels (D1 stride size + D7 limp; publish from sim, consume feet/weapon bob).
  Slice B: attack/aim (D2 + D6: aim/attack channels, jab/recoil/swordSwing/weapon lean, pupil aim; scope precisely which weapons/brushes are affected and exact transform).
  Slice C: mood marks/face (D3/D8: moodMarks sweat/anger/stars, brows/squint, pupil pinprick; which channels exist).
- Flag factual errors/uncertain guesses in animation audit (don't rely on unverified claims). No code/build/gate/GUI; use `rg`/`fd`/`read`. Finish in one turn with exact citations.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
