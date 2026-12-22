# Unit animation Slice C: mood marks and face transforms

Branch `fix/anim-face`, cut from Slice B (`d53cbc4`) on top of Slice A (`0eaf837`), Roman
formation, drag jitter, the Rune upgrade and the Cavalry fix. One tree, no worktree, no commit.

Source of truth: `docs/research/assets/c3e6031.pretty.js`, the unit shader at `:22213` (the whole
shader is one line, so it was read with `rg -o` windows) and the pose writer at `:26024-26296`.
Companion reports: `2026-12-22-unit-animation-channel-recipe.md` and
`2026-12-22-unit-animation-fidelity-audit.md`.

## 1. Bundle facts verified

- **Channel signs** (`:22213` shader comment and `beanFace`): `walk.w` is mood, `> 0 frightened,
  < 0 angry`; `beanFace` reads `scared = max(mood, 0.0)` and `angry = max(-mood, 0.0)`. The port's
  `anim.rs` documents the same sign, so the convention matches.
- **`moodMarks`** (`:22213`, exact body):
  - `if (daze > 0.2)`: three `sdStar5(q - vec2(cos a*0.8, -2.74 + sin a*0.25), 0.26, 0.45)` at
    `a = u_time*4 + k*2.094`, `inked(..., vec3(1.0, 0.82, 0.25), 0.06)`.
  - `else if (mood > 0.5)`: `d = q - vec2(0.95, -2.13 + fract(u_time*1.5)*0.4)`, `drop =
    smin(sdCircle(d - (0, 0.05), 0.14), sdEllipse(d - (0, -0.12), vec2(0.05, 0.17)), 0.08)`,
    `inked(..., vec3(0.5, 0.78, 1.0), 0.06)`.
  - a separate `if (mood < -0.5)`: `a = abs(q - vec2(0.72, -2.58))`, `s = 1 + 0.12*sin(u_time*10)`,
    `paint(..., sdSegment(a, vec2(0.07, 0.23)*s, vec2(0.23, 0.07)*s) - 0.055, vec3(0.88, 0.19, 0.16))`.
  - The bean calls it as `moodMarks(acc, gHead, vec2(0.0), mood, daze, aa)`, so `at` is zero for a
    bean and the positions above are absolute in body radii from the feet.
- **`beanFace`** (`:22213`): `rr = 0.3*s*(1 + 0.25*scared)`,
  `h = rr*(1 - min(0.7, squint*(1 - scared) + 0.4*angry))`, `pr = rr*(0.5 - 0.28*scared)`;
  pupil centre `pc = c + vec2(rr*0.35, sin(aim)*h*0.35)`, pupil radii `(pr, min(pr, h*0.8))`;
  brows only when `angry > 0.2 || scared > 0.2`, tilt `(angry > scared ? 1 : -1)*0.16*s`.
- **Fields the port carries**: `SnapMotion` has `mood`, `angry`, `aim`, `attack`, `stride_size`,
  `limp`, `time`; `Motion` had `angry`, `aim`, `attack`, `stride`, `limp`, `time` but not the signed
  `mood`. No daze field exists anywhere.

## 2. Production change

- **`Motion.mood`** (`visuals/motion.rs`, `visuals/motion_from.rs`): the signed mood channel,
  `0.0` in `REST`, mapped from `SnapMotion.mood`. `Motion.angry` stays as it was for the Boar pupil.
- **`visuals/mood_marks.rs`** (new, 106 lines): the bundle constants, the `beanFace` transform
  `face_part(layer, m)` and `disc(layer)` (a layer's drawn centre and mean radius), plus the
  `mood_marks_draw` child module.
- **`visuals/mood_marks_draw.rs`** (new, 143 lines): the overlay. `draw` paints the sweat drop when
  `mood > 0.5` and the four mirrored anger strokes when `mood < -0.5`, at the exact bundle
  positions, colours, rates and thicknesses. The drop's outline is the exact `smin` SDF traced once
  by ray bisection; the anger stroke is an exact capsule per mirrored corner.
- **`visuals/draw.rs`**: `mood_marks::draw(shape, &f, &m)` after the whole unit (dragon front),
  before the Giant extras, matching `moodMarks` at the end of `bean()`.
- **`visuals/layer_rules.rs`**: `mood_marks::face_part` ahead of the weapon branches. It acts only
  on the bean face's `eye`/`pupil` (and the Cavalry rider's `rider.eye`/`rider.pupil`) at
  `PartKind::Still`, and returns `None` at the rest values, so a neutral unit draws byte-identically.
- **`visuals/mod.rs`**: the module declaration.

## 3. Not implemented, and why (not invented)

- **Daze stars** (`v_pose.z`): the sim publishes no daze, and `SnapMotion` has no field for it
  (audit D4; Slice B report §3). The star branch is therefore not drawn. Recorded in `PARITY.md`
  section 7 beside the other unpublished channels.
- **Brow tilt**: `beanFace`'s brows exist only while mood is active, but the extracted geometry has
  no `eye.brow` layer for any `beanFace` brush (Soldier, Roman, Archer, ... carry only `eye` and
  `pupil`). The `eye.brow` layers belong to beasts drawn by their own face code (`boarBean`,
  `apeBean`, ...) and to the Giant, whose face is not `beanFace`. There is no bean brow layer to
  tilt, and a beast brow's rest state is not tied to the formula, so no tilt is applied.
- **`squint`**: a per-call constant the port does not carry (0 default; 0.15 Cavalry rider, 0.3
  masked Ninja per the Slice B report), so the eye/pupil transform uses 0. Exact for the default
  face; approximate for those two.
- **`at` head offsets**: only the bean's zero offset is drawn. A Boar `(0.3, 0.62)`, Rat
  `(0.85, 0.25)`, Ape `(1.0, mix(0.25, 1.15, lying))`, Dragon `(1.6, -0.2)`, Ant `(0.2, 0.62)`,
  Giant `(0.44, -0.8)` and Cavalry `(0.9, 0.5)` would each need a per-brush table the geometry
  file does not publish; marks on those families are placed as for a bean.

## 4. Factual errors in the recipe / audit / brief

1. **Recipe §1 lists the `moodMarks` branches as independent checks.** Sweat is an `else if` of
   daze, so a dazed frightened unit draws stars instead of sweat; anger is a separate `if`, so a
   dazed angry unit draws stars *and* the anger mark.
2. **Recipe §1 says "pinprick when scared".** The pupil is always drawn; `scared` shrinks it
   through `pr = rr*(0.5 - 0.28*scared)` and widens the eye white through `rr`; there is no
   separate pinprick branch (the skeletal pinprick is a different branch).
3. **Recipe §3 maps the face transform to `eye.pupil`/`eye.brow` for every unit.** A `beanFace`
   humanoid's layers are tagged `eye` and `pupil`, with no brow layer at all; `eye.pupil`/`eye.brow`
   are the beasts' and the Giant's, and the Giant's pupil is already `giant_eye`'s.
4. **Audit D1/D2/D7 are stale after Slices A and B** (as the Slice B report already says):
   `SnapMotion`/`Motion` now carry stride size, limp, attack and aim, and `jab`/`recoil`/
   `swordSwing` exist in `visuals/attack_pose.rs`.
5. **Audit D9 is not a defect.** It is a "check" note, and the bundle's flash
   `f = clamp(v_extra*1.6, 0, 1)*smoothstep(0.1, 0.28, lum)` is what `draw.rs` applies.
6. **`PARITY.md` line 283 said the "naked/hatless bit" was unpublished** while `SnapMotion.hatless`
   has existed since 2026-12-16. Corrected to the naked bit in the same edit that records daze.
7. **The brief's sign question is confirmed, not an error**: frightened is positive in both.

## 5. Tests

All foreground, raw output (two later runs were redirected to files and read, never piped):

- `cargo test --lib mood_marks`: 2 passed.
- `cargo test --lib mood_face`: 2 passed.
- `cargo test --lib visuals::tests::layers`: 145 passed, 0 failed, 3 ignored (was 141 passed
  before this slice; the 4 new mood tests are the delta).
- `cargo test --lib battle::field`: 22 passed, 0 failed, 1 ignored.
- `cargo test --lib visuals::tests::layers::motion`: 6 passed.
- `cargo test --lib determinism`: 2 passed (`determinism_1000` and the golden trajectory). No
  snapshot field was added, so the golden digest is unchanged and nothing was re-recorded.
- `cargo fmt --check`: clean.

The new tests pin: the sweat drop's x anchor and its `fract(time*1.5)*0.4` slide; four anger
strokes and the `1 + 0.12*sin(time*10)` throb; the eye's `[1.25, 1.25]` frightened and `0.6`
angry vertical scale; the pupil's `sin(aim)*0.7*r0` aim shift, `0.175*r0` frightened x shift and
`[0.55, 0.55]` pinprick; a neutral `face_part` returning `None`; and the transform reaching the
drawn `Shape`.

## 6. Fail-on-old

Two production entry points were disabled together: `return;` at the top of
`mood_marks_draw::draw` and `return None;` at the top of `mood_marks::face_part`.

- sha256 before: `mood_marks.rs`
  `a564d265f518d9eccd34c349040fbc2eb52f5b56e4d46166d766e788526088be`, `mood_marks_draw.rs`
  `c6a8577834280b534e174a98a6286e4c47fa1d3152e1cfdfb1b1da4a3162912a`.
- Red, `cargo test --lib mood_marks`:
  `panicked at src/visuals/tests/mood_marks.rs:66:5: assertion 'left == right' failed: one sweat
  drop, not 0` and `...:106:5: ... the anger mark is not four strokes`, `test result: FAILED. 0
  passed; 2 failed`.
- Red, `cargo test --lib mood_face`: `panicked at src/visuals/tests/mood_face.rs:29:6: no aim
  transform` and `...:90:5: no face part moved`, `test result: FAILED. 0 passed; 2 failed`.
- Restored from byte copies, sha256 after: the same two hashes, byte-identical. Both suites then
  re-ran green (2 passed each) and the layers suite re-ran 145 passed.

## 7. Changed files (`wc -l`)

| file | lines |
| --- | ---: |
| `src/visuals/mood_marks.rs` (new) | 106 |
| `src/visuals/mood_marks_draw.rs` (new) | 143 |
| `src/visuals/tests/mood_marks.rs` (new) | 131 |
| `src/visuals/tests/mood_face.rs` (new) | 94 |
| `src/visuals/motion.rs` | 193 |
| `src/visuals/motion_from.rs` | 54 |
| `src/visuals/layer_rules.rs` | 43 |
| `src/visuals/draw.rs` | 195 |
| `src/visuals/mod.rs` | 160 |
| `src/visuals/tests/layers.rs` | 92 |
| `PARITY.md` | 295 |

Every changed or new source/test file is at or under 200 lines. No Cargo/vendor, existing
report/brief, HUD report or `crops/` file was touched, and no module was reordered.

## 8. Process corrections

- One test run was piped through `tail` before this rule was re-read; every later run printed raw
  or was redirected to a file and read from there.
- The first fail-on-old attempt ran its sha/copy in parallel with the edits, so the "before" copy
  captured the disabled files and the first restore was wrong. It was redone sequentially: sha and
  copy, then edit, then red, then restore and sha again (the hashes in §6 are the corrected pair).

## 9. Left to the coordinator

The full gate (`scripts/gate.sh`) was not run, per the brief. Targeted tests, fail-on-old and
`cargo fmt --check` are green above.
