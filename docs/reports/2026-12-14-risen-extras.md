# 2026-12-14: do a raised body's ribs, rot and arm match the bundle now that the reference keeps its body?

Read-only audit. No source edits, no captures, no cargo, no build. The brief's premise needs one correction before the comparison: the eleven kept bodies are the *reference's* (`c3e6031.pretty.js:5740-5786`, `He(base, type, !0)` at `:5129-5158`), not this port's. This checkout still converts every raised corpse to a Zombie def (`src/sim/necromancer_raise.rs:95`, `:107`), as `docs/reports/2026-12-14-risen-eyes.md:49-55` and `src/visuals/tests/risen_eyes.rs:147-166` record. The comparison below is therefore stated twice: what the code does now, and what would be right if the raise keeps bodies.

All bundle line numbers below are logical lines of the escaped fragment-shader string whose physical home is `docs/research/assets/c3e6031.pretty.js:22213`.

## 1. The bundle's extras

The risen bit is per unit, not per brush: `bean(v_shape & 63, (v_shape & 64) != 0, (v_shape & 128) != 0, ...)` (shader line 3458). Each body function receives that bit and paints its own extras inside `if (undead)`. The skeleton cage is a different bit, `(v_shape & 262144) != 0` (line 3455), applied after `bean()` at lines 3459-3478, with the horse-rider exception (`sh == 18`) and separate side-on flank gaps.

| Extra | Function and shader line | Condition | Geometry and colour constants |
| --- | --- | --- | --- |
| Boar ribs | `boarBean`, 881-885 | `undead` only, not `skeletal`, not the brush name | `rq = g - (-0.3, -1.0)`, period 2.6, half-width 0.035, lens reach 0.32, taper 0.1, x clip 0.6, `torso + 0.15`, colour `base * 0.55` |
| Rat ribs | `ratBean`, 977-980 | `undead` | `rq = gb - (-0.25, -0.8)`, period 3.0, half 0.04, reach 0.26, taper 0.1, x 0.5, `torso + 0.12`, `base * 0.6` |
| Alligator ribs | `alligatorBean`, 1131-1134 | `undead` | `rq = g - (-0.15, -0.68)`, period 2.6, half 0.045, reach 0.28, taper 0.08, x 0.65, `torso + 0.12`, `base * 0.55` |
| Cheetah ribs | `cheetahBean`, 2666-2670 | `undead` | `rq = g - (0.2, -1.3)`, period 2.8, half 0.03, reach 0.25, taper 0.1, x 0.45, `torso + 0.12`, `base * 0.55` |
| Giant rot | `giantBean`, 2385-2387 | `undead` | `min` of ellipses `(-0.45, -1.4)` r `(0.3, 0.2)` and `(-0.2, -2.25)` r `(0.18, 0.12)`, clipped to `bulk + OL`, `base * 0.65` |
| Giant risen arm | `giantBean`, 2470-2474 | `undead`, and the club is the `else` branch | `sdTaper(g, (0.36, -1.22), (1.3, -1.32), 0.32, 0.26)`, `inked` in `base` at `OL_BASE` |
| Frog rot | `frogBean`, 2165-2167 | `undead` | `min` of `(-0.3, -0.85)` r `(0.22, 0.14)` and `(0.35, -0.45)` r `(0.15, 0.1)`, clipped to `inside` (`body + OL`), `base * 0.62` |
| Every bean's rot | `bean()`, 2805-2812 | `undead`, inside `bodyMode != 2`; uses the *prone* `bodyC`/`bodyR` mix | `min` of `bodyC + (-0.45, 0.45)` r `(0.28, 0.2)` and `bodyC + (0.2, 0.75)` r `(0.2, 0.13)`, clipped to `sdEllipse(g - bodyC, bodyR) + OL`, `(shape == 4 ? FLAMER_BODY : base) * 0.72` |
| Zombie far arm and reaching near arm | `bean()`, 2792 and 2862-2863 | `undead || shape == 3`, i.e. risen *or* a live Zombie | `zombieArm` far, then `beanWeapon(..., reaching ? 3 : shape, ...)`, with `ZOMBIE_LIMP` only when dead and not risen |
| Skeleton cage | after `bean()`, 3459-3478 | `skeletal` only | `SKELETON_*` constants; gap fill is multiplied by a `bone` mask; `sh == 18` no cage |
| Milky eyes and small pupils | each beast function, e.g. 911-912, 999-1000, 1160-1162, 2194-2197, 2424-2428, 2677-2679 | `undead`; beast pupils emitted only when `!undead` | per-body radii and `vec3(0.95, 0.94, 0.77)`; row 34/84 territory, not row 35 |

Rib wave note: the shader's infinite `fract` stripe is clipped by the x limits above. Period and limit admit exactly three stripes (k = -1, 0, 1) for every one of the four beasts, which is what our polygon generator emits.

Which bodies survive a raise (`He`, `:5741-5786`): Boar, Slime, Cavalry, Frog, Rat, Ant, SoldierAnt, Ape, ApeCavalry, Alligator and Cheetah pass `!0` and keep their own body with `look.undead = !0` (`:5134`). Soldier, Flamethrower, Sniper, Roman, Grenadier, Archer, Knight, Mage, Giant, ZombieNecromancer and Ninja omit it and take the `Ie.a` Zombie template at the corpse's radius. So the reference's risen Giant is a Zombie bean, not a Giant body, and its `giantBean` rot and arm block is not reached by a normal raise.

## 2. Ours

`tools/geom/undead.ts:38-120` transcribes the extras as overlay `Paint` rows, and `tools/geom/gen.ts:110-114` attaches them per brush at generation time: `beanRot()` when `drawn.body === "bean"`, then `UNDEAD_PAINTS[drawn.name]`. `MASKS` only remaps Wall, Water and Ice (`tools/geom/masks.ts:57`), so unit brush name and drawn body name are the same. `tools/geom/ribs.ts:54-74` builds the three exact stripe polygons and clips with `off(torso, shrink)`, i.e. `torso + shrink`, matching the shader's sign. `src/visuals/desc.rs:95-99` carries the two flags, and `src/visuals/draw.rs:98-106` gates the cage by `m.skeletal`; `:116` skips any undead-gated layer when `!m.undead` and skips `eye.pupil` when risen and skeletal. `m.undead` comes from `u.extracted_undead()` (`src/sim/snapshot_rebuild.rs:79`, `src/audio/source.rs:143-144`), separate from the brush. `src/visuals/giant_club.rs:127-129` returns early when `m.undead`, which is the shader's club-vs-arm `else`.

| Extra | Ours | Condition |
| --- | --- | --- |
| Boar ribs | `undead.ts:99`, `ribbed(0.55, [-0.3,-1.0], 2.6, 0.035, 0.32, 0.1, BOAR_TORSO, 0.15)` | `layer.undead && m.undead`, Boar brush only |
| Rat ribs | `:100`, `ribbed(0.6, [-0.25,-0.8], 3.0, 0.04, 0.26, 0.1, RAT_TORSO, 0.12)` | same, Rat brush |
| Alligator ribs | `:101`, `ribbed(0.55, [-0.15,-0.68], 2.6, 0.045, 0.28, 0.08, GATOR_TORSO, 0.12)` | same, Alligator brush |
| Cheetah ribs | `:102`, `ribbed(0.55, [0.2,-1.3], 2.8, 0.03, 0.25, 0.1, CHEETAH_TORSO, 0.12)` | same, Cheetah brush |
| Giant rot | `:104`, `rotted(0.65, lobes([-0.45,-1.4,0.3,0.2], [-0.2,-2.25,0.18,0.12]), GIANT_BULK)` | same, Giant brush |
| Giant arm | `:105-112`, `T([0.36,-1.22],[1.3,-1.32],0.32,0.26)`, `tone(1.0)`; baked layer `ink: 0.0873` (`assets/data/unit-geometry.json:115183-115199`) | same, Giant brush; club suppressed by `giant_club.rs:129` |
| Frog rot | `:114`, `rotted(0.62, lobes([-0.3,-0.85,0.22,0.14], [0.35,-0.45,0.15,0.1]), FROG_BODY)` | transcription only, no Frog brush (`src/visuals/tests/undead.rs:151-157`) |
| Bean rot | `:118-120`, `rotted(0.72, lobes([-0.45,-0.895,0.28,0.2], [0.2,-0.595,0.2,0.13]), BEAN_BODY)` | added to every `body === "bean"` brush, gated by `m.undead` |
| Zombie arms | `tools/geom/shapes.ts:485-493` puts `arm.far`/`arm.near` on the Zombie brush only; `src/visuals/tests/kit_body.rs:31` pins that | brush-shape based, not `m.undead` |
| Cage | `src/visuals/skeleton.rs`, gated at `draw.rs:104` | `m.skeletal`; every raise sets `skeleton = true` (`necromancer_raise.rs:109-111`), as bundle `:18439` |

## 3. Same rule, simplification, or mismatch

The *conditions* are the same rule: an extra is drawn only for `undead`, and which extras exist is a property of the body. Our brush-keyed table is a faithful stand-in for the bundle's body-function dispatch, because each brush owns exactly one drawn body and the layer is baked onto that brush. The constants for all four rib overlays, both rot lobes, the giant arm and the bean rot are exact, including the three-stripe count after clipping. `src/visuals/tests/undead.rs:30-75` checks ribs and rot/arm by reading the built draw, not the paint table, so the transcription is pinned.

Two simplifications, both inert at game size:

- The rot clip is baked at `OL_MAX = OL_BASE * 2` (`undead.ts:17-19`, `:66`; `ink.ts:20-27`) where the shader uses the unit's live `OL` (lines 2167, 2387, 2810). At small radii our clip is looser, but every lobe sits at least about 0.15 radii inside its body, so the clip never binds. At Soldier radius 8.63 the slack would be 0.75 px if it did; at Giant radius 19, 2.6 px. No drawn pixel differs.
- Our bean rot uses the resting `BEAN_BODY`. The bundle mixes `BODY_C`/`BODY_R` toward `PRONE_BODY_C`/`PRONE_BODY_R` (lines 2805-2812), so a risen prone Sniper's rot would move about 0.65 radii, roughly 5.6 px at radius 8.63. Not reachable: our raise publishes the Zombie brush, and the bundle's ZombieSniper takes the Zombie template.

The actual mismatch is upstream of row 35, in the raise, and it changes which body the extras land on:

- Now: `src/sim/necromancer_raise.rs:107` builds a Zombie def for every corpse. The only undead unit any scene publishes is a Zombie bean (`risen_eyes.rs:147-166`). It draws the bean rot and the Zombie brush's shape-based arms, and it never draws Boar/Rat/Alligator/Cheetah ribs or the Giant rot and arm. A raised Rat keeps the Zombie silhouette and body tint with a small rot blotch, not the Rat ribs of bundle line 977. That is a visible body swap at every corpse size; it belongs to row 84's body-conversion defect, and row 35's paint conditions are not the cause.
- If bodies are kept: Boar, Rat, Alligator, Cheetah and the humanoid beans come out right, with ribs and bean rot on their own bodies. Three gaps remain. (a) The Giant must not be in the keep-body set: bundle `:5759` omits `!0`, so a risen Giant is a Zombie bean and takes the generic bean rot. If our fix keeps the Giant body, `UNDEAD_PAINTS.Giant` would put rot and a 24.7 px forearm on a body the bundle never paints that way. The condition that moves is `He(Me.a, ZombieGiant, !0)`, or equivalently dropping the Giant entry from `UNDEAD_PAINTS`. (b) A risen humanoid of any other brush needs the undead far arm and reaching near arm of bundle lines 2792/2862; our `arm.far`/`arm.near` are Zombie-brush-only, so a risen Roman would keep its weapon instead of reaching. (c) The reference's risen Frog keeps its body and draws rot (`:5757`, lines 2165-2167); we have no Frog brush, so it stays unreachable. Row 35 already accepts (c) as one of the three accepted divergences.

Live Zombie check: `undead` false, no undead-gated extra drawn, and both forward arms come from its own shape. That matches bundle `shape == 3` at 2792/2862. Kept Boar check: boar ribs only, no bean rot, exactly bundle 881-885. Risen humanoid check: bean rot, exactly bundle 2808-2812, but the undead arm of 2792/2862 is missing once the body is no longer the Zombie brush. Kept Slime, Ape, Ant and Cavalry check: neither side draws ribs or rot; the bundle gives those bodies only colour and eye changes, which rows 34/84 cover.

## 4. Visibility at 1280x720

Body radii from `assets/data/unit-stats.json`: Soldier/Zombie 8.63 px, Rat 4.6, Cheetah 12.7, Boar 13.44, Alligator 15, Giant 19.

- Rib stripes are sub-pixel on a Rat (full width 0.08 radii = 0.37 px) and read as one darker patch over the 0.52-radii lens (2.4 px tall). On Boar (0.94 px per stripe), Alligator (1.35 px) and Cheetah (0.76 px) the three stripes are individually visible.
- Rot lobes are 2.4 x 1.7 px and 1.7 x 1.1 px at Soldier radius, and 5.7 x 3.8 px and 3.4 x 2.3 px on a Giant; both read as blotches.
- The Giant's risen arm ends 1.3 radii from centre, 24.7 px at radius 19, and is the loudest of the extras.
- The body swap in the current raise is visible at every radius; the OL_MAX clip and the standing rot pose are not (sub-pixel or unreachable).
- The Giant and risen-humanoid-arm gaps are latent until a keep-body fix lands; neither is visible in any shipped scene today.

## 5. Verdict for PARITY row 35

Not a fix to the extras' constants or their undead condition. It is a deliberate, exact transcription whose reach is blocked by the raise: row 35 should stop calling the extras a divergence in their own right and record that they are correct but currently only reachable on the Zombie brush, with the body conversion and the Giant/Frog/zombie-arm caveats named. Proposed replacement text for the row:

| 35 | Risen body extras | differs | `tools/geom/undead.ts:38-120`, `tools/geom/ribs.ts:54-74`, `tools/geom/gen.ts:110-114`, `visuals/draw.rs:116` | `c3:22213` (`undead` blocks at shader lines 881, 977, 1131, 2165, 2385, 2472, 2666, 2792, 2808, 2862; `skeletal` at 3459) | Ribs (Boar 2.6/0.035/0.32/0.15 x 0.55, Rat 3.0/0.04/0.26/0.12 x 0.6, Alligator 2.6/0.045/0.28/0.12 x 0.55, Cheetah 2.8/0.03/0.25/0.12 x 0.55), rot (Giant 0.65, Frog 0.62, bean 0.72) and the Giant's tapered arm are exact transcriptions keyed only by `undead` on the body's own brush, with the club suppressed by `giant_club.rs:129`; the skeleton cage is a separate `skeletal` key. The rot clip uses `OL_MAX` instead of the live `OL` and the bean rot uses the standing body rather than the prone mix, both inert at game size. The reference keeps eleven bodies on a raise (`He(..., !0)`, `:5741-5786`) while ours builds a Zombie def for every corpse (`necromancer_raise.rs:107`), so no scene draws ribs or the Giant's rot and arm: the visible defect is the body conversion owned by row 84, not these paints. If bodies are kept, exclude the Giant (bundle `:5759` takes the Zombie template), add the undead far/reaching arms of lines 2792/2862 to risen humanoids, and keep Frog unreachable (no Frog brush). The rib stripes are 0.37 px on a Rat but 0.76-1.35 px on Cheetah/Boar/Alligator, the rot lobes are 2.4 x 1.7 px on a Soldier, and the Giant's arm reaches 24.7 px, so the body swap shows at 1280x720 while the clip and pose simplifications do not. |
