// Signed-distance primitives, transcribed from the reference shader (`c3e6031.pretty.js`,
// DRAW_UNITS fragment shader): sdCircle, sdBox, sdEllipse, sdSegment/sdTaper, smin, rot, and the
// `max(shape, plane)` cuts the shader writes inline (a hat's brim line, a hood's edge parabola).
//
// Every primitive is evaluated in body radii from the unit's feet, -y up, exactly as the shader
// does with `g`. The emitted JSON carries the same tree, so the Rust coverage test can evaluate
// the reference SDF again without a second, hand-kept table.

export type Cut =
  // max(d, p.y - v): `max(shape, g.y + 1.92)`.
  | { kind: "y"; v: number }
  // max(d, p.y - (c + b * (p.x - dx)^2)): `max(ellipse, g.y - edge)` with a curved edge.
  | { kind: "par"; c: number; b: number; dx: number };

export type Prim =
  | { k: "e"; c: [number, number]; r: [number, number]; cut?: Cut }
  | { k: "c"; c: [number, number]; r: number }
  | { k: "b"; c: [number, number]; h: [number, number]; round: number; rot: number }
  | { k: "t"; a: [number, number]; b: [number, number]; ra: number; rb: number; cut?: Cut }
  | { k: "p"; pts: [number, number][] }
  | { k: "min"; parts: Prim[] }
  | { k: "smin"; kk: number; parts: [Prim, Prim] }
  // A child turned by `ang` about `c` (the shader's `rot(g - c, a) + c`): the pose branch's whole
  // primitive, rotated as one so an axis-aligned ellipse or box stays exact under the turn.
  | { k: "rot"; ang: number; c: [number, number]; p: Prim }
  // The child cut by a horizontal plane at `y`: `above` keeps `p.y <= y` (the shader's
  // `max(sdEllipse(...), p.y - v)`), the flag flipped keeps `p.y >= y` (`max(d, v - p.y)`).
  | { k: "clip"; y: number; above: boolean; p: Prim }
  // The child shifted by `d`: evaluates the child at `p - d` (the shader's `g -= d`).
  | { k: "tr"; d: [number, number]; p: Prim }
  // The child read through an affine map: evaluates it at `m * p + d`. A shear is not a turn
  // (`rot`), and the rib cage is a box in a sheared frame (`side, y - CURVE * side`).
  | { k: "aff"; m: [number, number, number, number]; d: [number, number]; p: Prim }
  // The intersection of its children: the shader's `max(a, b)` (`max(ribs, torso + 0.15)`).
  | { k: "max"; parts: Prim[] }
  // The child grown (negative `d`) or shrunk (positive `d`): the shader's `d + 0.15`.
  | { k: "off"; by: number; p: Prim }
  // The child's complement: the shader's `-d` (`max(ribs, -hole)` is a ring, `max(body, -gaps)`
  // a body with the gaps cut out). No distance field of a plain shape needs it; a region built
  // as "this, except that" does.
  | { k: "neg"; p: Prim };

/** shader `rot(p, a)`: `vec2(c*x + s*y, -s*x + c*y)`. */
export function rot(p: [number, number], a: number): [number, number] {
  const c = Math.cos(a);
  const s = Math.sin(a);
  return [c * p[0] + s * p[1], -s * p[0] + c * p[1]];
}

export function smin(a: number, b: number, k: number): number {
  const h = Math.max(k - Math.abs(a - b), 0) / k;
  return Math.min(a, b) - 0.25 * k * h * h;
}

export function sdEllipse(p: [number, number], r: [number, number]): number {
  const k0 = Math.hypot(p[0] / r[0], p[1] / r[1]);
  const k1 = Math.hypot(p[0] / (r[0] * r[0]), p[1] / (r[1] * r[1]));
  return (k0 * (k0 - 1)) / k1;
}

export function sdBox(p: [number, number], b: [number, number]): number {
  const dx = Math.abs(p[0]) - b[0];
  const dy = Math.abs(p[1]) - b[1];
  return Math.hypot(Math.max(dx, 0), Math.max(dy, 0)) + Math.min(Math.max(dx, dy), 0);
}

export function sdTaper(
  p: [number, number],
  a: [number, number],
  b: [number, number],
  ra: number,
  rb: number,
): number {
  const pa: [number, number] = [p[0] - a[0], p[1] - a[1]];
  const ba: [number, number] = [b[0] - a[0], b[1] - a[1]];
  const h = Math.min(1, Math.max(0, (pa[0] * ba[0] + pa[1] * ba[1]) / (ba[0] ** 2 + ba[1] ** 2)));
  return Math.hypot(pa[0] - ba[0] * h, pa[1] - ba[1] * h) - (ra + (rb - ra) * h);
}

export function sdPoly(p: [number, number], vs: [number, number][]): number {
  let d = (p[0] - vs[0][0]) ** 2 + (p[1] - vs[0][1]) ** 2;
  let s = 1;
  for (let i = 0, j = vs.length - 1; i < vs.length; j = i++) {
    const vi = vs[i];
    const vj = vs[j];
    const e: [number, number] = [vj[0] - vi[0], vj[1] - vi[1]];
    const w: [number, number] = [p[0] - vi[0], p[1] - vi[1]];
    const t = Math.min(1, Math.max(0, (w[0] * e[0] + w[1] * e[1]) / (e[0] ** 2 + e[1] ** 2)));
    const b: [number, number] = [w[0] - e[0] * t, w[1] - e[1] * t];
    d = Math.min(d, b[0] * b[0] + b[1] * b[1]);
    const c1 = p[1] >= vi[1];
    const c2 = p[1] < vj[1];
    const c3 = e[0] * w[1] > e[1] * w[0];
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) s = -s;
  }
  return s * Math.sqrt(d);
}

function cut(d: number, p: [number, number], c?: Cut): number {
  if (!c) return d;
  if (c.kind === "y") return Math.max(d, p[1] - c.v);
  return Math.max(d, p[1] - (c.c + c.b * (p[0] - c.dx) ** 2));
}

/** Evaluate the SDF of one primitive at `p` (negative inside, body radii). */
export function evalPrim(p: [number, number], prim: Prim): number {
  switch (prim.k) {
    case "e": {
      const q: [number, number] = [p[0] - prim.c[0], p[1] - prim.c[1]];
      return cut(sdEllipse(q, prim.r), p, prim.cut);
    }
    case "c":
      return Math.hypot(p[0] - prim.c[0], p[1] - prim.c[1]) - prim.r;
    case "b":
      return sdBox(rot([p[0] - prim.c[0], p[1] - prim.c[1]], prim.rot), prim.h) - prim.round;
    case "t":
      return cut(sdTaper(p, prim.a, prim.b, prim.ra, prim.rb), p, prim.cut);
    case "p":
      return sdPoly(p, prim.pts);
    case "min": {
      let d = 1e9;
      for (const part of prim.parts) d = Math.min(d, evalPrim(p, part));
      return d;
    }
    case "smin":
      return smin(evalPrim(p, prim.parts[0]), evalPrim(p, prim.parts[1]), prim.kk);
    case "rot": {
      // The shader's `rot(g - c, a) + c`: take the point into the child's frame, evaluate, and the
      // child's own distance is unchanged by the rigid turn.
      const q = rot([p[0] - prim.c[0], p[1] - prim.c[1]], prim.ang);
      return evalPrim([q[0] + prim.c[0], q[1] + prim.c[1]], prim.p);
    }
    case "clip": {
      const d = evalPrim(p, prim.p);
      // `max(d, p.y - y)` keeps the region above the plane (`above`), else below it.
      const plane = prim.above ? p[1] - prim.y : prim.y - p[1];
      return Math.max(d, plane);
    }
    case "tr":
      return evalPrim([p[0] - prim.d[0], p[1] - prim.d[1]], prim.p);
    case "aff": {
      // The child in a sheared frame: q = m * p + d.
      const [a, b, c, d] = prim.m;
      const q: [number, number] = [a * p[0] + b * p[1] + prim.d[0], c * p[0] + d * p[1] + prim.d[1]];
      return evalPrim(q, prim.p);
    }
    case "max": {
      let d = -1e9;
      for (const part of prim.parts) d = Math.max(d, evalPrim(p, part));
      return d;
    }
    case "off":
      return evalPrim(p, prim.p) + prim.by;
    case "neg":
      return -evalPrim(p, prim.p);
  }
}
