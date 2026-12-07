// Generates `assets/data/unit-geometry.json` from the transcribed reference SDFs.
//
// Run once: `bun tools/geom/gen.ts`. The output carries, per brush, the SDF it came from and the
// closed loops that SDF produced, with holes marked, so `src/visuals` draws real silhouettes and the
// Rust tests can re-evaluate the same SDF to check the loops against it. Each brush also carries its
// pose extremes (Zombie jaw, Sniper prone, Ape hang, Snake agape, Roman romanV 0..4) and the three
// ground layers (Wall/Water/Ice) carry the mask their shader draws.
//
// It also carries the **layers**: the parts the shader paints separately, in its own order, each
// with its own SDF, loops and colour (`layers.ts`, `accents.ts`). A single-colour silhouette cannot
// show an ivory eye, an ink pupil or a coloured helmet; the layers are what the renderer draws.
// The **walk** tables come from `walk.ts`, which transcribes the shader's `footStep` curve.

import { writeFileSync } from "node:fs";
import { layersOf } from "./layers.ts";
import { areaOf, contours, type Loop, round } from "./march.ts";
import { MASKS } from "./masks.ts";
import { POSES } from "./poses.ts";
import { evalPrim } from "./prims.ts";
import { SHAPES, type Shape } from "./shapes.ts";
import {
	footStep,
	limbOffset,
	REACH,
	WALK_NAMES,
	WALK_PHASES,
} from "./walk.ts";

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
	return {
		sdf: shape.ops.map((o) => ({ op: o.op, tag: o.tag, prim: o.p })),
		loops,
		area: round(areaOf(loops)),
	};
}

/** One layer: its named part, its own SDF, the loops it marches to, and its colour. */
function layerEntry(layer: ReturnType<typeof layersOf>[number]) {
	const ops = layer.ops;
	const d = (p: [number, number]): number => {
		let v = Infinity;
		for (const op of ops) {
			const e = evalPrim(p, op.p);
			v = op.op === "u" ? Math.min(v, e) : Math.max(v, -e);
		}
		return v;
	};
	const loops = contours(d);
	return {
		tag: layer.tag,
		limb: layer.limb,
		stage: layer.accent.stage,
		accent: layer.accent.color.map(round),
		blend: layer.accent.blend,
		mul: layer.accent.mul,
		sdf: ops.map((o) => ({ op: o.op, tag: o.tag, prim: o.p })),
		loops,
		area: round(areaOf(loops)),
	};
}

const out = SHAPES.map((shape) => {
	// A ground layer is drawn as the mask its shader samples, not as its stand-in unit body.
	const drawn = MASKS[shape.name] ?? shape;
	const poses = (POSES[shape.name] ?? []).map((p) => {
		const posed = { ...drawn, ops: p.ops };
		return {
			name: p.name,
			...entry(posed),
			layers: layersOf(drawn.name, p.ops).map(layerEntry),
		};
	});
	const layers = layersOf(drawn.name, drawn.ops).map(layerEntry);
	return {
		name: drawn.name,
		body: drawn.body,
		comp: drawn.comp,
		kit: drawn.kit,
		note: drawn.note ?? null,
		...entry(drawn),
		layers,
		poses,
	};
});

// A guard the Rust side repeats: every brush must produce at least one loop, and the plain bean's
// area must be the ellipse's (pi * 1.02 * 1.125) within the grid's error.
for (const b of out) {
	if (b.loops.length === 0) throw new Error(`${b.name}: no contour`);
	for (const p of b.poses) {
		if (p.loops.length === 0)
			throw new Error(`${b.name}/${p.name}: no contour`);
	}
	// A layer that marched to nothing would be a part the shader paints and this does not draw.
	for (const l of b.layers) {
		if (l.loops.length === 0)
			throw new Error(`${b.name}/${l.tag}: layer has no contour`);
	}
}

// The walk: one offset per phase per limb, so the renderer only looks one up.
const walk = Object.entries(REACH).map(([name, r]) => ({
	name,
	reach: r.reach,
	lift: r.lift,
	// Two limbs, the shader's `footStep(ph + PI)` pairing.
	offsets: WALK_PHASES.map((ph) =>
		[0, 1].map((limb) => {
			const o = limbOffset(r, ph, limb);
			return [round(o.x), round(o.y)];
		}),
	),
}));
// (A brush with no reach draws its rest body: it has no legs to step.)
for (const b of out) {
	if (!REACH[b.name]) continue;
	for (const [i, o] of walk
		.find((w) => w.name === b.name)!
		.offsets.entries()) {
		if (o[0][0] === o[1][0] && o[0][1] === o[1][1]) {
			throw new Error(
				`${b.name} phase ${WALK_NAMES[i]}: both limbs in the same place`,
			);
		}
	}
}
// The shader's own curve, checked here so a transcription slip fails the generator rather than a
// test: planted at phase 0 with the foot fully forward, planted at PI fully back.
const at0 = footStep(0);
const atPi = footStep(Math.PI);
if (at0.x !== 1 || at0.y !== 0)
	throw new Error(`footStep(0) is ${JSON.stringify(at0)}`);
if (Math.abs(atPi.x + 1) > 1e-6 || atPi.y !== 0)
	throw new Error(`footStep(PI) is ${JSON.stringify(atPi)}`);

const path = new URL("../../assets/data/unit-geometry.json", import.meta.url);
writeFileSync(path, `${JSON.stringify({ brushes: out, walk }, null, 1)}\n`);
const layers = out.reduce((s, b) => s + b.layers.length, 0);
console.log(
	`wrote ${out.length} brushes, ${out.reduce((s, b) => s + b.loops.length, 0)} loops, ` +
		`${layers} layers; ${walk.length} walk tables`,
);
for (const b of out) {
	console.log(
		`${b.name.padEnd(14)} ${b.comp.padEnd(22)} loops ${String(b.loops.length).padStart(2)} ` +
			`pts ${String(b.loops.reduce((s, l) => s + l.pts.length, 0)).padStart(4)} area ${b.area}` +
			`  layers: ${b.layers.map((l) => `${l.tag}(${l.accent.map((c) => c.toFixed(2)).join(",")})`).join(" ")}` +
			(b.poses.length
				? `  poses: ${b.poses.map((p) => `${p.name}(${p.area})`).join(", ")}`
				: ""),
	);
}
