# Remaining unit visual/animation gaps: verified parity

Branch `fix/visual-gaps`, one tree, no worktree. Bundle references are `c3e6031.pretty.js`
(`c3`). Every bundle claim below was re-read from the bundle in this session, not taken from an
earlier report; one earlier report's caller table was wrong and is corrected here.

## Summary

Implemented exactly: the per-brush `squint` (item 1) and the `moodMarks` `at` head offsets for the
eight constant families (item 2). Verified already exact: the pupil aim sizing and shift (item 6).
Recorded as blocked with bundle evidence: daze (item 4), brow tilt (item 5) and the Mage staff
(item 3). Determinism golden, `battle::field`, every `visuals::tests::layers` test, `cargo fmt
--check` and `cargo clippy --all-targets` are green; the full gate is left to the coordinator.

## Bundle facts re-verified

- `beanFace` (`c3:22213`): `float h = rr * (1.0 - min(0.7, squint * (1.0 - scared) + 0.4 * angry));`
  and `pr = rr * (zombie ? ... : 0.5 - 0.28 * scared)`, `pc = c + vec2(rr * 0.35, sin(look) * h * 0.35)`.
- Its generic bean caller (`c3:22213`): `float squint = shape == 6 ? 0.4 : shape == 7 ? 0.25 : 0.0;`.
  Shape 6 is the Sniper (the `(v_shape & 63) == 6 && v_more.x > 0` perch branch) and shape 7 the
  Roman (shape 7's `ROMAN_BOOTS` and crest).
- A masked Ninja (`shape == 46 && !undead`) sets `squint = 0.3`; the Cavalry rider's own
  `beanFace(acc, rg, ..., 0.15, 0.0, -0.6 * pose.w, ...)` passes 0.15. The earlier "Cavalry rider
  0.15" claim was right; its Rat/Alligator and Boar/Rat pairings were not.
- `moodMarks(inout vec4 acc, vec2 g, vec2 at, float mood, float daze, float aa)` starts `vec2 q = g - at;`.
  The nine unit callers, mapped to the enclosing function (`c3:22213`):

| Caller | `at` | Brush index here |
|---|---|---|
| `boarBean` | `(0.0, 0.62)` | 8 Boar |
| `ratBean` | `(0.3, 0.62)` | 9 Rat |
| `antBean` | `(0.2, 0.62)` | 10 Ant |
| `apeBean` | `(1.0, mix(0.25, 1.15, lying))`, mood passed 0.0 | 11 Ape |
| `alligatorBean` | `(0.85, 0.25)` | 12 Alligator |
| `cheetahBean` | `(0.9, 0.5)` | 15 Cheetah |
| `slimeBean` | `(0.0, 1.05)` | 17 Slime |
| `giantBean` | `(0.44, -0.8)` | 19 Giant |
| `dragonBean` | `(1.6, -0.2)` | 20 Dragon |

- `lying` is `v_spring.y`; `daze` is `pose.z`, the dazed weight.

## 1. Per-call `squint`

Bundle: `c3:22213` above. Production before: `face_part` ignored `squint` entirely (the eye
height was `1 - min(0.7, 0.4 * angry)`), so a Sniper, Roman, Ninja or Cavalry rider drew a
full-height eye at rest.

Change: `src/visuals/mood_marks.rs` adds `squint(brush, undead)` (Sniper 0.4, Roman 0.25,
Cavalry rider 0.15, masked living Ninja 0.3, else 0) and `face_part` now takes the brush and uses
`squint * (1.0 - scared)` in the height. `layer_rules::part_of` passes the brush; `draw` already
has it. A squinting brush now has a non-identity face at rest, which is the bundle's own behaviour.

Test: `mood_gaps::a_squinting_face_shuts_its_eye_by_the_bundle_amount` draws each squinting brush
at rest and frightened, and checks `rest/scared eye height == (1 - squint) / 1.25` (frightened
sets `rr = 1.25` and removes the squint term), independent of the brush's own eye geometry.
Fail-on-old: `brush 2: rest/scared eye height 0.7999946, want 0.48000002 (squint 0.4)`.

## 2. Beast `moodMarks` `at` offsets

Bundle: the caller table above (`c3:22213`). Production before: `draw` placed every mark at the
bean's zero offset.

Change: `mood_marks::head_offset(brush)` returns the table, and `mood_marks_draw::draw` adds it to
both the sweat drop and the anger mark. `draw_layers` passes the brush.

Test: `mood_gaps::a_beasts_mood_marks_sit_at_its_own_head_offset` draws a frightened face for each
of the nine brushes and checks the sweat-drop centre against the Soldier's bean zero:
`centre(brush) - centre(bean) == at * R`. Fail-on-old: `brush 8: drop moved [0.0, 0.0] from the
bean, want [0.0, 2.6866667]`.

Remaining divergence: the Ape's `at` is `mix(0.25, 1.15, lying)` and `lying` (`v_spring.y`) is not
published, so only its standing value is exact. It is moot while daze is unported, because the Ape
passes mood 0.0 and can only draw the daze stars.

## 3. Mage staff

Bundle (`c3:22213`, `shape == 21` weapon branch): `vec2 w = rot(g - HAND - vec2(0.25, 0.0),
-1.45 + 0.4 * raise - pose.y * 0.3);` with `raise = pose.w`, and no `held.x` lean. The extracted
geometry is the branch at rest, i.e. already turned `-1.45` about `HAND + (0.25, 0)` (the note in
`assets/data/unit-geometry.json`).

Production status: `motion_part::part` turns every `PartKind::Weapon` about `HAND` by
`weapon_lean()`, which is the wrong pivot and the wrong angle for the Mage staff, and `Part`
carries one `turn` only. `raise` is the signature channel `v_pose.w`; `SnapMotion` publishes it
only as the Giant's `giant_windup`, so the exact angle is not reconstructible for the Mage. A
partial port (suppressing the lean and applying only `-0.3 * attack`) would still be wrong while
casting, so it is not implemented. Exact blocker: missing `v_pose.w` for the Mage plus the
single-turn `Part`.

## 4. `daze` channel (`v_pose.z`)

Bundle: reachable. `writeUnits` aliases `stun: B` (`c3:25831`), computes
`Qt = clamp((B[i] - 0.15) / 0.35, 0, 1)` (`c3:26169`) and writes `v_pose.z = Qt` (`c3:26291`).
`beanFace` reads it as `daze`: it forces the eyes open (`closed = daze > 0.2 ? 0.0 : ...`), draws
the spinning rings instead of the pupils, and changes the mouth; `moodMarks` draws three circling
stars when `daze > 0.2`.

Production status: the sim has `u.stun`, but `SnapMotion`/`Motion` publish no daze, and the rings,
stars and mouth branch are extra ink the layer-transform model does not express. Porting exactly
means a new snapshot field plus new face geometry, so it is not bounded; recorded in PARITY section
7 and 9 rather than invented.

## 5. Brow tilt (`eye.brow`)

Bundle: the `beanFace` brow is extra ink drawn per eye when `!zombie && (angry > 0.2 || scared >
0.2)`, with `tilt = (angry > scared ? 1 : -1) * 0.16 * s` and a segment whose endpoints move by
different amounts. The only extracted brow layers are the Boar's, Ape's and Piranha's own
brush-specific strokes; the Boar's brow endpoints shear by `0.04 * angry` and `0.07 * angry`, the
other two are static.

Production status: `Part` can express a turn, a shift and a scale, not a segment whose two ends
move differently, and the humanoid brow is a separate stroke with no layer at all. No exact
bounded mapping exists; recorded plainly.

## 6. Pupil aim claim

Verified: `mood_marks::face_part` already implements `pr = rr * (0.5 - 0.28 * scared)`,
`min(pr, h * 0.8)` and the pupil shift `(0.7 * r0 * (rr - 1), 0.7 * r0 * rr * h * sin(aim))`,
which is the bundle formula in pupil-radius units (`r0` is the pupil's own drawn radius). The eye
white height is the only term that was missing, and item 1 adds it. `mood_face` pins the aim shift,
the frightened shrink and shift and the angry lid. No further change.

## Changed files, exact `wc -l`

| File | Lines |
|---|---|
| `src/visuals/mood_marks.rs` | 144 |
| `src/visuals/mood_marks_draw.rs` | 146 |
| `src/visuals/layer_rules.rs` | 43 |
| `src/visuals/draw.rs` | 195 |
| `src/visuals/tests/mood_face.rs` | 98 |
| `src/visuals/tests/mood_gaps.rs` (new) | 107 |
| `src/visuals/tests/layers.rs` | 94 |
| `PARITY.md` | 303 |

Every file is under the 200-line cap.

## Fail-on-old and restore evidence

`sha256` before the change (and after restoring the old files mid-sequence, byte-identical):

```
a564d265f518d9eccd34c349040fbc2eb52f5b56e4d46166d766e788526088be  src/visuals/mood_marks.rs
c6a8577834280b534e174a98a6286e4c47fa1d3152e1cfdfb1b1da4a3162912a  src/visuals/mood_marks_draw.rs
cb798f809497c44f34b32fa2f7cdd17561c4f265e40f0de84c6bb20d215b6fd0  src/visuals/layer_rules.rs
ee72e68f2801006c4b6bc477ffd9f973d74b48ec4ba3f6e0b987254144652e85  src/visuals/draw.rs
```

After the change:

```
99e58c23a12e70528a01f9c6bfc21dd2a961ee07d65990472e52f95c1f3a4cea  src/visuals/mood_marks.rs
189d53e9b64e62267e59c45928eb3165c660059820315c81e250f5ca76aa015d  src/visuals/mood_marks_draw.rs
377a094715c809a46b603fd59bd44786e67604ba3f11912478451304ba476a70  src/visuals/layer_rules.rs
531ebf0c36914563bd76cab2ae2a5be382bd20ddf5aa5ad2e2c8fc6318b479a9  src/visuals/draw.rs
```

The red run (before implementation, same test file) ended:

```
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1894 filtered out
brush 2: rest/scared eye height 0.7999946, want 0.48000002 (squint 0.4)
brush 8: drop moved [0.0, 0.0] from the bean, want [0.0, 2.6866667]
```

Restoring the old files reproduced the recorded hashes exactly; re-applying the new ones gave the
hashes above and `test result: ok. 2 passed`. (The second old-code run is a compile error because
the updated `mood_face` test calls the new three-argument `face_part`; the behavioural red is the
first run, captured before that test edit.)

## Targeted runs

- `cargo test --lib visuals::tests::layers`: 147 passed, 0 failed, 3 ignored.
- `cargo test --lib battle::field`: 22 passed, 0 failed, 1 ignored.
- `cargo test --lib sim::determinism_tests`: 1 passed, golden unchanged.
- `cargo fmt --check`: clean. `cargo clippy --all-targets`: clean, zero warnings.

The full gate (`scripts/gate.sh`) was not run, per the brief, and is left to the coordinator.
