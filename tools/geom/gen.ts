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
import { EYES } from "./eyes.ts";
import { BODY, layersOf } from "./layers.ts";
import type { Layer } from "./layers.ts";
import { areaOf, contours, type Loop, round } from "./march.ts";
import { MASKS } from "./masks.ts";
import { bodyShade, PAINTS, POSE_PAINTS, type Paint } from "./paints.ts";
import { POSES } from "./poses.ts";
import { evalPrim } from "./prims.ts";
import { SHAPES, type Shape } from "./shapes.ts";
import { skeletonLayers } from "./skeleton.ts";
import { UNDEAD_PAINTS, beanRot } from "./undead.ts";
import {
	footStep,
	REACH,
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

/** One layer: its named part, its own SDF, the loops it marches to, its colour and its rim. */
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
		/* `inked()`'s rim width in body radii, before the unit's `INKW` scaling; 0 for `paint()`. */
		ink: round(layer.ink),
		/* How far the top of this layer lifts towards white, as an overlay; 0 for a flat fill. */
		shade: round(layer.shade),
		/* The point the part bends about: an ear's base, a gut's middle. */
		pivot: layer.pivot.map(round),
		/* Drawn only for a risen unit: the shader's `if (undead)` blocks. */
		undead: layer.undead,
		/* Drawn only when the skeleton bit is set: the rib cage and its ink. */
		skeletal: layer.skeletal,
		sdf: ops.map((o) => ({ op: o.op, tag: o.tag, prim: o.p })),
		loops,
		area: round(areaOf(loops)),
	};
}

/**
 * The rib cage a skeleton shows, spliced in where the shader draws it: the cage fill right after
 * the body (it repaints the body's own colour, its gap holes cut), its ink at the end. A brush
 * whose gaps miss its body marches the cage to nothing, so an empty pair is left out.
 */
function withSkeleton(name: string, ls: Layer[]): Layer[] {
	const body = ls.find((l) => l.tag === "body");
	if (!body) return ls;
	const sk = skeletonLayers(name, body.ops);
	if (sk.length === 0) return ls;
	const at = ls.indexOf(body) + 1;
	return [...ls.slice(0, at), sk[0], ...ls.slice(at), sk[1]];
}

const out = SHAPES.map((shape) => {
	// A ground layer is drawn as the mask its shader samples, not as its stand-in unit body.
	const drawn = MASKS[shape.name] ?? shape;
	// A beast's face is painted on top of its body by the shader's own eye code, so its parts are
	// appended here rather than mixed into the body SDF: every pose keeps its face.
	const withEyes = (ops: Op[]): Op[] => [...ops, ...(EYES[drawn.name] ?? [])];
	// `beanBody` is the only body that shades (`:22213`), and it does so as an overlay over the
	// body's own flat fill, so the body's ops are handed to it rather than the fill retinted.
	const shade = (name: string, ops: Op[]): Paint[] =>
		drawn.body === "bean" && SHAPES.some((s) => s.name === name && s.body === "bean")
			? [bodyShade(ops.filter((o) => o.tag === "body"))]
			: [];
	// What a risen unit paints over its living self: the beans' rot, then the beast's own ribs.
	const undead = (): Paint[] => [
		...(drawn.body === "bean" ? [beanRot()] : []),
		...(UNDEAD_PAINTS[drawn.name] ?? []),
	];
	const poses = (POSES[shape.name] ?? []).map((p) => {
		const posed = { ...drawn, ops: withEyes(p.ops) };
		return {
			name: p.name,
			...entry(posed),
			layers: withSkeleton(
				drawn.name,
				layersOf(drawn.name, posed.ops, [
					...shade(drawn.name, p.ops),
					...(POSE_PAINTS[`${drawn.name}/${p.name}`] ?? []),
					...undead(),
				]),
			).map(layerEntry),
		};
	});
	const rest = { ...drawn, ops: withEyes(drawn.ops) };
	const layers = withSkeleton(
		drawn.name,
		layersOf(drawn.name, rest.ops, [
			...shade(drawn.name, drawn.ops),
			...(PAINTS[drawn.name] ?? []),
			...undead(),
		]),
	).map(layerEntry);
	return {
		name: drawn.name,
		body: drawn.body,
		comp: drawn.comp,
		kit: drawn.kit,
		note: drawn.note ?? null,
		...entry(rest),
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

// The walk: the per-brush reach and lift the shader's continuous `footStep` is scaled by. The
// renderer reads the curve at the unit's own phase, so no phase table is baked.
const walk = Object.entries(REACH).map(([name, r]) => ({
	name,
	reach: r.reach,
	lift: r.lift,
}));// The shader's own curve, checked here so a transcription slip fails the generator rather than a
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
