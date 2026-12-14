# 2026-12-14: the skeleton's cage and eye, against the shader

Read-only audit. No source edit, capture, cargo or build.

## The bundle (`c3e6031.pretty.js:22213`)

All the constants below are declarations in the shader string on that physical line.

```glsl
const int SKELETON_GAPS = 3;
const vec2 SKELETON_CHEST = vec2(0.02, -0.86);
const float SKELETON_RIB = 0.21;
const vec2 SKELETON_GAP = vec2(0.32, 0.06);
const float SKELETON_SPINE = 0.06;
const float SKELETON_CURVE = 0.35;
const vec2 SKELETON_FLANK = vec2(0.0, -0.85);
const float SKELETON_FLANK_SCALE = 1.5;
const float SKELETON_SWEEP = 0.3;
const float SKELETON_INK = 0.05;
const vec3 NECRO_EYE = vec3(0.72, 0.42, 1.0);
const vec3 SOCKET = vec3(0.1, 0.06, 0.12);
```

The `if (skeletal)` branch at `:22213` builds `gaps` as a union of `sdBox(...) - 0.03` (rounded
boxes, 0.03 grown). Upright: for `k = 0..2` the box centre is
`vec2(SKELETON_SPINE + gap.x, SKELETON_CHEST.y + k * SKELETON_RIB)` and its half-size
`gap = vec2(SKELETON_GAP.x * (1.0 - 0.12 * k), SKELETON_GAP.y)`, read in the sheared frame
`q = vec2(side, r.y - SKELETON_CURVE * side)` with `side = abs(r.x - SKELETON_CHEST.x)`.

- Rib count: 3 rows each side of the spine; 3 gaps along a flank for a side-on brush.
- Taper: half-width 0.32, 0.2816, 0.2432 radii, i.e. 12% per row down. Flank taper is
  `1 - 0.1 * abs(at) / SKELETON_RIB` on top of `SKELETON_GAP.x * SKELETON_FLANK_SCALE * 0.75`.
- Cage width: gap outer edge at side `0.06 + 2 * 0.32 + 0.03` = 0.73 radii at the top row,
  giving 1.46 radii across; lower rows 0.6532 and 0.5764 per side (0.03 is the round).
- Cage height: row centres at `r.y = -0.86 + k * 0.21 + 0.35 * side`, gap half-height 0.06, so
  the top row sits about -0.84 to -0.62 radii with the outer edge drooped 0.26 radii.
- Side-on: gap centres at `at = -0.315, 0, 0.315` radii about `(0, -0.85)`, half-heights
  0.306, 0.36, 0.306 before the 0.03 round (0.336, 0.39, 0.336 drawn), swept back 0.3 radii per
  radius down. `SKELETON_INK` 0.05 is the ink band;
  a rider (`sh == 18`) gets no gaps. Hole is `clamp(0.5 - gaps / aa) * bone`, i.e. it erases only
  where the colour is the unit's own.

The eye is `beanFace` at the same line: `float er = 0.3 * s` (`s = 1`), `rr = er` for a plain
bean, `vec2 c = vec2(0.28 + side * 0.38, EYE_Y)` with `EYE_Y = -1.66`, so centres
`(-0.10, -1.66)` and `(0.66, -1.66)`; `e = sdEllipse(g - c, vec2(rr, h))` with
`h = rr * (1 - min(0.7, squint * (1 - scared) + 0.4 * angry))`, i.e. a circle r 0.3 at rest;
`white = e + 0.09 * s * INKW` is the shrunken eye, radius 0.21. For a skeleton the white is
`SOCKET`, and the pupil is `max(sdCircle(g - c - vec2(rr * 0.15, 0.0), rr * 0.28), white)` in
`NECRO_EYE`: offset 0.045 radii, radius 0.084 radii, from the face radius `rr = 0.3`, clipped to
the eye white.

## Ours

`tools/geom/skeleton.ts:20-37` declares exactly the same ten `SKELETON_*` numbers. `:53-95` builds
the same sheared boxes, including `ROUND = 0.03` at `:39`, `w = GAP.x * (1 - 0.12 * k)` at `:77`,
the flank taper at `:56-63`, and the same `min`/`neg` union at `:98-102`. `:119-131` cuts those
boxes from the body and draws the `SKELETON_INK` band. The generated SDF in
`assets/data/unit-geometry.json` carries those numbers verbatim, e.g. Soldier's first upright box
is `c [0.38,-0.86]`, `h [0.32,0.06]`, `round 0.03`, with affine `m [1,0,-0.35,1]`, `d [-0.02,0.007]`.
`SIDE_ON` (`Boar, Rat, Ant`) and `NO_CAGE` (`Cavalry`) at `:48-50` match the shader's `sh` list and
`if (sh == 18) gaps = 1e9`.

`tools/geom/shapes.ts:61-62` places the two bean eyes at `(-0.10,-1.66)` and `(0.66,-1.66)`,
r 0.3; `tools/geom/layer_parts.ts:21-26` takes in the 0.09 ink ring, so the drawn white loop is a
circle r 0.21 at each of those centres. `src/visuals/skeleton.rs:19-25` sets `SOCKET`,
`NECRO_EYE`, `PIN_R = 0.28`, `PIN_AT = 0.15`; `:44-53` applies the two colours; `:103-125` builds
the pupil from the eye's own loop (`centre_half`), at `rr * PIN_AT` and radius `rr * PIN_R`,
with `rr = 0.21` read from that white loop (a 12-gon rather than a shader circle).

## Comparison

- **Cage: same rule, same numbers.** Rib count, taper, spine offset, chest, curve, flank, sweep,
  ink and the 0.03 rounding all transcribe exactly. The only difference is the one already in the
  row: filling with even-odd holes shows what was painted under the body, while the shader's erase
  shows the background. `bone` masking is not reproduced either: ours cuts the cage wherever the
  body is, including over kit, but the shader cuts only where the accumulated colour is the unit's
  own. Both are compositional limits of `rune::Shape`, not geometry changes. At 1280x720 the gap
  shape and position are the same.
- **Eye white: same rule, same numbers.** r 0.21 circle at each centre, `SOCKET` (0.1,0.06,0.12)
  for the white, `NECRO_EYE` (0.72,0.42,1.0) for the light. Exact.
- **Pinprick: wrong base radius, correct fractions.** `PIN_R = 0.28` and `PIN_AT = 0.15` are the
  shader's numbers, but `rr` is the eye **white** radius 0.21, not the face radius 0.3. So the
  effective radius is `0.21 * 0.28 = 0.0588` body radii instead of `0.3 * 0.28 = 0.084`, and the
  offset is `0.21 * 0.15 = 0.0315` instead of `0.3 * 0.15 = 0.045`. The radius is 30% short; the
  offset is 0.0135 radii short. At a Soldier/Necromancer radius of 8.63 px those are 0.507 px vs
  0.725 px radius (0.22 px short, 0.43 px across) and 0.272 px vs 0.388 px offset (0.12 px short).
  Both are sub-pixel at 1280x720, so the pinprick reads as a dot in the right place; "exact" is
  still the wrong word. Shader clips the pin to the eye white; ours does not, but the pin is well
  inside the white in both, so that changes nothing.
- **Risen beast and Giant eyes: a real colour mismatch.** The shader's animal face branches use
  `undead ? vec3(0.95, 0.94, 0.77) : IVORY` for the disc and omit the pupil when risen; `skeletal`
  is only read inside `beanFace` and the cage branch. Our `eye_colour` (`skeleton.rs:44-53`, called
  from `draw.rs:145`) applies `SOCKET`/`NECRO_EYE` to `eye.disc`/`eye.pupil` on every skeletal
  brush. So a raised Boar gets a dark disc (r 0.235 radii, 3.16 px at radius 13.44) and a purple
  pupil where the reference paints a milky eye and no pupil; a raised Giant's disc is r 0.3875
  radii, 7.36 px at radius 19. This shows at unit scale.

## Verdict for row 84

`differs` stands, but the current justification is wrong about the reference. The cage is a
transcription, not an approximation, and the pinprick fractions are right; what is wrong is the
base radius fed to them, plus an eye-colour rule applied to brushes whose shader face never reads
`skeletal`. Proposed replacement text:

```
| 84 | Skeleton rib cage and eye | differs | `visuals/skeleton.rs:19-25`, `:44-53`, `:86-94`, `:103-125`, `draw.rs:140-155`, `tools/geom/skeleton.ts:20-131` | `c3:22213` (`SKELETON_*`, `beanFace`, `skeletal` branch), `:18439`, `:26286` | cage SDF is exact: 3 gaps/side, 12% taper, gap half-size 0.32 x 0.06, spine 0.06, chest (0.02,-0.86), rib 0.21, curve 0.35, flank/sweep/ink/round agree; eye white r 0.21 at (-0.10,-1.66)/(0.66,-1.66) and SOCKET/NECRO_EYE exact. Pinprick uses white r 0.21 instead of face r 0.3: radius 0.0588 vs 0.084 and offset 0.0315 vs 0.045 body radii (0.22 px / 0.12 px at radius 8.63), sub-pixel at 1280x720. Risen beast/Giant eyes take SOCKET/NECRO_EYE where the shader uses milky undead disc and no pupil, visible at unit scale. Gaps still show the body under them (no erase op) |
```
