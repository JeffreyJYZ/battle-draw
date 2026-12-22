# Unit animation Slice B: attack and aim pose channels (current main content)

Implement the attack/aim animation slice from `docs/reports/2026-12-22-unit-animation-channel-recipe.md` (Slice B) and `docs/reports/2026-12-22-unit-animation-fidelity-audit.md` on branch `fix/anim-attack`, cut from `fix/anim-walk` which already includes Slice A (stride_size/limp) plus Roman formation, drag-jitter, Rune upgrade and Cavalry fixes. One tree, no worktree. User says characters look wrong compared to the real game; attacks currently have no jab/recoil/swordSwing and pupil aim is missing. Do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs.

## Verify exact bundle and production first

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges (`c3:22213` shader: `beanFace` pupil `aim`, `bean` weapon/arm branches, `jab`, `recoil`, `swordSwing`, `held.x`/`weapon_lean`, aim sign/range; sim motion channel writers around `:26178-26300`). Verify what `v_pose.x` actually means (recipe says facing angle, but earlier reports say aim radians; confirm exact bundle sim writer and shader use, do not guess). Read production `src/sim/stance.rs`, `attack.rs`, `attack_fire.rs`, `snapshot_motion.rs`, `snapshot_rebuild.rs`, `src/battle/field.rs`, `src/visuals/{motion,motion_part,desc,layer_rules,draw,frame,walk}.rs`, `assets/data/unit-geometry.json` tags. Flag factual errors in recipes/reports, including stale Slice B claims after Slice A.
- Determine exact minimal field publication (`SnapMotion` attack from `Unit::stance.attack`; aim channel from exact production/bundle value), exact bundle formulas for jab/recoil/swordSwing and per-brush amplitudes/targets (weapon, arm, zombie, cavalry lance + sword, boar bite, snake lunge, sniper recoil, ape punch, archer/bow pull, sword, etc.), exact layer/tag mapping (`Weapon` vs `arm*` vs `eye.pupil`), and how layer transforms work in production (`Frame`/draw/`layer_rules`). Do not invent transforms for brushes whose bundle formula cannot be verified; report exact blocker if ambiguous. Do not disturb Slice A strides/limp or formation/Cavalry/Rune behavior.

## Required production change

- Publish verified generic attack and aim values in `SnapMotion`/rebuild (no new sim state unless proven needed), map into `Motion`, implement exact bundle curve helpers (`jab`, `recoil`, `swordSwing`, weapon lean composition) in a new <=200 module or existing file staying <=200; apply transforms in draw/layer_rules exactly per brush/tag. Pupil aim shift/scale if exact and reachable. Keep all other visuals and sim behavior unchanged.
- Keep every changed/new source/test file <=200 lines; avoid unrelated mod reorder; do not push existing files over the cap; do not touch Slice A stride/limp behavior, Cargo/vendor, existing reports/briefs, HUD report, crops.
- Golden/determinism: new snapshot fields change digest; run foreground `cargo test --lib determinism`, re-record only dated/measured; fix real test changes honestly. No full gate/background/commits/pushes.

## Proof

- Deterministic unit tests in <=200 module: jab/recoil/swordSwing values at key t samples match bundle formulas; attack pose changes weapon/arm geometry/turn vs rest; aim/pupil changes geometry only when verified channel non-default; controls unchanged; per-brush coverage for any transform applied. Execute fail-on-old: temporarily disable attack transform/fields, targeted test red exact output, restore production byte-identically sha256 before/after. Report exact evidence.
- Foreground targeted tests (`motion`, `layers`, `field`, `snapshot`, `determinism` as relevant) + `cargo fmt --check`; no full gate/background/commits/pushes.
- New report `docs/reports/2026-12-22-unit-animation-attack-fix-main.md` with bundle lines, production summary, tests, fail-on-old, golden result, exact `wc -l`, changed files, factual errors flagged, full gate left coordinator. PARITY wording only if needed (keep counts accurate).

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through head/tail/rg/any filter; print test output raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
