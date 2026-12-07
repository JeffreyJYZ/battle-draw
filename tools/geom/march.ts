// Marches a signed-distance field into closed loops: the one piece of the generator that turns a
// shape into something `src/visuals` can draw. Kept apart from `gen.ts` so every generated shape —
// a base brush, a pose extreme, a ground mask — goes through exactly this code.

export type Pt = [number, number];
export type Loop = { pts: Pt[]; hole: boolean };
export type Dist = (p: Pt) => number;

const GRID = 520;
const EPS = 0.004;

export function round(v: number): number {
  return Math.round(v * 1e4) / 1e4;
}

function bounds(dist: Dist): [number, number, number, number] {
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let y = -4.0; y <= 1.4; y += 0.04) {
    for (let x = -3.6; x <= 3.6; x += 0.04) {
      if (dist([x, y]) < 0) {
        x0 = Math.min(x0, x);
        x1 = Math.max(x1, x);
        y0 = Math.min(y0, y);
        y1 = Math.max(y1, y);
      }
    }
  }
  if (!Number.isFinite(x0)) return [-1, -1, 1, 1];
  const pad = 0.06;
  return [x0 - pad, y0 - pad, x1 + pad, y1 + pad];
}

/** Marching squares: one segment per cell, oriented with the inside on the left. */
function march(dist: Dist, box: [number, number, number, number]): Pt[][] {
  const [x0, y0, x1, y1] = box;
  const nx = GRID;
  const ny = Math.round((GRID * (y1 - y0)) / (x1 - x0));
  const dx = (x1 - x0) / nx;
  const dy = (y1 - y0) / ny;
  const f: number[][] = [];
  for (let j = 0; j <= ny; j++) {
    const row: number[] = [];
    for (let i = 0; i <= nx; i++) row.push(dist([x0 + i * dx, y0 + j * dy]));
    f.push(row);
  }
  const segs: [Pt, Pt][] = [];
  const lerp = (a: Pt, b: Pt, fa: number, fb: number): Pt => {
    const t = fa / (fa - fb);
    return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
  };
  for (let j = 0; j < ny; j++) {
    for (let i = 0; i < nx; i++) {
      const p = (a: number, b: number): Pt => [x0 + (i + a) * dx, y0 + (j + b) * dy];
      const c00 = f[j][i];
      const c10 = f[j][i + 1];
      const c11 = f[j + 1][i + 1];
      const c01 = f[j + 1][i];
      const idx = (c00 < 0 ? 1 : 0) | (c10 < 0 ? 2 : 0) | (c11 < 0 ? 4 : 0) | (c01 < 0 ? 8 : 0);
      if (idx === 0 || idx === 15) continue;
      const b = lerp(p(0, 0), p(1, 0), c00, c10);
      const r = lerp(p(1, 0), p(1, 1), c10, c11);
      const t = lerp(p(0, 1), p(1, 1), c01, c11);
      const l = lerp(p(0, 0), p(0, 1), c00, c01);
      // Inside on the left: walk so the filled side sits left of the segment.
      const push = (a: Pt, z: Pt) => segs.push([a, z]);
      switch (idx) {
        case 1: push(b, l); break;
        case 2: push(r, b); break;
        case 3: push(r, l); break;
        case 4: push(t, r); break;
        case 5: push(b, l); push(t, r); break;
        case 6: push(t, b); break;
        case 7: push(t, l); break;
        case 8: push(l, t); break;
        case 9: push(b, t); break;
        case 10: push(l, b); push(r, t); break;
        case 11: push(r, t); break;
        case 12: push(l, r); break;
        case 13: push(b, r); break;
        case 14: push(l, b); break;
        case 15: break;
      }
    }
  }
  return stitch(segs, Math.min(dx, dy) * 0.6);
}

function stitch(segs: [Pt, Pt][], tol: number): Pt[][] {
  const used = new Array(segs.length).fill(false);
  const key = (p: Pt) => `${Math.round(p[0] / tol)},${Math.round(p[1] / tol)}`;
  const byStart = new Map<string, number[]>();
  segs.forEach((s, i) => {
    const k = key(s[0]);
    byStart.set(k, [...(byStart.get(k) ?? []), i]);
  });
  const loops: Pt[][] = [];
  for (let i = 0; i < segs.length; i++) {
    if (used[i]) continue;
    const loop: Pt[] = [segs[i][0], segs[i][1]];
    used[i] = true;
    for (;;) {
      const tail = loop[loop.length - 1];
      const cands = byStart.get(key(tail)) ?? [];
      const next = cands.find((c) => !used[c]);
      if (next === undefined) break;
      used[next] = true;
      loop.push(segs[next][1]);
      if (key(loop[loop.length - 1]) === key(loop[0])) {
        loop.pop();
        break;
      }
    }
    if (loop.length > 8) loops.push(loop);
  }
  return loops;
}

function simplify(pts: Pt[], eps: number): Pt[] {
  if (pts.length < 4) return pts;
  const keep = new Uint8Array(pts.length);
  keep[0] = 1;
  keep[pts.length - 1] = 1;
  const stack: [number, number][] = [[0, pts.length - 1]];
  while (stack.length) {
    const [a, b] = stack.pop()!;
    const pa = pts[a];
    const pb = pts[b];
    let best = -1;
    let bestD = eps;
    for (let i = a + 1; i < b; i++) {
      const d = Math.abs(
        (pb[0] - pa[0]) * (pa[1] - pts[i][1]) - (pa[0] - pts[i][0]) * (pb[1] - pa[1]),
      ) / Math.hypot(pb[0] - pa[0], pb[1] - pa[1]);
      if (d > bestD) {
        bestD = d;
        best = i;
      }
    }
    if (best >= 0) {
      keep[best] = 1;
      stack.push([a, best], [best, b]);
    }
  }
  return pts.filter((_, i) => keep[i] === 1);
}

function isHole(pts: Pt[]): boolean {
  // Marching squares winds each loop with the inside on its left, so an outer boundary and a hole
  // wind opposite ways: the signed area's sign is the hole flag. (The old nearest-vertex probe
  // flipped on concave outlines — a Roman's crest, a prone sniper's spread — where the far vertex's
  // inward probe landed back inside the fill.)
  let s = 0;
  for (let i = 0; i < pts.length; i++) {
    const p = pts[i];
    const q = pts[(i + 1) % pts.length];
    s += p[0] * q[1] - q[0] * p[1];
  }
  return s < 0;
}

/** The closed loops an SDF fills, holes marked, simplified to the generator's epsilon. */
export function contours(dist: Dist): Loop[] {
  return march(dist, bounds(dist)).map((pts) => ({
    pts: simplify(pts, EPS).map(([x, y]) => [round(x), round(y)] as Pt),
    hole: isHole(pts),
  }));
}

export function areaOf(loops: Loop[]): number {
  let a = 0;
  for (const l of loops) {
    let s = 0;
    for (let i = 0; i < l.pts.length; i++) {
      const p = l.pts[i];
      const q = l.pts[(i + 1) % l.pts.length];
      s += p[0] * q[1] - q[0] * p[1];
    }
    a += (l.hole ? -1 : 1) * Math.abs(s / 2);
  }
  return a;
}
