# 2026-12-14 — is the katana's weight divergence real?

## Bundle (c3e6031.pretty.js, line 22213, beanWeapon shape 46, Ninja)

Blade, in body radii, at rest (angle -0.75 about the hand; `w = rot(g - pivot, angle)`):

- steel core: `inked(acc, max(sdSegment(b, vec2(0.14, 0.0), vec2(1.85, 0.0)) - 0.075, ...), STEEL, 0.05, aa)` → half-width **0.075 radii**.
- inner highlight: `paint(... sdSegment(b, vec2(0.2, -0.03), vec2(1.7, -0.03)) - 0.02 ...)` → half-width **0.02 radii** (sub-pixel).
- guard: `inked(acc, sdEllipse(w - vec2(0.1, 0.0), vec2(0.06, 0.2)), GUNMETAL, 0.04, aa)` → half-extents **(0.06, 0.2) radii**; across the blade (y) full extent **0.4 radii**.

Conversion at a Ninja's unit radius (8.63 px):

- blade steel core: 0.075 × 8.63 = **0.647 px** (under a pixel).
- blade highlight: 0.02 × 8.63 = **0.173 px**.
- guard across the blade: 0.4 × 8.63 = **3.452 px**.

Neither term is pose- or scale-driven: the width constants (0.075, 0.02, 0.06, 0.2) are literals in the SDF, and the only pose term is the swing angle and the `0.07 * x^2 / 3` curve on `b.y`. The smear is attack-only and does not change the resting blade width.

## Ours (tools/geom/shapes.ts, Ninja)

- blade: constant half-width **0.12 radii** (`add(T([0.6027, -0.9401], [1.7515, -1.9199], 0.12, 0.12), "katana.blade")`), measured from the built shape: loop 2.00–2.04 px, painted 2.35–2.38 px.
- guard: enlarged to **(0.08, 0.26) radii** ellipse (from the reference (0.06, 0.2)), painted 5.32 px across.

## Verdict

The divergence is real and stands: the reference's steel core is 0.647 px (under a pixel) at unit scale, while ours paints 2.35–2.38 px. PARITY row 118 rewritten with the exact constants, line, and conversions so the next reader can check it in one look. No geometry changed.