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

## Bundle raise evidence: the body conversion is not faithful

The raise does not always replace the corpse with the same Zombie body. The necromancer brain looks
up a *risen type per corpse type* (`c3e6031.pretty.js:18298`, `:18426`):

```js
const d = v.b[e.type[b]],
  f = t.spawnUnit(d, e.x[b], e.y[b], -1, e.facing[b] > 0 ? 0 : Math.PI, u.team[i]);
```

`v.b` is the reverse map built at `:10518-10520` and `:10538`:

```js
void 0 !== t.risenFrom && (l[t.risenFrom] = t.type),
```

The risen defs are made by `He` (`:5129-5172`). It stamps `undead: !0`, `risenFrom: base.type`,
`key: "zombie-" + base.key` (`:5134`, `:5144`, `:5142`), then branches on a third argument:

```js
return e
  ? { ...base, ...r, faction: x.c.Undead, infectable: !1, intelligence: Y.a.Mindless, morale: Ie.a.morale, look: o }
  : { ...Ie.a, ...r, radius: base.radius, mass: base.mass, maxHp: Math.round((Ie.a.maxHp * base.maxHp) / 100), look: { ...o, gait: Ie.a.look.gait, attack: Ie.a.look.attack } };
```

`!0` keeps the corpse's own body and only swaps the look to undead. The animal defs pass it:
`He(ge.a, Y.e.ZombieBoar, !0)` at `:5741`, Rat `:5761`, Ant `:5766`/`:5767`, Ape `:5769`/`:5771`,
Alligator `:5774`, Cheetah `:5786`. The humanoids and the Giant omit it:
`He(xe.a, Y.e.ZombieSoldier)` at `:5740`, `He(Me.a, Y.e.ZombieGiant)` at `:5759`, so those take the
Zombie template body at the corpse's radius and stats. The skeleton bit is set on every raise at
`:18439`, and the shader reads it at `:22213`/`:26286`.

So a raised Boar in the reference is a Boar-shaped body with `look.undead = !0` and `skeleton = 1`.
The undead animal-eye branch **is** reachable. Our `sim/necromancer_raise.rs:107` builds
`mk_unit(0, team, z_def, pos)` with `z_def = index_of("Zombie")` for every corpse, so this port never
publishes that combination. That body conversion, not the eye colour, is the parity defect, and it
is far bigger than a row of eyes: a raised Giant or Boar loses its whole silhouette and kit. The
audit's "visible mismatch" claim was right about the reference and wrong about our sim; this
report previously said the opposite and is corrected here.

## Changes

- `src/visuals/skeleton.rs:52-60`: `eye_colour` now matches only `eye`/`rider.eye` (SOCKET) and
  `pupil`/`rider.pupil` (NECRO_EYE). The beast tags `eye.disc`/`eye.pupil` no longer take bean eyes.
- `src/visuals/skeleton.rs:85-101`, `:106-108`: the bean pupil and the rider's scaled bean pupil
  both take the pinprick; `eye_of` accepts either bean eye tag.
- `src/visuals/draw.rs:116`: a layer tagged `eye.pupil` is skipped when `undead && skeletal`. The
  sim raises every body as a skeleton (`src/sim/necromancer_raise.rs:109-111`), but it also converts
  the body to a Zombie brush (`:107`), so this path is latent here; in the reference the animal
  body survives the raise and the path is live. A Zombie-kind unit is undead but not skeletal.
- A raised animal or Giant in the production draw path falls through to the existing
  `m.undead_eye()` branch (`src/visuals/draw.rs:148-149`, `UNDEAD_EYE = (0.95, 0.94, 0.77)` at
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
- `every_undead_unit_uses_the_zombie_brush_so_no_beast_face_is_reachable`: replaces the old
  false-premise test. It builds every `--snap-state` scene, finds at least one undead unit and
  asserts each one carries the Zombie brush (`sim::defs::index_of("Zombie")`), which is what our
  raise actually publishes. It no longer claims a beast-face body is never undead in the reference.

Updated `src/visuals/tests/skeleton.rs` `a_skeleton_pupil_is_the_pinpricks_size_and_offset` to
assert against the face radius and to fail if the old white radius is used.
`src/main.rs` `every_snap_state_name_is_registered_as_a_rune_scene` checks every `SNAP_STATE_TABLE`
name against the separate `AppSpec.scenes` table, so a new state cannot be captured-unreachable
again.

Gate (`scripts/gate.sh`, unpiped to `/tmp/bd-risen-eyes-gate.log`): `GATE_EXIT=0`, `cargo fmt`,
`cargo fmt --check`, clippy and release build clean. Test lines:

```
test result: ok. 1369 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 96.55s
test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 55.33s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Raised-beast scene (second lane)

`src/demo.rs` gains `SnapState::RisenBeasts`, the name `risen-beasts` in `SNAP_STATE_TABLE`, and
`scene_risen_beasts`. The scene fields Necromancers on both sides (brush 21), Giants on the left
(19), a Rat (9) and a Giant (19) on the right, and a live Boar (8) lane along the bottom edge. It
holds a team round with `start_battle`, releases it with `start_round`, then ticks 30 real sim
seconds before pausing. At that point the sim's own raise has published one undead skeletal unit at
the Giant's radius and seven at the Rat's radius, clustered around x 900 y 450. Nothing sets
`undead` by hand. `src/main.rs` needed one extra entry in Rune's own `AppSpec.scenes` table, because
`--snap-state` translates to `--scene` and Rune reads that separate table.

`src/demo_tests.rs` `the_risen_beasts_scene_publishes_an_undead_beast_and_giant` builds the scene,
rebuilds its snapshot and asserts an alive `undead && skeleton` unit at each source radius, read from
`sim::defs::unit_def_for_brush` rather than a literal. `src/snap_state_tests.rs` now also checks the
refusal message lists `risen-beasts`; an unknown name still refuses and every table name parses.

Second gate (`scripts/gate.sh`, unpiped to `/tmp/bd-risen-scene-gate.log`): `GATE_EXIT=0`, with
`cargo fmt`, `cargo fmt --check`, clippy and release build clean. Test lines:

```
test result: ok. 1370 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 85.28s
test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 49.70s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Capture verdict

Captured headless with `cargo run -- --snap <path> --snap-state=risen-beasts` (2560x1440), then
downscaled to exactly 1280x720. Files under `docs/research/captures/2026-12-14/`:

- `risen-beasts-1x.png` (1280x720), the whole field.
- `risen-beasts-raised-crop.png` (220x140) and `risen-beasts-eye-crop.png` (80x60), the raised
  cluster and the large raised body's eye.
- `risen-beasts-boar-crop.png` (120x90), the live Boar at the bottom right.

**The milky disc with no pupil is not visible at 1x, but that is not evidence against the eye
change.** Our `sim/necromancer_raise.rs:107` builds a Zombie def for every corpse, so the raised
bodies in the crop are Zombie brushes at their corpse radii (4.6 from a Rat, 19 from a Giant) with
the skeleton bit. The large raised body's eye is a purple SOCKET disc with a pale NECRO_EYE
pinprick, the bean-face rule. The live Boar's crop shows a pale IVORY disc with a dark INK pupil,
clearly different, but that is the difference between a living animal eye and a raised bean eye,
not the reference's raised animal eye. No unit reachable from *our* sim reaches the beast disc
branch with `undead`, so the colour and pupil fix is latent correctness here and is proved only by
the production draw-path tests. In the reference the raised Boar keeps its Boar body (`c3:5741`) and
the branch is live; the defect that stops our capture showing it is the sim's body conversion,
reported above and not worked around in `src/visuals`.

The old `no_capture_scene_shows_a_raised_beast_or_giant` test was built on the false premise that no
scene shows a raised body; it passed only because a raised body carries brush 16. It has been
replaced with `every_undead_unit_uses_the_zombie_brush_so_no_beast_face_is_reachable`, which states
the real property of our scenes.

## Rewritten PARITY row 84

```
| 84 | Skeleton rib cage and eye | differs | `visuals/skeleton.rs:19-27`, `:51-61`, `:88-101`, `:110-136`, `draw.rs:114-118`, `:142-155`, `tools/geom/skeleton.ts:20-131` | `c3:22213` (`SKELETON_*`, `beanFace`, `skeletal` branch), `:5134`, `:5144`, `:5741`, `:5761`, `:18439`, `:26286` | cage SDF is a transcription: 3 gaps/side, 12% taper, gap half-size 0.32 x 0.06, spine 0.06, chest (0.02,-0.86), rib 0.21, curve 0.35, flank/sweep/ink/round agree; eye white r 0.21 at (-0.10,-1.66)/(0.66,-1.66) and SOCKET/NECRO_EYE exact for bean faces. Pinprick fractions were right (0.28 radius, 0.15 offset), base was the white's r 0.21 not the face's r 0.3: 0.0588 vs 0.084 and 0.0315 vs 0.045 body radii (0.22 px / 0.12 px at radius 8.63), sub-pixel at 1280x720. The shader's undead animal disc and no-pupil branch is reachable in the reference: raised animals keep their own body (`He(..., !0)` at c3:5741, :5761, :5766, :5769, :5774, :5786) with `look.undead = !0` (c3:5134) and the skeleton bit (c3:18439). Our raise builds a Zombie def for every corpse (`sim/necromancer_raise.rs:107`), so no sim-reachable unit draws a beast or Giant face with `undead`; the colour/pupil fix is latent correctness, not a visible fix, and a capture cannot show it. The raise's body conversion is the parity defect, not the eye colour. Gaps still show the body under them (no erase op) |
```

## Files touched

First lane: `PARITY.md`, `src/visuals/skeleton.rs`, `src/visuals/draw.rs` (undead/eye branch),
`src/visuals/tests/risen_eyes.rs` (new), `src/visuals/tests/skeleton.rs` (pin assertion),
`src/visuals/tests/layers.rs` (module registration only). No `tools/geom` change was needed: the
colour table already holds IVORY and the runtime override is the shader's undead branch.

Second lane: `src/demo.rs` (new state, scene and table entry), `src/main.rs` (Rune scene-table entry),
`src/demo_tests.rs` (scene assertion), `src/snap_state_tests.rs` (refusal lists the new name), this
report and the four capture PNGs.

Third lane: `PARITY.md` row 84 (corrected), `src/visuals/tests/risen_eyes.rs` (false-premise test
replaced), `src/main.rs` (table-registration test), this report. No production file under
`src/visuals`, `src/editor` or `src/battle` was changed in the second or third lane. No commit, no
push.
