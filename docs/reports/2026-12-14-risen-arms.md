# 2026-12-14: risen humanoid arms, and the extras on kept bodies on current main

The risen-extras audit (`docs/reports/2026-12-14-risen-extras.md`) named two things: the extras rule
itself matches the bundle, but a tree before the raise fix left the humanoid arms and the kept-body
ribs unreachable. This lane re-read both on the current tree. Result: **no geometry change was
needed**. On current main no humanoid keeps its body on a raise, so every risen humanoid is a Zombie
bean, and the Zombie brush already carries both arms at the bundle's exact constants. Beasts do keep
their bodies, so their ribs are now reachable and are drawn correctly.

## 1. The bundle's arms (`c3e6031.pretty.js:22213`)

The shader block is one escaped string; line numbers below are its logical lines (my reconstruction
puts them at physical lines 3208 and 3278, an offset of 416 from the audit's numbering).

- `zombieArm` is defined just above: `vec2 w = rot(g - HAND, pose.x * 0.5 + pose.w * 0.5 + (bodyMode == 1 ? ZOMBIE_LIMP : 0.0))`, `halfLen = (1.35 + reach) * 0.5 * (bodyMode == 1 ? 0.6 : 1.0)` with `reach = pose.y > 0.0 ? jab(pose.y) * 0.35 : 0`, `arm = sdBox(w - vec2(-0.2 + halfLen, far ? -0.3 : 0.2), vec2(halfLen - 0.1, 0.05)) - 0.1`, `inked(acc, arm, far ? base * 0.78 : base, 0.09, aa)`. Constants: `HAND = vec2(0.55, -0.795)`, `ZOMBIE_LIMP = 1.35`.
- Audit line 2792: `if (undead || shape == 3) zombieArm(acc, gHand, base, held, true, aa)` draws the **far arm behind the body**, tinted `base * 0.78`.
- Audit lines 2862-2863: `bool reaching = bodyMode != 2 && (undead || shape == 3)`, then `beanWeapon(acc, gHand, base, reaching ? 3 : shape, ...)`. Forcing shape 3 makes the near arm reach; `romanShield(..., reaching ? 0.0 : more.w)` drops the shield. `ZOMBIE_LIMP` only applies when `bodyMode == 1`, so a risen unit's arms reach, not hang.

At rest the far box centre is `HAND + (0.475, -0.3) = (1.025, -1.095)` and the near is `(1.025, -0.595)`, both half-extent `(0.575, 0.05)`, round `0.1`, ink `0.09`. Those are exactly `tools/geom/shapes.ts:487-488`, `tools/geom/ink.ts:49-50` and `tools/geom/accents.ts:211-212`.

## 2. What we had, and why nothing was added

`src/sim/defs_table.rs:70-85` keeps bodies for Boar, Slime, Cavalry, Frog, Rat, Ant, SoldierAnt, Ape, ApeCavalry, Alligator and Cheetah. Soldier, Roman, Sniper, Knight, Mage, Giant, Necromancer and Ninja take the Zombie template (`necromancer_raise.rs:121-122`), as `src/visuals/tests/raise_body_tests.rs:87-94` proves with the production brain. So there is no kept-body humanoid to attach an `undead`-conditioned arm branch to: a risen Soldier is a Zombie brush, and `tools/geom/gen.ts` bakes `arm.far`/`arm.near` onto that brush unconditionally. The Zombie's geometry confirms both: `arm.far` stage 1, `mul 0.78`, ink `0.09`; `arm.near` stage 7, `mul 1`, ink `0.09`. A living Soldier has one weapon `arm` and a `rifle`, no zombie arm. The bundle's `undead || shape == 3` is met through `shape == 3` for every risen humanoid here, so adding a second arm branch would double-draw arms on a body the sim never produces without one. `src/visuals/draw.rs` and `tools/geom/undead.ts` were therefore left unchanged.

## 3. Kept bodies on current main

A raised Boar keeps Boar, a raised Rat keeps Rat (`raise_body_tests.rs:76-84`). Their layer trees carry `ribs` only, no `rot`, matching bundle lines 1301 and 1396 where a beast's `undead` block is ribs. `src/visuals/tests/risen_arms.rs` raises both through the draw path and checks the `base * 0.55` and `base * 0.6` rib fills appear only when undead, with three clipped stripes each. Alligator and Cheetah follow the same transcription and are covered by the existing `undead.rs` cheetah test. Slime, Ant, Ape and Cavalry get no ribs or rot in the bundle (colour and eye changes only, rows 34/84).

The Giant stays a template body: bundle `:5759` omits `!0`, and `raise_body_tests.rs:91-94` pins that. Its `UNDEAD_PAINTS.Giant` rot and 24.7 px arm remain exact transcriptions but are not reached by a normal raise. Frog rot stays unreachable (no Frog brush), an accepted divergence.

## 4. The two inert simplifications

Both stay recorded, and neither shows at 1x:

- The rot clip is baked at `OL_MAX` instead of the live `OL`. Every lobe sits inside its body with slack larger than the rim, so the clip never binds; at Soldier radius the worst case is under a pixel.
- The bean rot uses the standing `BEAN_BODY`, not the prone `BODY_C`/`BODY_R` mix. It is unreachable because no prone humanoid keeps its body; a raised Sniper is a Zombie bean.

## 5. Determinism and budgets

`bun tools/geom/gen.ts` was run twice on the unchanged sources. Both runs produced
`483e0b4213622e63906429036038bfc51f598bee4fdfb35bf0d10c0cf4949bfb` and left
`assets/data/unit-geometry.json` byte-identical to the committed file (no diff in `git status`). No
layer or op was added or removed: the worst case is Roman at rest with 15 layers and 23 ops, exactly
the `MAX_LAYERS = 15` / `MAX_OPS = 23` budgets in `catalogue.rs`, so `layers_budget.rs` still holds.
Every existing pin (`kit_untouched` hashes, `kit_body`, `layers_budget`, the raise and eye tests)
keeps its recorded value because no geometry or accent changed; there are no pins to re-record with
attribution this time.

## 6. Tests

`src/visuals/tests/risen_arms.rs` is the one new test module, registered in `tests/layers.rs`; all 159
lines of it count under the cap. `cargo test --lib risen_arms -- --nocapture` passed all five:

```
a_raised_humanoid_carries_the_zombies_reaching_arm_ops ... ok
the_far_reaching_arm_is_painted_on_a_risen_humanoid ... ok
a_raised_boar_draws_three_ribs_and_no_rot ... ok
a_raised_rat_draws_three_ribs_and_no_rot ... ok
the_risen_beasts_scene_publishes_a_zombie_with_the_arms ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1395 filtered out; finished in 0.03s
```

The first pins the keep split and the Zombie arm ops (`arm.far` 0.78 behind the body, `arm.near` in
the weapon stage, both ink 0.09) against a live Soldier's weapon arm; the second reads the built
fills at `0.5 * 0.78` and counts exactly one far-arm fill; the third and fourth pin the three
clipped rib stripes and the absence of rot on a raised Boar and Rat; the fifth ties the capture scene
to a real risen Zombie with the undead look flag in the snapshot.

`cargo fmt` then `cargo fmt --check` both clean.

## 7. Capture verdict

Captured headless from a binary rebuilt at 04:08:29, newer than every source file, with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --snap-state=risen-beasts --settle`
(2560x1440), then downscaled with `sips -z 720 1280` to exactly 1280x720. Files under
`docs/research/captures/2026-12-15/`: `risen-arms-full.png`, `risen-arms-1x.png`,
`risen-zombie-arm-1x-crop.png` (160x160 crop of the 1x image), plus full-resolution detail crops.

At 1x the raised Zombie at the right of the cluster reads as a green bean with milky eyes, a rib cage
and **two arms reaching right**: the darker far arm behind the body and the near arm in front. The
160x160 1x crop shows both as horizontal bars past the body's edge. The raised rats carry their rib
cages; the Boar keeps its own brown body. No stroke was added to `risen-beasts`: the scene already
publishes the Zombie through the sim's own raise, so the picture is of the shipped path.

This confirms the arms are visible at 1x, which is why the humanoid arm gap is not a visible defect
on current main. Neither inert simplification shows at 1x: the rot clip never binds, and no prone
humanoid keeps its body to carry the standing rot.

## 8. PARITY row 35 and counts

Row 35 keeps status `differs` and bucket `accepted divergence`. Its Delta now records the exact
transcriptions, the current keep/template split, the Zombie-template arms meeting bundle lines
2792/2862 through `shape == 3`, the Giant staying a template body, the unchanged geometry hash and
the two accepted deltas. The section 3 "Why" cell was rewritten to match.

Counts were recomputed from the table, not recalled:
`rg -c '^\| [0-9]+[a-z]? \| .* \| (match|differs|missing|invented) \|' PARITY.md` gives **124 rows**,
with 91 match, 26 differs, 1 missing, 6 invented; the section 3 bucket table gives 14 accepted
divergence, 8 accepted by the rule, 5 deliberate addition. These equal the header, so no count line
needed changing and no row changed status.

## 9. Gate

`cargo fmt` and `cargo fmt --check` were clean. One gate ran through `scripts/gate.sh`, unpiped, to
`/tmp/bd-extras-gate.log`:

```
GATE_EXIT=0
test result: ok. 1383 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 243.95s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 134.29s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The warnings in the log are pre-existing unused imports and an unused variable in unrelated files;
none come from this lane's files. No commit, push, tag or release was made.
