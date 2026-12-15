# Ice sheen audit, 2026-12-15

Question: row 57 records ice shading as differing because the sheen is banded to three alphas on
8 px cells, the lake has a separate tint, and the rim is not `smoothstep`. The renderer now has
`FillGradient`. Can those approximations be dropped rather than merely recorded?

Scope: read-only. No source edits, no captures, no cargo or build. Existing captures were read and
sampled. Paths relative to the repo root; `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 1. The bundle

The ice fragment shader is one string literal at `c3:22224`. Its constants and operations:

- Sheen field: `float sheen = sin((px.x - px.y * 0.6) * 0.045) * sin((px.x * 0.4 + px.y) * 0.013);`
- Sheen mix: `c = mix(c, vec3(1.0), 0.35 * smoothstep(0.55, 0.9, sheen));`
  Target white, ceiling 0.35, smoothstep edges 0.55 and 0.9. Widths: the two sines have periods
  `2*pi/0.045 = 139.63 px` along `(1, -0.6)` and `2*pi/0.013 = 483.32 px` along `(0.4, 1)`.
  Their product has period pi in each phase, so the bright-cross lattice has steps
  `(56.30, -22.52) px` for `delta(u) = pi` and `(116.93, 194.89) px` for `delta(v) = pi`.
- Land and lake: `vec3 land = vec3(0.87, 0.94, 0.98); vec3 lake = vec3(0.66, 0.84, 0.94);`
  `vec3 c = mix(land, lake, smoothstep(0.2, 0.8, t.b));` The tint key is the blue channel of the
  ice texture, a softened binary field of water under ice.
- Rim: `float rim = 1.0 - smoothstep(0.0, 1.6 * fw, r - 0.5);`
  `c = mix(c, vec3(0.5, 0.7, 0.84), 0.75 * rim);` with `fw = max(fwidth(r), 1e-4)` and
  `r = t.r + wob + 0.1`. Since the mask `r` crosses 0.5 over about one pixel, the rim is roughly
  a 1.6 px band just inside the sheet edge, max alpha 0.75, colour `(0.5, 0.7, 0.84)`.
- Sheet alpha: `float alpha = m * 0.96;`

The texture channel construction is `c3:24629-24727`: `pt` at `c3:24629-24644` is a 3x3 box
average; the class at `c3:24673-24693` creates `pass("ice")` and a linear `rgba8` texture;
`c3:24695-24728` uploads one texel per mask cell. `c3:24707-24708` sets red to `hp > 0 ? 1 : 0`
and blue to `e.level[o] >= r.d ? 1 : 0`, i.e. water level past the shallow threshold under the
ice cell. `c3:24709-24710` blurs both fields twice with `bt`, so `t.b` is a softened water-under
mask. `c3:24712-24719` fills green with the crack level
`(mt.a - hp)/mt.a + (hp < mt.b ? 0.05 : 0)`, clamped; `c3:24720-24723` writes the four channels
to bytes. The compiled WGSL in `docs/research/assets/fbb34fa.js:3` carries the same literals
(`0.045`, `0.013`, `0.55`, `0.9`, `0.87`, `0.94`, `0.98`, `1.6`, `0.75`).

## 2. Ours

`src/battle/terrain_ice_sheen.rs`:

- `:14-16` `sheen(x, y) = ((x - y*0.6)*0.045).sin() * ((x*0.4 + y)*0.013).sin()`, the bundle's
  field exactly.
- `:19-21` `sheen_mix = 0.35 * smoothstep(0.55, 0.9, sheen)`, the bundle's mix exactly.
- `:23-27` `SHEEN_MAX = 0.35`, `SHEEN_BANDS = 3`, `CELL = 8.0`.
- `:40-65` samples the field at 8 px cell centres, skips cells outside the mask and cells holed by
  a broken sheet, and sorts them into three bands. `:66-71` fills each band with white at alpha
  `(k + 0.5) / 3 * 0.35`, i.e. **0.0583, 0.1750, 0.2917**. `src/battle/terrain_bands.rs:39-42`
  maps a value to a band with `ceil(value/max * n)`, so band edges fall at mix 0.1167 and 0.2333.

`src/battle/terrain_ice.rs`:

- `:35-36` `ICE_LAND = (0.74, 0.87, 0.94)`, `ICE_LAKE = (0.66, 0.84, 0.94)`. The lake constant is
  the bundle's; the land is deliberately darker because `(0.87, 0.94, 0.98)` is nearly invisible
  on the white field (`:31-35`).
- `:83-101` lake tint from the under-water field, or a lake-flag inset when no water row exists.
- `:127-182` `ICE_TINT_BANDS = 8`; `lake_tint` runs the under-water mask into eight depth bands and
  fills each run at `smoothstep(0.2, 0.8, depth)`, colour `mix(ICE_LAKE, ICE_LAKE * (0.82,0.9,0.95),
  wear)`. So the key is the same as the bundle's, but quantised and wear-adjusted.
- `:120-124` rim: `line(sh, outer, 1.75, alpha(RIM, 0.85))` with `RIM = (0.5, 0.7, 0.84)` at
  `:44`. `src/battle/terrain_detail.rs:102-112` shows `line` is a flat `stroke_with(..., color)`;
  no falloff. The stroke is centred on the outline, so about 0.875 px lies outside the sheet,
  where the bundle's rim lies entirely inside.

The field values are therefore transcribed exactly. What is approximated is the *rendering* of a
continuous 2D field as flat fills.

## 3. What the renderer can and cannot do

Pinned Rune rev `a990f2b9ad5f2644a9b69ee7c245f4829a0343c5` (`Cargo.toml:32`):

- `crates/rune-core/src/shape/gradient.rs:188-201` provides `Gradient::linear(start, end, stops)`
  and `Gradient::linear_angle(angle, stops)`, the latter spanning the filled geometry's bounding
  box. `:212-231` provides `Gradient::radial(center, [rx, ry], stops)`, and `:284-303`
  `Gradient::rotated(radians, pivot)` sets ellipse rotation.
- `:6` caps stops at 64. `:249-257` clamps the sample position to `0..=1`; there is no repeat or
  mirror mode.
- `:363-398` exposes only fill methods, pushing `Op::FillGradient` or `Op::FillCompoundGradient`.
  `crates/rune-core/src/shape.rs:156-171,266` show `stroke`/`stroke_path` take a flat `Color`;
  there is no stroke-gradient op and no contour offset/inset primitive.
- Our only gradient use is `src/visuals/shade.rs:62-79` (`Gradient::linear_angle(PI, ...)`) applied
  via `fill_path_gradient_with` at `src/visuals/draw.rs:156-161`. So gradients exist, but as
  single-ramp fills, not as per-pixel shader blending.

Consequences:

1. **One gradient cannot draw the sheen.** The bundle's value is a product of two sines with
   different periods and non-orthogonal directions, then a smoothstep of that product. A linear
   ramp is a function of one coordinate; a radial ramp is a function of distance from one centre.
   Neither can be periodic in two directions, and there is no multiply/composite step in one fill.
   `linear_angle` is also bbox-relative, so it cannot follow a periodic field over a sheet.
   The three-band approximation is not the leftover of a missing gradient API; the field itself is
   the blocker.
2. **One gradient cannot draw the rim.** The rim follows the sheet's arbitrary contour and is a
   `smoothstep` over distance inside that contour. Gradient coordinates are bbox-linear/radial and
   strokes are flat-colour only.
3. **The lake tint cannot be one gradient either**, for the same mask-following reason. Its colour
   already matches; only the 8-band quantisation and wear tweak differ.

## 4. At 1280x720

Two existing captures were read and pixel-sampled. No new capture was taken.

- `docs/research/captures/2026-12-14/terrain-field-1x.png` is 1280x720. The ice strip spans about
  x=210..875, y=272..288. Row y=272 has base `(227,242,249)` with 8 px bars `(226,241,249)`
  repeating every 40 px, a 1-step difference. Row y=278 has base `(223,240,248)` and a brighter
  cross at x=260..266, `(232,244,250)`, a 9-step red difference. So the banding is measurable at
  1x: faint in most of the sheet, visible at a bright cross. The edges show no falloff: left edge
  x=200 at y=272 is `(232,244,250)` against `(227,242,249)` inside (5 red steps); top edge y=273
  at x=300 is `(229,242,249)` against `(223,240,248)` two rows in (6 red steps). The hard rim is
  visible as a one-pixel step, not as a graded band.
- `docs/research/captures/2026-12-13/crops/field-pass/terrain-water-ice-left.png` (700x500, from
  x=380,y=330) is useful but must be read carefully: the decorated strip with a dark outline and
  vertical bars at its top is **water** (row 56), not ice. The ice is the plain pale band around
  y=215..255, where no three-alpha stepping is discernible at that size. It does not contradict
  the 1x measurements above.

So at 1x the gap is small but real: 8 px steps of 1 to 9 eight-bit levels in the sheen, and a 1 px
rim step of 5 to 6 levels. This is consistent with the row being accepted by the rule, not with
the divergence being invisible.

## 5. Verdict and smallest change

The approximations cannot be dropped by substituting `FillGradient`. They are not forced by a
missing gradient primitive in general, but they are forced by the field geometry: a two-direction
periodic product, and a contour-following smoothstep, are not single-ramp fills.

If exactness is required anyway, the costs are:

- Sheen per bright cross: one elliptical radial gradient centred on the cross. Near a cross,
  `sin` is quadratic, and the level sets of the product are ellipses with singular scales
  `0.05253` and `0.01381 rad/px`; the major axis runs about 58.3 degrees from +x. The `s=0.55`
  contour is about 18.1 x 68.7 px (minor x major), and the `s=0.9` contour about 8.5 x 32.4 px.
  A ramp can be encoded in 9 stops at normalised radii
  `0, 0.471, 0.55, 0.63, 0.71, 0.79, 0.87, 0.94, 1.0` with white alphas
  `0.350, 0.350, 0.340, 0.305, 0.245, 0.166, 0.081, 0.021, 0.000`. This is a local quadratic
  approximation, not the exact sine product, and each lobe needs clipping to the sheet's even-odd
  outline and to its live cells. That is one `FillCompoundGradient` per lobe where the current code
  uses three flat fills total, plus new clipping code. It is not a smaller change than the banding.
- Rim: a 4-band inset approximation with 0.4 px steps. At distances 0.2, 0.6, 1.0, 1.4 px inside
  the edge, `0.75 * (1 - smoothstep(0, 1.6, d))` gives alphas `0.718, 0.513, 0.237, 0.032` in
  colour `(0.5, 0.7, 0.84)`. That is four ops per sheet and requires computing inset contours,
  which `Shape` does not provide. At 1x the visible rim is 5 to 6 eight-bit levels, so the win does
  not justify the machinery.

Recommendation: keep row 57 as an accepted divergence, with the numbers above replacing the bare
"shader limit" wording. The gap is understood and bounded, not a missing feature.

## 6. Proposed row 57 text

Table row:

`| 57 | Ice shading | differs | battle/terrain_ice.rs:43-109, terrain_ice_sheen.rs:14-72 | c3:22224, :24629-24727 | sheen field and mix transcribed exactly (two sines 0.045/0.013, 0.35*smoothstep(0.55,0.9)); drawn as 3 white alphas 0.058/0.175/0.292 on 8 px cells. Lake key is the same softened water-under mask, quantised to 8 depth bands, with land darkened to 0.74,0.87,0.94 against the bundle's 0.87,0.94,0.98. Rim is a flat 1.75 px stroke at 0.85, not a 1.6 px inward smoothstep at 0.75. Rune gradients are single-ramp fills, so a crossed-sine product and a contour rim cannot be one gradient; at 1280x720 the bands are 8 px steps of 1-9 eight-bit levels and the rim a 1 px step of 5-6 levels |`

Bucket entry in section 3:

`| 57 | differs | accepted by the rule | shader-only 2D field: the sheen is a product of sines with 139.6 px and 483.3 px periods and the rim follows the sheet contour, neither a single bbox gradient nor a stroke gradient in Rune. The three flat alphas, 8-band lake tint and 1.75 px flat rim stay; a per-cross radial gradient (18x69 px ellipse, 9 stops) plus clipping, and four inset rim strokes, would cost more ops than the current fills for a 1-9 level difference at 1x |`
