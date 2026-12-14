# 2026-12-14: a raised beast's eyes are milky, not sockets

## What the bundle's socket rule covers

At `c3e6031.pretty.js:22213`, `skeletal = (v_shape & 262144) != 0` is a global bit. It is read in
exactly two places: the rib-cage branch after `bean()`, and inside `beanFace`. There the eye white is
`skeletal ? SOCKET : zombie ? vec3(0.95, 0.94, 0.77) : IVORY`, and the pupil is
`max(sdCircle(g - c - vec2(rr*0.15, 0), rr*0.28), white)` in `NECRO_EYE`.

`beanFace` is called by `slimeBean`, by the Cavalry rider's bean (`beanFace(acc, rg, ...)`, shape 19
at scale 0.46), and by the generic humanoid branch. So SOCKET/NECRO_EYE belong to the bean-faced
brushes: Soldier, Flamethrower, Sniper, Roman, Grenadier, Archer, Ninja, Mage, Necromancer, Zombie,
Slime and the Cavalry rider. Every beast paints its own face (`boarBean`, `ratBean`, `antBean`,
`apeHead`, `alligatorBean`, `piranhaBean`, the snake branch, `cheetahBean`, `frogBean`,
`giantBean`, `dragonBean`, the Cavalry mount) and never reads `skeletal` for its eye.

## Changes

- `src/visuals/skeleton.rs:52-60`: `eye_colour` now matches only `eye`/`rider.eye` (SOCKET) and
  `pupil`/`rider.pupil` (NECRO_EYE). The beast tags `eye.disc`/`eye.pupil` no longer take bean eyes.
- `src/visuals/skeleton.rs:85-101`, `:106-108`: the bean pupil and the rider's scaled bean pupil
  both take the pinprick; `eye_of` accepts either bean eye tag.
- `src/visuals/draw.rs:116`: a layer tagged `eye.pupil` is skipped when `undead && skeletal`. The
  sim raises every body as a skeleton (`src/sim/necromancer_raise.rs:109-111`), so this is exactly
  the raised-beast case; a Zombie-kind unit is undead but not skeletal and keeps its own face.
- Raised beasts and Giants fall through to the existing `m.undead_eye()` branch
  (`src/visuals/draw.rs:148-149`, `UNDEAD_EYE = (0.95, 0.94, 0.77)` at
  `src/visuals/motion.rs:41`): milky disc, no pupil. A living Boar keeps its IVORY disc and INK
  pupil even when the skeleton bit is set.

## Pinprick base, before and after

`src/visuals/skeleton.rs:24-27` now names both radii: `FACE_R = 0.3` (`er = 0.3 * s` in
`beanFace`) and `WHITE_R = 0.21` (the inset white the geometry stores). `:125` recovers the face
radius as `white * FACE_R / WHITE_R` before applying the unchanged fractions `PIN_R = 0.28` and
`PIN_AT = 0.15`. The ratio also keeps a scaled bean face, the Cavalry rider's 0.46, at its own
radius.

| quantity | old (white 0.21) | now (face 0.3) |
| --- | --- | --- |
| pin radius, body radii | 0.0588 | 0.084 |
| pin offset, body radii | 0.0315 | 0.045 |
| px at body radius 8.63 | 0.507 / 0.272 | 0.725 / 0.388 |

## Tests

New module `src/visuals/tests/risen_eyes.rs`, registered in `src/visuals/tests/layers.rs`:

- `a_risen_boar_gets_a_milky_disc_and_emits_no_pupil`: the milky disc is the drawn fill at radius
  0.235 body radii (3.16 px at radius 13.44), there is no small INK fill at the pupil, one fewer
  INK fill than the living skeletal Boar, and no SOCKET/NECRO_EYE anywhere. The living skeletal
  Boar keeps IVORY and its pupil.
- `a_risen_giant_gets_a_milky_disc_and_emits_no_pupil`: same at radius 19 px, disc 0.3875 radii
  (7.36 px), with the living Giant's eye intact.
- `a_skeleton_keeps_its_socket_and_pinprick`: a raised bean still draws both colours.
- `no_capture_scene_shows_a_raised_beast_or_giant`: every `--snap-state` scene is built and its
  snapshot read; none publishes `undead && skeleton` on a beast or Giant brush.

Updated `src/visuals/tests/skeleton.rs` `a_skeleton_pupil_is_the_pinpricks_size_and_offset` to
assert against the face radius and to fail if the old white radius is used.

Gate (`scripts/gate.sh`, unpiped to `/tmp/bd-risen-eyes-gate.log`): `GATE_EXIT=0`, `cargo fmt`,
`cargo fmt --check`, clippy and release build clean. Test lines:

```
test result: ok. 1369 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 96.55s
test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 55.33s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Capture verdict

**No 1x capture exists of a raised beast or Giant, so none is claimed.** `SNAP_STATE_TABLE` has no
such state: `push_demo_drawing` seeds Soldier/Sniper/wall/tree, `scene_bestiary` fields
Dragon/Cavalry/Alligator/Zombie/Soldier and `scene_kit_field` fields Flamethrower/Roman/Cavalry/Mage,
none with a Necromancer to raise them. `no_capture_scene_shows_a_raised_beast_or_giant` is the proof:
it rebuilds every scene's snapshot and finds no published `undead && skeleton` beast. A still of
those scenes cannot show the eye, so the colour and pupil are proved from the production draw path's
shape-op element tree by the tests above. Adding a raising scene would touch `src/demo.rs`, outside
this lane's files, so the gap is reported rather than silently filled.

## Rewritten PARITY row 84

```
| 84 | Skeleton rib cage and eye | differs | `visuals/skeleton.rs:19-27`, `:51-61`, `:88-101`, `:110-136`, `draw.rs:114-118`, `:142-155`, `tools/geom/skeleton.ts:20-131` | `c3:22213` (`SKELETON_*`, `beanFace`, `skeletal` branch), `:18439`, `:26286` | cage SDF is a transcription: 3 gaps/side, 12% taper, gap half-size 0.32 x 0.06, spine 0.06, chest (0.02,-0.86), rib 0.21, curve 0.35, flank/sweep/ink/round agree; eye white r 0.21 at (-0.10,-1.66)/(0.66,-1.66) and SOCKET/NECRO_EYE exact for bean faces. Pinprick fractions were right (0.28 radius, 0.15 offset) but the base was the white's r 0.21, not the face's r 0.3: 0.0588 vs 0.084 and 0.0315 vs 0.045 body radii (0.22 px / 0.12 px at radius 8.63), sub-pixel at 1280x720. Raised beasts and Giants took SOCKET/NECRO_EYE where the shader uses a milky undead disc and no pupil, visible at unit scale; that rule now reaches only `beanFace` eyes. Gaps still show the body under them (no erase op) |
```

## Files touched

`PARITY.md`, `src/visuals/skeleton.rs`, `src/visuals/draw.rs` (undead/eye branch),
`src/visuals/tests/risen_eyes.rs` (new), `src/visuals/tests/skeleton.rs` (pin assertion),
`src/visuals/tests/layers.rs` (module registration only). No `tools/geom` change was needed: the
colour table already holds IVORY and the runtime override is the shader's undead branch. No commit,
no push.
