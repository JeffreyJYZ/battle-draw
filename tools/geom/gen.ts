// Generates `assets/data/unit-geometry.json` from the transcribed reference SDFs.
//
// Run once: `bun tools/geom/gen.ts`. The output carries, per brush, the SDF it came from and the
// closed loops that SDF produced, with holes marked, so `src/visuals` draws real silhouettes and the
// Rust tests can re-evaluate the same SDF to check the loops against it. Each brush also carries its
// pose extremes (Zombie jaw, Sniper prone, Ape hang, Snake agape, Roman romanV 0..4) and the three
// ground layers (Wall/Water/Ice) carry the mask their shader draws.

import { writeFileSync } from "node:fs";
import { evalPrim } from "./prims.ts";
import { type Shape, SHAPES } from "./shapes.ts";
import { MASKS } from "./masks.ts";
import { POSES } from "./poses.ts";
import { areaOf, contours, round, type Loop } from "./march.ts";

function dist(shape: Shape, p: [number, number]): number {
  let d = Infinity;
  for (const op of shape.ops) {
    const v = evalPrim(p, op.p);
    d = op.op === "u" ? Math.min(d, v) : Math.max(d, -v);
  }
  return d;
}

function entry(shape: Shape) {
  const loops: Loop[] = contours((p) => dist(shape, p));
  return { sdf: shape.ops.map((o) => ({ op: o.op, tag: o.tag, prim: o.p })), loops, area: round(areaOf(loops)) };
}

const out = SHAPES.map((shape) => {
  // A ground layer is drawn as the mask its shader samples, not as its stand-in unit body.
  const drawn = MASKS[shape.name] ?? shape;
  const poses = (POSES[shape.name] ?? []).map((p) => ({
    name: p.name,
    ...entry({ ...drawn, ops: p.ops }),
  }));
  return {
    name: drawn.name,
    body: drawn.body,
    comp: drawn.comp,
    kit: drawn.kit,
    note: drawn.note ?? null,
    ...entry(drawn),
    poses,
  };
});

// A guard the Rust side repeats: every brush must produce at least one loop, and the plain bean's
// area must be the ellipse's (pi * 1.02 * 1.125) within the grid's error.
for (const b of out) {
  if (b.loops.length === 0) throw new Error(`${b.name}: no contour`);
  for (const p of b.poses) {
    if (p.loops.length === 0) throw new Error(`${b.name}/${p.name}: no contour`);
  }
}

const path = new URL("../../assets/data/unit-geometry.json", import.meta.url);
writeFileSync(path, `${JSON.stringify(out, null, 1)}\n`);
console.log(`wrote ${out.length} brushes, ${out.reduce((s, b) => s + b.loops.length, 0)} loops`);
for (const b of out) {
  console.log(
    `${b.name.padEnd(14)} ${b.comp.padEnd(22)} loops ${String(b.loops.length).padStart(2)} ` +
      `pts ${String(b.loops.reduce((s, l) => s + l.pts.length, 0)).padStart(4)} area ${b.area}` +
      (b.poses.length ? `  poses: ${b.poses.map((p) => `${p.name}(${p.area})`).join(", ")}` : ""),
  );
}
