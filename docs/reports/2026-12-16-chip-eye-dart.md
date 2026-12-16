# 2026-12-16 — F4 resolved: the Mythical chip pupil is a port artifact, not what the bundle draws

Brief: `docs/briefs/2026-12-16-chip-eye-dart.md`. Read-only: no source edits, no captures, no cargo,
no commits. Calculations are `bun` scripts over the extracted bundle and the shipped geometry; the
reference eye was measured from the existing `docs/research/screens/kit-2026-12-13/palette-mythical.png`
(2x, 2560x1440) with `ffmpeg` to raw RGB plus a `bun` pixel scan. Scratch files live in the approved
temp dir, not the repo.

## Verdict first

**Mismatch. The top-edge pupil on the Mythical chip is a port artifact.** The bundle's palette chip
is not drawn by the live unit shader at all: it is a pre-rendered sprite sheet (`tool@1x.webp`) whose
baked pupil sits essentially centred (measured 0.45 px below the eye-disc centre at 2x = **0.22 px
down at 1x**). Our chip draws the Giant live, every frame, with `Motion::REST` (seed 0, time 0), and
the row-39 Y-hash fix moves that live pupil **0.92 px up at 1x**, to 0.61 px above the disc centre.
The new top-edge look is the opposite of the bundle's near-centred look; the pre-fix (old-Y) render
was actually the closer one (0.32 px down).

Root cause is not the Y constant itself (that constant is correct — the bundle shader really uses
`24634.6`). It is that our `pupil_part` applies the look with the **opposite sign** to the shader and
the authored rest pupil is mirrored about the eye centre. At seed 0 / time 0 the old hash happened
to nearly cancel the error; the correct Y hash exposes it. The same sign issue affects Giant battle
eyes; they are not on the chip's seed/time.

## 1. What the bundle actually draws for `.tool .unit-icon`

The chip icon is a CSS `<span>` with a **static background image**, not a canvas or a live shader draw:

- `docs/research/assets/1ba73cf.js:3` (CSS, offset 3547): `#battle-draw .unit-icon{background-repeat:no-repeat;display:inline-block;…}` and
  `#battle-draw .tool .unit-icon{flex:none;height:38px;margin:-3px -6px;width:46px}`.
  No runtime drawing surface is attached to it.
- `docs/research/assets/c3e6031.pretty.js:16460-16467` — slot table: `l = {name:"tool", w:34,h:32,mx:6,my:3,brushes:true}`, `v=[l,h,f,m]`, `y=[1,2,3]`.
- `docs/research/assets/c3e6031.pretty.js:16468-16477` — `function x(slot,t)` returns
  `/battle-draw/icons/<slot.name>@<t>x.webp` (e.g. `tool@1x.webp`).
- `docs/research/assets/c3e6031.pretty.js:16612-16634` — `function _(t,slot)` builds
  `'<span class="unit-icon" … style="background-image: -webkit-image-set(' + y.map(t => "url(" + x(slot,t) + ") " + t + "x") + … + ')"'
  with `background-size: (slot.w+2mx)*12 px × …` and `background-position` from the brush index `e`.
  The brush index only selects a **cell of the sprite sheet**; no shader uniform is written.

So there is **no runtime `seed`, `time` or `dart_seed` for the chip**. The sprite is baked offline from
the same unit fragment program (the program's own header says the variant with none of `DRAW_UNITS` /
`DRAW_EFFECTS` draws "all of it" for the icons — `c3e6031.pretty.js:22209`, shader-string intro).
The generation uniforms are not present in the extracted bundle; only the baked pixels are.

### The bundle's `eyeDart` and pupil placement (for the record)

Extracted from the GLSL string embedded at `c3e6031.pretty.js:22209` (line numbers below are inside
that shader source; the brief's `c3:2299-2306` / "shader lines 2714-2721" map to this same function
and the pupil draw):

- `c3e6031.pretty.js` shader lines **25025-25032** — `vec2 eyeDart(float s)`:
  `t = u_time*EYE_DART_RATE + 0.45*sin(u_time*0.37 + s*6) + s*10`; `k=floor(t)`;
  `move=smoothstep(0,EYE_DART_SNAP,fract(t))`; `from/to = vec2(fract(sin((k[-1])*12.9898 + s*78.2)*43758.5), fract(sin((k[-1])*39.346 + s*11.1)*24634.6)) - 0.5`;
  `return mix(from,to,move)*vec2(EYE_DART_X,EYE_DART_Y)`.
  **X uses `43758.5`, Y uses `24634.6`** — our row-39 fix is correct against the bundle.
- shader lines **25137-25154** — `vec2 hc = mix(vec2(0.3,-2.22), vec2(0.62,-2.45), eating)`;
  `vec2 f = (gb-hc)/GIANT_HEAD`; `vec2 e = f - vec2(0.02,-0.12)`;
  `vec2 look = mix(vec2(0.1,0.03)+eyeDart(more.y), vec2(0.12,0.15), eating)`;
  `paint(acc, sdCircle(e - look, undead?0.07:mix(0.15,0.075,eating)), INK, faa)`.
  The pupil disc is centred at `e == look`, i.e. at **`+look` from the eye-disc centre**, in the
  face frame scaled by `GIANT_HEAD = 1.25`.
- The compiled WGSL in `docs/research/assets/fbb34fa.js` confirms both constants and both placements:
  extracted lines 15891-15921 (`eyeDart`) and 16403-16420 (`look_1 = mix(vec2(0.1,0.03)+eyeDart(more.y), vec2(0.12,0.15), eating)`, `sdCircle(e_2 - look_1, …)`).
- Inputs: `u_time` is global; `more.y` is the per-unit seed written into the instance record
  (`c3e6031.pretty.js:27701` writes `8192*t.seed[s]`, and the `more` texel is fetched in the vertex
  shader at `c3e6031.pretty.js:22207`, shader `v_more = texelFetch(u_poses, at+ivec2(2,0),0)`).

## 2. What ours does for the chip

- `src/ui/palette/chips.rs:64-73` — `chip_interior` calls `canvas(chip::chip_shape_for(brush, (rect[2],rect[3]), selected))`
  for every chip, every frame. `src/ui/theme.rs:115-116` — chip is **42x38** at 1x; `src/ui/chip.rs:21-28`
  — art side `min(42,38)-2*4 = 30`, fit box `(38,30)`.
- `src/ui/chip.rs:66` — `unit::draw(&mut sh, brush, centre, fit_box(size), tint(brush.color))`.
- `src/ui/chip/unit.rs:14-34` — `fit_loops(...)`, then `visuals::draw_unit_pose(..., Pose::Rest, ..., Motion::REST, ...)`.
  **`Motion::REST` means `dart_seed = 0.0`, `time = 0.0`** (`src/visuals/motion.rs:115-135`), fixed for
  every editor frame. So the chip draws the live Giant eye at the same beat forever.
- `src/visuals/draw.rs:28-35` — the `eye.pupil` layer of `BrushId(19)` (Giant, `src/data.rs:161-168`)
  takes `giant_eye::pupil_part(m)`.
- `src/visuals/giant_eye.rs:69-86` — `eye_dart` matches the shader formula and uses `HASH_X=43758.5`,
  `HASH_Y=24634.6` (`:48-61`). `src/visuals/giant_eye.rs:99-116` —
  `pupil_part` shift is `(REST_LOOK - look) * GIANT_HEAD`, i.e. **-look*GIANT_HEAD**.
- `tools/geom/eyes.ts:75-81` and `assets/data/unit-geometry.json` — the authored `eye.disc` centre is
  `[0.325,-2.37]` (= eye frame origin `hc + (0.02,-0.12)*GIANT_HEAD`) and the authored `eye.pupil`
  centre is `[0.2,-2.4075]` = disc centre **minus** `REST_LOOK*GIANT_HEAD = (0.125,0.0375)`.
  The shader places it at disc centre **plus** `look*GIANT_HEAD`. The authored rest pupil and the
  part transform are both mirrored relative to the shader.
- Fit scale: silhouette `w=2.2375, h=2.8597` (from `assets/data/unit-geometry.json`, Giant), ratio
  0.782 < `WIDE_ASPECT`, so `src/ui/chip.rs:129-133` gives
  `scale = min(38,30)*FIT/h = 30*0.78/2.8597 = 8.1827 px per body radius` at 1x.

## 3. Expected pupil look offsets, both Y constants, seed 0 / time 0

At seed 0, time 0: `t = 0`, `k = 0`, `move = smoothstep(0,0.07,0) = 0`, so the `from` hash is used
and the `to` hash (`sin(0)=0 → fract(0)=0`) is not reached.

| | old `43758.5` | corrected `24634.6` |
|---|---|---|
| Y hash at `v=-39.346` | `fract(sin(-39.346)*43758.5)=0.119016` | `fract(sin(-39.346)*24634.6)=0.682352` |
| dart (face units) | `(-0.088677, -0.060957)` | `(-0.088677, +0.029176)` |
| `look = (0.1,0.03)+dart` (face) | `(0.011323, -0.030957)` | `(0.011323, +0.059176)` |
| `look*GIANT_HEAD` (body radii) | `(0.014154, -0.038697)` | `(0.014154, +0.073970)` |
| bundle pupil offset from disc centre | `( +0.116, -0.317 ) px` @1x | `( +0.116, +0.605 ) px` @1x |
| our `pupil_part` offset from disc centre | `( -0.116, +0.317 ) px` @1x | `( -0.116, -0.605 ) px` @1x |

(face +y is down; px at 1x = body radii × 8.1827.)

- Corrected minus old Y: `ΔlookY = +0.090134` face units = `+0.112667` body radii =
  **`+0.922 px @1x` for the shader, and `-0.922 px @1x` (up) for our port** because of the sign flip.
- Disc radius `0.31*1.25*8.1827 = 3.171 px`; pupil radius `0.15*1.25*8.1827 = 1.534 px` at 1x.
  With the new hash our pupil centre is 0.61 px above the disc centre, leaving ~1.0 px of white
  above it: that is the "partly against the outline" look in `zoom-mythical-eye-new.png`.
- At the old hash our pupil was 0.32 px below centre; `zoom-mythical-eye-old.png` indeed shows it
  centred. So the visible change in sweep4 is entirely the Y-hash step amplified by the sign error.

### Reference measurement

From `docs/research/screens/kit-2026-12-13/palette-mythical.png` (the 4th Mythical chip, the brown
one-eyed club creature = Giant), 70x70 crop at (1045,1305), 12x zoom and raw-RGB scan:

- white eye-disc region bbox x=35..46, y=23..34, geometric centre **(40.5, 28.5)** at 2x;
- dark pupil centroid **(40.59, 28.95)** at 2x;
- pupil is **+0.09 px right, +0.45 px down** at 2x, i.e. **+0.045 px right, +0.225 px down at 1x**.

That is a centred, slightly-low pupil. It is close to our **old** render (+0.317 px down) and far
from our new one (-0.605 px up): vertical mismatch **0.83 px @1x**. A shader-faithful placement
(new Y, `+look*HEAD`) would be +0.605 px down, mismatch 0.38 px; the residual is consistent with the
sprite having been baked at a fixed build-time seed/time whose lookY is near zero (many seed/time
pairs give `lookY ≈ 0.02` face units; e.g. seed 21/time 0 gives 0.0233, seed 6/time 1 gives 0.0236).
The exact generation seed/time is **not in the bundle**, so it cannot be quoted; the defensible
statement is "baked near-rest, no runtime seed/time".

## 4. Reachability and size

The chip is on the normal path in **every editor frame**: `chip_row → chip_interior → chip_shape_for → unit::draw → draw_unit_pose(..., Motion::REST)`.
No frame-varying time enters it, so the artifact is stable, not a flicker. The sprite is 46x38 CSS
cells; our logical chip is 42x38 with 8.18 px per body radius. One pixel here is ~12% of the eye
disc radius, which is why a sub-pixel hash change reads as a clear top-edge pupil at 1x.

## 5. Verdict, exact fix, failing test

**Verdict: mismatch — port artifact.** Not "bundle-exact". The bundle chip has no live dart; its
baked pupil is centred. Our chip has a live dart at seed 0/time 0 and, after the correct Y-hash fix,
places the pupil 0.92 px higher than before, at the top edge. Keep `HASH_Y = 24634.6`; do not revert
the hash.

**Exact fix (root cause, restores shader fidelity everywhere):**

1. `tools/geom/eyes.ts:80` — author Giant `eye.pupil` at `[0.45, -2.3325]` (disc centre `[0.325,-2.37]`
   plus `REST_LOOK * GIANT_HEAD = (0.125,0.0375)`), and regenerate `assets/data/unit-geometry.json`
   with `tools/geom/gen.ts`. Update the comment at `tools/geom/eyes.ts:75-77` to say the pupil sits
   at `+look*GIANT_HEAD` from the disc centre.
2. `src/visuals/giant_eye.rs:99-116` — change `pupil_part` shift from
   `(REST_LOOK.0 - lx, REST_LOOK.1 - ly) * GIANT_HEAD` to
   `(lx - REST_LOOK.0, ly - REST_LOOK.1) * GIANT_HEAD` (i.e. `+dart*HEAD`), and fix the doc comment at
   `:97-98`. Then the drawn pupil = disc centre + `look*GIANT_HEAD`, exactly the shader's
   `sdCircle(e - look)` placement for every seed/time, including the chip at 0/0. The chip pupil
   moves from -0.605 px (up) to +0.605 px (down) relative to the disc centre, matching the bundle's
   near-centred sprite far better than today.

A chip-only alternative that merely skips the dart is **not sufficient**: with the current mirrored
authored pupil, no dart leaves the pupil at (-1.02 px, -0.31 px) from the disc centre, still not
centred. Do not apply that as the fix.

**Failing test today** (add to `src/visuals/tests/giant_eye.rs`; it fails on current source and passes
after the fix):

```rust
#[test]
fn chip_rest_pupil_sits_where_the_bundle_draws_it() {
    use super::super::{GIANT_HEAD, REST_LOOK, pupil_part};
    use crate::visuals::Motion;
    // c3 shader 25137-25154: pupil centre = eye centre + look * GIANT_HEAD.
    // Authored rest pupil is at eye centre - REST_LOOK * GIANT_HEAD; the part
    // transform must therefore carry it by +look*GIANT_HEAD overall.
    let (dx, dy) = eye_dart(0.0, 0.0);
    let look_y = REST_LOOK.1 + dy;              // 0.059176 at seed 0, time 0
    let p = pupil_part(&Motion::REST);
    let drawn_y = -REST_LOOK.1 * GIANT_HEAD + p.shift.1;
    assert!(
        (drawn_y - look_y * GIANT_HEAD).abs() < 1e-4,
        "chip pupil {drawn_y} body radii, bundle {}",
        look_y * GIANT_HEAD
    );
    assert!(drawn_y > 0.0, "chip pupil must sit below the disc centre, not at the top edge");
}
```

Today `drawn_y = -0.07397` body radii, expected `+0.07397`; both assertions fail. (Import
`GIANT_HEAD` from `super::super::giant` if the test module does not re-export it.)

## 6. Do Giant scenes use the same seed/time?

**No, on both sides.**

- Bundle battle: `eyeDart(more.y)` with `u_time` global and `more.y` the per-unit seed `t.seed[s]`
  (`c3e6031.pretty.js:27701`, shader 25153; WGSL 16404). Every Giant is on its own beat.
- Ours battle: `src/sim/snapshot_rebuild.rs:81-82` publishes `time: w.time` (live sim time) and
  `dart_seed: (DART_SPREAD * i as f32).det_fmod(1.0)` with `DART_SPREAD = 0.618034`
  (`:17`), a deterministic golden-ratio spread rather than the bundle's `t.seed[s]`; it reaches
  `pupil_part` through `src/battle/field.rs:173` and `src/visuals/giant_eye.rs:91`.
- Chip: `Motion::REST`, seed 0 / time 0 (`src/visuals/motion.rs:125-126`).

So the chip sits at the fixed `k=0, move=0` hold point, the only place where swapping the Y hash
purely flips one hash value; battle units are at arbitrary beats/seeds, so their pupils shift at most
a couple of pixels in the sweep4 stills. That is why F4 saw a big chip change and only small Giant
scene changes. It also means the battle-eye direction has the same sign issue as the chip; fix 2
above corrects both.

## Limitations

- The icon sprite-sheet generation code and uniforms are not in the extracted bundle; the bundle
  chip's exact build-time seed/time is inferred from the baked screenshot, not quoted from source.
- The reference pupil centroid is measured from one 2x screenshot; the 0.45 px value is good to
  roughly ±0.1 px at 2x. The sign and the ~0.83 px chip-vs-reference gap are robust to that.
- No source was edited, no capture taken, no build/gate run, nothing committed or pushed.
