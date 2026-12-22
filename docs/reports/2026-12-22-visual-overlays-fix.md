# Visual overlays fix — sickly buboes

Base `273a562` on `fix/perfection-pass`. New helper module plus field.rs call and tests.

## Bundle verification

`docs/research/assets/c3e6031.pretty.js` line 22213 (DRAW_UNITS, bean): sickly branch:

```
if ((v_shape & 256) != 0 && acc.a > 0.0) {
  vec3 c = acc.rgb / acc.a;
  float skin = 1.0 - smoothstep(0.14, 0.24, length(c - v_color.rgb));
  vec2 cell = floor(pu / 0.62);
  vec2 h = fract(sin(vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)))) * 43758.5453);
  float spot = sdCircle(pu - (cell + 0.25 + 0.5 * h) * 0.62, 0.09 + 0.07 * h.x);
  float a = (h.y > 0.45 ? 1.0 : 0.0) * clamp(0.5 - spot / aau, 0.0, 1.0) * skin;
  acc.rgb = mix(acc.rgb, mix(v_color.rgb * 0.35, vec3(0.3, 0.12, 0.28), 0.55) * acc.a, a);
}
```

`pu = v_local * UNIT_EXTENT` (body radii, origin quad centre), `aau` anti-alias unit. Body lift `BEAN_LIFT = 1.345` (port `frame.rs`).

## Kindled

Bundle publishes `kindled` into snapshot (line 17991) and uses it for archer arrow alight (line 22397) and auto-extinguish in water (line 870). Bundle draw does NOT tint kindled bodies; no body visual. Per brief, no kindled tint/overlay implemented; no snapshot field added. Report plainly: kindled is a projectile/state flag, not a body visual in the bundle.

## Implementation

- `src/visuals/sickly.rs` (118 lines): `overlay(shape, feet, facing, quad, body, plague)` builds the same grid spots in body-radii space, gated on plague, hash floor-fract to match GLSL. Instead of appending opaque circles it splices `Op::FillCompound` buboe fills into `shape.ops` immediately after the body fill.
- `src/visuals/sickly_mask.rs` (112 lines): the mask helpers. `body_op` takes the largest fill (flat or gradient) within two body radii of this unit's expected body centre, because the field shape holds every unit drawn so far, and `clears` keeps a spot only when its centre is inside the body's even-odd outline and no contour edge is within its radius (shrinking the radius until it fits).
- `src/battle/field.rs`: one call after `draw_unit_pose`, gated by `u.plague`.
- `src/visuals/tests/sickly_overlay.rs` (173 lines): three tests registered in `tests/layers.rs`. The plague test proves the fills are a pure insertion directly after the body, every buboe point is inside the body outline, and a later eye/kit fill still paints after them; a third test puts a larger fill elsewhere first and checks the mask still picks this unit's body.

## Approximation and divergence

The bundle masks per pixel by colour (`skin = 1 - smoothstep(0.14, 0.24, length(c - v_color.rgb))`) and blends `mix(acc.rgb, dark * acc.a, a)`, inside the body pass. A vector shape has no per-pixel colour, so this is approximated structurally: clip to the body outline, and insert under every later layer so eyes, pupils, kit and ink rims still paint over the buboes. The analytic edge ramp is left to fill antialiasing, and a buboe on body texels shaded away from `v_color` still draws where the shader would fade it. Interior spots stay opaque (`a = 1`), which matches the shader where `skin = 1` and the spot is solid.

## Fail-on-old

Temporarily restored the pre-fix overlay (opaque circles appended at the end, no mask). `plague_buboes_are_masked_to_the_body_and_painted_under_later_layers` panicked: `plague inserted nothing among the original ops`. Restored; sha256 before and after both `3018cd955f38e1e45b6241469541a840f9faa61182f02f146a0991c81e5ce3c3` (byte-identical).

## Tests

`cargo test --lib sickly_overlay`: 3 passed. `cargo fmt --check`: clean (whole tree).

## Line counts

- src/visuals/sickly.rs: 118
- src/visuals/sickly_mask.rs: 112
- src/visuals/tests/sickly_overlay.rs: 173

Full gate left to coordinator. Sim digest: draw-only, no snapshot change; unchanged.