# Unit animation Slice B: attack and aim pose channels

Implement the attack/aim animation slice from `docs/reports/2026-12-22-unit-animation-channel-recipe.md` (Slices B) and `docs/reports/2026-12-22-unit-animation-fidelity-audit.md` on the current branch/tree (base + uncommitted fixes; do not revert/touch unrelated files). User says characters look wrong compared to real game; attacks currently have no jab/recoil/swordSwing and pupil aim is missing.

## Verify exact bundle and production first

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges (`c3:22213` shader: `beanFace` pupil `aim`, `bean` weapon/arm branches, `jab`, `recoil`, `swordSwing`, `held.x`/`weapon_lean`, aim sign/range; sim motion channel writers around `:26178-26300`). Verify what `v_pose.x` actually means (recipe says facing angle, but earlier reports say aim radians; confirm exact bundle sim writer and shader use, do not guess). Read production `src/sim/stance.rs`, `attack.rs`, `attack_fire.rs`, `snapshot_motion.rs`, `snapshot_rebuild.rs`, `src/battle/field.rs`, `src/visuals/{motion,desc,layer_rules,draw,frame}.rs`, `assets/data/unit-geometry.json` tags. Flag factual errors in recipes/reports.
- Determine exact minimal field publication (`SnapMotion` attack from `Unit::stance.attack`; aim channel from exact production/bundle value), exact bundle formulas for jab/recoil/swordSwing and per-brush amplitudes/targets (weapon, arm, zombie, cavalry lance + sword, boar bite, snake lunge, sniper recoil, ape punch, archer/bow pull, sword, etc.), exact layer/tag mapping (`Weapon` vs `arm*` vs `eye.pupil`), and how layer transforms work in production (`Frame`/draw/`layer_rules`). Do not invent transforms for brushes whose bundle formula cannot be verified; report exact blocker if ambiguous.

## Required production change

- Publish verified generic attack and aim values in `SnapMotion`/rebuild (no new sim state unless proven needed), map into `Motion`, implement exact bundle curve helpers (`jab`, `recoil`, `swordSwing`, weapon lean composition) in a new <=200 module or existing file with <=200 cap; apply transforms in draw/layer_rules exactly per brush/tag. Pupil aim shift/scale if exact and reachable. Keep all other visuals and sim behavior unchanged.
- Keep every changed/new source/test file <=200 lines; avoid unrelated mod reorder; do not touch animation Slice A/C files beyond shared `motion/field/layer_rules/draw` needed here (coordinate: Slice A is separate lane; do not change stride/limp), Cargo/vendor, existing reports/briefs, HUD report, crops.
- Golden/determinism: new snapshot fields change digest; run foreground `cargo test --lib determinism`, re-record only dated/measured; fix real test changes honestly. No full gate/background/commits/pushes.

## Proof

- Deterministic unit tests in <=200 module: jab/recoil/swordSwing values at key t samples match bundle formulas; attack pose changes weapon/arm geometry/turn vs rest; aim/pupil changes geometry only when verified channel non-default; controls unchanged; per-brush coverage for any transform applied. Execute fail-on-old: temporarily disable attack transform/fields, targeted test red exact output, restore production byte-identically sha256 before/after. Report exact evidence.
- Foreground targeted tests (`motion`, `layers`, `field`, `snapshot`, `determinism` as relevant) + `cargo fmt --check`.
- New report `docs/reports/2026-12-22-unit-animation-attack-fix.md` with bundle lines, production summary, tests, fail-on-old, golden result, exact `wc -l`, changed files, full gate left coordinator. PARITY wording only if needed (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37).

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
