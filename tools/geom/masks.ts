// The three terrain layers, drawn as the *masks* their fragment shaders actually sample — not as
// unit bodies. Each shader reads a per-cell mask texture and lights one surface of it; the geometry
// here is that surface's footprint.
//
// Wall — `walls.frag` (`c3e6031.pretty.js:22228`, WGSL `fbb34fa.js`): the mask's red channel is the
//   solid top, a ridge `WALL_ASPECT` 2.5× as wide as it is deep (`src/sim/terrain_shape.rs`), and the
//   shader hangs a `WALL_HEIGHT` 7 px face and a `WALL_SHADOW` 4 px shadow under it. The silhouette is
//   that ridge footprint, a 2.5:1 slab — the face and shadow are shading of it, not extra outline.
// Water — `water.frag` (`fbb34fa.js`): a coverage/depth mask (`t.x` coverage, `t.y` depth) lit as a
//   shallow→deep band with a bright crest along the far edge (`band`/`deep`, the `crest` term). The
//   silhouette is the surface band itself: wide and shallow, with a couple of ripple crests on top.
// Ice — `ice.frag` (`fbb34fa.js`): a coverage mask (`t.x` ice, `t.y` cracks) between land and lake
//   colour, cracked into a sheet. The silhouette is that sheet: a wide, flat slab with a chipped edge.

import { type Op, B, E, T, add, sub } from "./shapes.ts";
import type { Shape } from "./shapes.ts";

/** Wall ridge aspect: the mask is 2.5× as wide as deep (`src/sim/terrain_shape.rs` WALL_ASPECT). */
export const WALL_ASPECT = 2.5;

/** The ridge footprint: `B` with `round` folded into the extents so the bbox stays exactly 2.5:1. */
const wall: Shape = {
  name: "Wall",
  body: "layer",
  kit: [],
  comp: "wall",
  note: "The walls layer mask (walls.frag: red channel solid top, WALL_HEIGHT 7 face, WALL_SHADOW 4; terrain_shape WALL_ASPECT 2.5). A ridge footprint 2.5:1, not a unit.",
  ops: [add(B([0, -0.5], [1.15, 0.4], 0.1), "ridge")],
};

const water: Shape = {
  name: "Water",
  body: "layer",
  kit: [],
  comp: "water",
  note: "The water layer mask (water.frag: t.x coverage, t.y depth, shallow→deep band, crest along the far edge). A wide shallow surface band, not a pool unit.",
  ops: [
    add(E([0, -0.32], [1.45, 0.3]), "surface"),
    add(E([-0.55, -0.56], [0.5, 0.16]), "crest"),
    add(E([0.6, -0.58], [0.44, 0.14]), "crest"),
  ],
};

const ice: Shape = {
  name: "Ice",
  body: "layer",
  kit: [],
  comp: "ice",
  note: "The ice layer mask (ice.frag: t.x ice, t.y cracks, land/lake mix). A flat sheet with a chipped edge, not a floe unit.",
  ops: [
    add(B([0, -0.32], [1.25, 0.42], 0.14), "sheet"),
    sub(T([0.78, -0.62], [1.02, -0.44], 0.14, 0.02), "chip"),
  ],
};

/** The three layer masks, keyed by the brush name they replace. */
export const MASKS: Record<string, Shape> = { Wall: wall, Water: water, Ice: ice };
