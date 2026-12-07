// The rib cage a risen body shows: the shader's `SKELETON_*` block in DRAW_UNITS.
//
// `c3e6031.pretty.js:22213` draws it after every part is painted: `gaps` is a union of rounded
// boxes (three either side of a curved spine, or three along a flank), the gaps are erased
// (`acc *= 1.0 - hole`), and a band `SKELETON_INK` wide just outside each gap is inked. Both are
// masked by `bone`, the weight of the accumulated colour being the unit's own: never its kit.
//
// This port has fills and strokes only, so the erase cannot be an op. What it can draw is the
// same two regions the shader builds: the body with the gaps cut out as even-odd holes (the body
// fill itself is cut where the shader erases), and the ink ring `(gaps + SKELETON_INK) \ gaps`.
// The gaps show whatever lies under the body instead of the background: that one difference is
// `rune::Shape`'s missing erase, and it is recorded in PARITY.md rather than faked with a dark fill.

import { INK, STAGE } from "./accents.ts";
import { BODY, type Layer } from "./layers.ts";
import type { Prim } from "./prims.ts";
import type { Op } from "./shapes.ts";

/** Rows of gaps either side of a spine (or along a flank): `SKELETON_GAPS`. */
export const SKELETON_GAPS = 3;
/** The spine's centre, and the rows' first height: `SKELETON_CHEST (0.02, -0.86)`. */
export const SKELETON_CHEST: [number, number] = [0.02, -0.86];
/** Row spacing down the body: `SKELETON_RIB` 0.21. */
export const SKELETON_RIB = 0.21;
/** The first row's gap half-size: `SKELETON_GAP (0.32, 0.06)`, narrowing 12% a row. */
export const SKELETON_GAP: [number, number] = [0.32, 0.06];
/** How far off the spine the gaps start: `SKELETON_SPINE` 0.06. */
export const SKELETON_SPINE = 0.06;
/** How far the rows curve down to the sides: `SKELETON_CURVE` 0.35. */
export const SKELETON_CURVE = 0.35;
/** Where a flank's gaps sit, and their size: `SKELETON_FLANK (0, -0.85)`, `_SCALE` 1.5. */
export const SKELETON_FLANK: [number, number] = [0, -0.85];
export const SKELETON_FLANK_SCALE = 1.5;
/** How far a flank's gaps sweep back as they go down: `SKELETON_SWEEP` 0.3. */
export const SKELETON_SWEEP = 0.3;
/** The ink band just outside each gap: `SKELETON_INK` 0.05. */
export const SKELETON_INK = 0.05;
/** `sdBox(...) - 0.03`: a gap is its box grown 0.03, with round corners. */
const ROUND = 0.03;
/** After every painted part: the shader draws the cage at the very end of the unit program. */
const CAGE_STAGE = STAGE.weapon + 1;

/**
 * The brushes the shader draws side on, by name: reference shape ids 1, 22, 26, 29, 32, 33
 * (`Boar, Horse, ZombieFrog, Rat, Ant, SoldierAnt`; this port has the Boar, Rat and Ant). Every
 * other brush takes the upright branch.
 */
const SIDE_ON = new Set(["Boar", "Rat", "Ant"]);
/** The rider on a horse: the shader sets no cage at all (`if (sh == 18) gaps = 1e9`). */
const NO_CAGE = new Set(["Cavalry"]);

/** One gap box, in the sheared frame the shader evaluates it in. */
function gap(k: number, sideOn: boolean): Prim[] {
  if (sideOn) {
    // Along its flank: the rows are at `at`, the box is upright in a frame swept back below.
    const at = (k - (SKELETON_GAPS - 1) / 2) * SKELETON_RIB * SKELETON_FLANK_SCALE;
    const half: [number, number] = [
      SKELETON_GAP[1],
      SKELETON_GAP[0] *
        SKELETON_FLANK_SCALE *
        0.75 *
        (1 - (0.1 * Math.abs(at)) / SKELETON_RIB),
    ];
    // q = r - FLANK - (at - SWEEP * (r.y - FLANK.y), 0), an affine read of the point.
    return [
      {
        k: "aff",
        m: [1, SKELETON_SWEEP, 0, 1],
        d: [
          -SKELETON_FLANK[0] - at - SKELETON_SWEEP * SKELETON_FLANK[1],
          -SKELETON_FLANK[1],
        ],
        p: { k: "b", c: [0, 0], h: half, round: ROUND, rot: 0 },
      },
    ];
  }
  const w = SKELETON_GAP[0] * (1 - 0.12 * k);
  const c: [number, number] = [SKELETON_SPINE + w, SKELETON_CHEST[1] + k * SKELETON_RIB];
  const box: Prim = { k: "b", c, h: [w, SKELETON_GAP[1]], round: ROUND, rot: 0 };
  // side = |r.x - CHEST.x|, y' = r.y - CURVE * side: one affine read per side of the spine.
  return [
    {
      k: "aff",
      m: [1, 0, -SKELETON_CURVE, 1],
      d: [-SKELETON_CHEST[0], SKELETON_CURVE * SKELETON_CHEST[0]],
      p: box,
    },
    {
      k: "aff",
      m: [-1, 0, SKELETON_CURVE, 1],
      d: [SKELETON_CHEST[0], -SKELETON_CURVE * SKELETON_CHEST[0]],
      p: box,
    },
  ];
}

/** The union of every gap box: the shader's `gaps`. */
export function gapUnion(sideOn: boolean): Prim {
  const parts: Prim[] = [];
  for (let k = 0; k < SKELETON_GAPS; k++) parts.push(...gap(k, sideOn));
  return { k: "min", parts };
}

/**
 * An op list as one primitive: the same fold the generator's `dist` applies (`u` is `min`, `s` is
 * `max` of the complement), so a body can be a child of a bigger expression.
 */
export function opsPrim(ops: Op[]): Prim {
  let d: Prim | null = null;
  for (const o of ops) {
    const v = o.op === "u" ? o.p : { k: "neg", p: o.p } as Prim;
    if (!d) d = v;
    else d = { k: o.op === "u" ? "min" : "max", parts: [d, v] };
  }
  return d ?? { k: "c", c: [0, 0], r: 0 };
}

/** The body with the gaps cut out: what the shader leaves of it, `max(body, -gaps)`. */
export function cagePrim(body: Op[], sideOn: boolean): Prim {
  return { k: "max", parts: [opsPrim(body), { k: "neg", p: gapUnion(sideOn) }] };
}

/** The ink band just outside every gap, inside the body: `max(body, (gaps+INK) \ gaps)`. */
export function rimPrim(body: Op[], sideOn: boolean): Prim {
  const gaps = gapUnion(sideOn);
  const ring: Prim = {
    k: "max",
    parts: [{ k: "off", by: -SKELETON_INK, p: gaps }, { k: "neg", p: gaps }],
  };
  return { k: "max", parts: [opsPrim(body), ring] };
}

/** One generated layer: a single op, no rim of its own, drawn only for a skeleton. */
function layer(tag: string, p: Prim, accent: Layer["accent"]): Layer {
  return {
    tag,
    ops: [{ op: "u", tag, p }],
    accent,
    limb: -1,
    ink: 0,
    shade: 0,
    pivot: [0, 0],
    undead: false,
    skeletal: true,
  };
}

/** The cage and its ink for one brush, on its own body's ops; empty for a brush with no cage. */
export function skeletonLayers(name: string, body: Op[]): Layer[] {
  if (body.length === 0 || NO_CAGE.has(name)) return [];
  const sideOn = SIDE_ON.has(name);
  return [
    layer("skeleton", cagePrim(body, sideOn), BODY),
    layer(
      "skeleton.rim",
      rimPrim(body, sideOn),
      { color: INK, blend: 0, mul: 1, stage: CAGE_STAGE },
    ),
  ];
}
