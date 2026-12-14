# Dragon horns — 2026-12-14

## What the bundle's head is

`docs/research/assets/c3e6031.pretty.js:22213`, inside `dragonBean`:

```
// The head: a long horned skull, its jaw hinged under it, gaping.
// (Its head drawn big: DRAGON_HEAD times its frame.)
vec2 h = rot(g - n2, -0.15 * jaws + 0.25 * lying + pitch) / DRAGON_HEAD;
float skull = smin(sdEllipse(h - vec2(0.12, -0.04), vec2(0.32, 0.24)), sdTaper(h, vec2(0.2, -0.02), vec2(0.82, 0.05), 0.2, 0.11), 0.1);
```

The skull is a single `smin(ellipse, taper)`. The taper runs from `(0.2, -0.02)` to `(0.82, 0.05)` — a snout that projects forward and slightly up, reading as a horned profile when seen small. There is no second `sdTaper`/`sdCircle`/horn op anywhere in the head block; the only other head geometry is the lower jaw `sdTaper` about `DRAGON_HINGE`. So "horned" describes the skull's own taper shape, not distinct horn geometry. The chip icon is the only place with separate horn art.

## What ours draws

`tools/geom/shapes.ts:552`:

```
add(S(0.1, E([1.6, -2.4], [0.32, 0.24]), T([1.6, -2.4], [2.1, -2.35], 0.2, 0.11)), "skull"),
```

Same single `smin(ellipse, taper)` — one skull op, no horn op. The structure matches the bundle's: an ellipse body plus a forward/up snout taper. Difference is only the constant values (world-space coordinates vs the bundle's head-frame coordinates), not a missing part.

## Decision

No geometry change. The word "horned" describes the skull's own taper profile in both. The chip's separate horn art is the only difference, and this repo may not ship that icon. PARITY row 110 rewritten to cite both the bundle comment line and the skull op line, ending with a checkable claim (no separate horn SDF in either).

## Budgets / extents

Unchanged — no ops added or removed, so layer/op budgets and painted extents are identical to before. No pins to re-record.

## Capture

No silhouette change, so no rebuild capture taken.