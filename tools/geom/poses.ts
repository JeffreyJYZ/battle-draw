// Pose extremes, each built from the branch the fragment shader takes on an animation state, so the
// renderer can ask for the silhouette a unit actually draws in that state. Each pose is an op list
// evaluated by the same SDF the base brush uses, and the generator marches it exactly as it does the
// rest shape — no hand-drawn loops.
//
// The families, with the shader branch each one comes from (DRAW_UNITS fragment, `unit.frag` lines
// from `c3e6031.pretty.js`; the WGSL twin is `fbb34fa.js`):
//   Zombie  — bean face jaw: `jaw = pose.y > 0 ? (...) : 1.0 + 0.6 * more.z` (2832-2834); the hanging
//             mouth `sdEllipse(c, vec2(0.26 + 0.05*max(0, jaw-1), 0.16*jaw))` (389), or teeth
//             `sdBox(c, vec2(0.25,0.07))` at `jaw < 0.15` (382-384), at `m = (ex+0.05, EYE_Y+0.55)`.
//   Sniper  — `prone = smoothstep(0, 1, pose.w)` (2781); body swap to PRONE_BODY_C/(1.4,0.68) (2805),
//             head PRONE_HEAD (2782), feet PRONE_FEET (2790), hand PRONE_HAND (2783); 202-206.
//   Ape     — `hang` (1851), `g -= (0, APE_HANG_DROP)` (1853), body turns `-APE_HANG_REAR` about the
//             hip (1896, 1906), head counter-turns APE_HANG_HEAD (1988).
//   Snake   — jaws agape: `pu = HINGE + rot(hq-HINGE, -upA)`, `pl = HINGE + rot(hq-HINGE, downA)`,
//             `upA = pose.y * SNAKE_GAPE_UP` (3088-3095, const 36).
//   Roman   — `romanV`: crest `if (v==1||v==2) brush else plume` (452), helmet (465), cheek guards
//             (467), shield scutum `vec2(v==4 ? (0.3,0.95) : (0.22,0.8))` (552), spear pilum (567).
//
// (The catalogue has no Gorgon brush: the reference's gorgon-like serpent is the Snake, whose agape
// branch is `SNAKE_GAPE_UP`.)

import type { Prim } from "./prims.ts";
import { type Op, B, E, T, U, Y, add, SHAPES } from "./shapes.ts";

const rot = (ang: number, c: [number, number], p: Prim): Prim => ({ k: "rot", ang, c, p });
const tr = (d: [number, number], p: Prim): Prim => ({ k: "tr", d, p });
const clip = (y: number, above: boolean, p: Prim): Prim => ({ k: "clip", y, above, p });

/** One named pose of a brush: the ops the generator marches instead of the resting shape. */
export type Pose = { name: string; ops: Op[] };

const shape = (name: string) => {
  const s = SHAPES.find((x) => x.name === name);
  if (!s) throw new Error(`no shape ${name}`);
  return s;
};

// The resting shape minus one tag (a branch replaced wholesale, e.g. the sniper's body).
const without = (name: string, tag: string) => shape(name).ops.filter((o) => o.tag !== tag);

const add2 = (a: [number, number], b: [number, number]): [number, number] => [a[0] + b[0], a[1] + b[1]];

// ── Zombie: the hanging jaw vs the clamped bite (beanFace zombie, 378-396) ─────────────────────────
const MOUTH: [number, number] = [0.33, -1.11]; // m = (ex+0.05, EYE_Y+0.55), EYE_Y -1.66, ex 0.28

function zombieJaw(open: boolean): Op[] {
  // The shader paints the mouth *inside* the head, so on a flat one-colour silhouette it is negative
  // space — the same convention this port already uses for the eyes (subtracted, `s:eye`). The two
  // extremes are the gaping mouth `sdEllipse(c, (0.26+0.05*max(0,jaw-1), 0.16*jaw))` at jaw 1.6 (389)
  // and the clamped teeth `sdBox(c, (0.25,0.07)) - 0.03` at jaw 0 (382-384).
  const rest = shape("Zombie").ops;
  const mouth = open
    ? ({ op: "s", p: E(MOUTH, [0.29, 0.256]), tag: "mouth" } as Op)
    : ({ op: "s", p: B(MOUTH, [0.25, 0.07], 0.03), tag: "mouth" } as Op);
  return [...rest, mouth];
}

// ── Sniper: prone (bean() 2779-2806) — a long low body, feet back, hat and rifle forward ──────────
const PRONE_BODY_C: [number, number] = [0.1, -0.7];
const PRONE_BODY_R: [number, number] = [1.4, 0.68];
const PRONE_HEAD: [number, number] = [0.72, 0.62];
const PRONE_FEET: [number, number] = [-1.45, -0.12];
const PRONE_HAND: [number, number] = [0.5, 0.3];

function sniperProne(): Op[] {
  // The boots trail behind the stretched body, and the legs join them to it: as two loose
  // `feet` ellipses the far boot marched as a second body loop past the ellipse's rear — the
  // detached ball in every prone capture, in the body's own colour because `feet` (plural)
  // matched no accent and fell into the body layer. One `min()` of feet splits into the boot
  // layers `layers.ts` already gives the standing sniper; the tapered legs stay body-coloured
  // and run from inside the body out to each boot's centre.
  const boot = (dx: number): Prim => E(add2([dx, -0.18], PRONE_FEET), [0.33, 0.2]);
  return [
    add(T([-0.95, -0.52], add2([-0.42, -0.18], PRONE_FEET), 0.17, 0.14), "body"),
    add(T([-0.85, -0.34], add2([0.42, -0.18], PRONE_FEET), 0.17, 0.14), "body"),
    add(U(boot(-0.42), boot(0.42)), "feet"),
    add(E(PRONE_BODY_C, PRONE_BODY_R), "body"),
    add(E(add2([0, -1.97], PRONE_HEAD), [1.55, 0.26]), "hat.brim"),
    add(Y(add2([0, -2.05], PRONE_HEAD), [0.7, 0.55], -1.43), "hat.crown"),
    // The standing arm carried prone: from inside the stretched body to a hand under the rifle.
    add(T([0.35, -0.62], [1.65, -0.3], 0.16, 0.11), "arm"),
    add(
      {
        k: "t",
        a: add2([-0.6, -0.66], PRONE_HAND),
        b: add2([1.85, -0.74], PRONE_HAND),
        ra: 0.06,
        rb: 0.045,
      },
      "rifle",
    ),
    { op: "s", p: E(add2([-0.1, -1.66], PRONE_HEAD), [0.3, 0.3]), tag: "eye" },
    { op: "s", p: E(add2([0.66, -1.66], PRONE_HEAD), [0.3, 0.3]), tag: "eye" },
  ];
}

// ── Ape: hanging (apeBean 1850-1988) — a rigid turn about the hip, head counter-turned ────────────
const APE_HIP: [number, number] = [-0.6, -1.0];
const APE_NECK: [number, number] = [0.85, -1.8];

function apeHang(): Op[] {
  const turned = shape("Ape").ops.map((o) => {
    const head = o.tag === "head" || o.tag === "brow";
    // Head keeps more upright: its own +HANG*HEAD counter-turn about the neck, inside the -HANG body
    // turn. Body: -APE_HANG_REAR (1.35) about the hip, then APE_HANG_DROP (0.4) down.
    return head
      ? { ...o, p: rot(1.35 * 0.85, APE_NECK, o.p) }
      : { ...o, p: tr([0, 0.4], rot(-1.35, APE_HIP, o.p)) };
  });
  return turned;
}

// ── Snake: jaws agape (3064-3095) — the skull split at the hinge and turned apart ─────────────────
const SNAKE_HINGE: [number, number] = [-1.25, 0.03]; // the two skull ellipses' smin midpoint

function snakeGape(): Op[] {
  const upA = 0.5 * 0.4; // pose.y 0.5 (a strike) * SNAKE_GAPE_UP 0.4
  const downA = 0.5 - upA;
  const skull = shape("Snake").ops.find((o) => o.tag === "skull")!.p;
  const upper = rot(-upA, SNAKE_HINGE, clip(SNAKE_HINGE[1], true, skull));
  const lower = rot(downA, SNAKE_HINGE, clip(SNAKE_HINGE[1], false, skull));
  return [...without("Snake", "skull"), add(upper, "jaw.upper"), add(lower, "jaw.lower")];
}

// ── Roman: romanV 0..4 (crest 446-467, shield 543-561, spear 566-575) ─────────────────────────────
// v0/v3 share the tall plume; v1 is a side-to-side brush crest, v2 adds cheek guards, v4 a big scutum.
function roman(v: number): Op[] {
  const ops: Op[] = [shape("Roman").ops[0], shape("Roman").ops[1]]; // feet, body
  // Crest: v1/v2 a side-to-side brush (ellipse maxed with c.y), else the tall plume.
  if (v === 1 || v === 2) {
    const c: [number, number] = [0, -2.42];
    ops.push(add({ k: "e", c, r: [1.05, 0.5], cut: { kind: "y", v: c[1] } }, "crest"));
  } else {
    ops.push(add(Y([-0.08, -2.5], [0.74, 0.64], -2.5), "crest"));
  }
  ops.push(add(Y([0, -1.87], [1.02, 0.66], -1.87), "helmet"));
  if (v === 2) ops.push(add(B([-0.55, -1.6], [0.13, 0.28], 0.06), "cheek"));
  ops.push(add(T([0.2, -0.9], [0.62, -0.28], 0.17, 0.11), "arm")); // hand up to the spear, behind the shield
  const size: [number, number] = v === 4 ? [0.3, 0.95] : [0.22, 0.8];
  const scut: [number, number] = v === 4 ? [0.9, -0.845] : [0.75, -0.795];
  ops.push(add(B(scut, size, 0.12), "shield"));
  if (v === 1 || v === 2) {
    // A pilum: long thin shank, small point.
    ops.push(add(T([0.2, -0.35], [1.5, -0.5], 0.05, 0.04), "spear"));
    ops.push(add(T([1.45, -0.5], [1.78, -0.52], 0.05, 0.01), "spear.head"));
  } else {
    ops.push(add(T([0.2, -0.35], [1.62, -0.5], 0.06, 0.05), "spear"));
    ops.push(add(E([1.85, -0.52], [0.34, 0.16]), "spear.head"));
  }
  ops.push({ op: "s", p: E([-0.1, -1.66], [0.3, 0.3]), tag: "eye" });
  ops.push({ op: "s", p: E([0.66, -1.66], [0.3, 0.3]), tag: "eye" });
  return ops;
}

/** The poses per brush name. A brush absent from this map has only its resting silhouette. */
export const POSES: Record<string, Pose[]> = {
  Zombie: [
    { name: "jaw-open", ops: zombieJaw(true) },
    { name: "jaw-shut", ops: zombieJaw(false) },
  ],
  Sniper: [{ name: "prone", ops: sniperProne() }],
  Ape: [{ name: "hang", ops: apeHang() }],
  Snake: [{ name: "agape", ops: snakeGape() }],
  Roman: [0, 1, 2, 3, 4].map((v) => ({ name: `roman${v}`, ops: roman(v) })),
};

export { rot, tr, clip };
