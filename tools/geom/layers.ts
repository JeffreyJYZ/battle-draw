// Splits a brush's shape into the layers the reference shader actually paints, each with its own
// SDF to march, rather than one even-odd silhouette with the face cut out of it.
//
// The shader paints a unit in a fixed order and in several colours (`c3e6031.pretty.js:22213`,
// `bean()`): the feet, kit carried on the back, the body, the body overlays (`beanBody`), the face
// (`beanFace`), the headgear, then the weapon. On one single-colour silhouette every one of those is
// either a hole or lost.
//
// The eyes are the sharpest case, and the one this port had wrong: `beanFace` subtracts nothing for
// them. It paints the eye in ink, the ivory inside it, and the pupil over that, all on top of the
// body. The `s:eye` ops in `shapes.ts` approximated that with a hole, which is why the eyes read as
// gaps. The eye ops are `u` now, and they leave the body layer for two layers of their own.

import { ACCENTS, type Accent, EYE_WHITE, PUPIL } from "./accents.ts";
import { EYE_ACCENTS } from "./eye_accents.ts";
import { inkOf } from "./ink.ts";
import { BODY_SHADE, SHADE_TAG } from "./paints.ts";
import type { Paint } from "./paints.ts";
import type { Op, Prim } from "./shapes.ts";

/** One paintable layer: its own ops and colour, in the shader's paint order. */
export type Layer = {
	/** The part it is: the shape table's tag, so a reader can find the branch in the shader. */
	tag: string;
	ops: Op[];
	accent: Accent;
	/** Which limb of its pair it is (the shader moves the two on opposite phases), -1 if not one. */
	limb: number;
	/** The rim `inked()` draws around it, body radii before the unit's `INKW`; 0 for `paint()`. */
	ink: number;
	/**
	 * How far the top of this layer lifts towards white, as an overlay composited *over* the part
	 * (`beanBody`'s shading); 0 for a flat fill. Kept apart from the fill so the part's own colour
	 * stays a real fill of that colour.
	 */
	shade: number;
};

/** The tags whose `min()` parts are limbs the shader steps one at a time. */
const LIMB_TAGS = new Set(["feet", "legs"]);

/** The unit's own colour: the body layer is the tint the renderer is handed. */
export const BODY: Accent = { color: [1, 1, 1], blend: 1, mul: 1, stage: 3 };

/**
 * The eye white and its pupil, from the eye ellipses the brush carries as `eye` ops.
 *
 * `beanFace` paints `e` (the eye) in `INK`, then `white = e + 0.09 * s * INKW` in `IVORY`, then the
 * pupil at `c + (rr * 0.35, sin(look) * h * 0.35)`, `rr * 0.5` across. The white is therefore the
 * ink eye taken in by its ring width, which leaves the ink showing as the rim.
 */
function eyeLayers(eyes: Op[]): Layer[] {
	if (eyes.length === 0) return [];
	const whites: Op[] = [];
	const pupils: Op[] = [];
	for (const e of eyes) {
		const p = e.p as { c: [number, number]; r: [number, number] };
		const ring = 0.09;
		const r: [number, number] = [
			Math.max(p.r[0] - ring, 0.02),
			Math.max(p.r[1] - ring, 0.02),
		];
		whites.push({ op: "u", tag: "eye", p: { k: "e", c: p.c, r } });
		const pr = p.r[0] * 0.5;
		const c: [number, number] = [p.c[0] + p.r[0] * 0.35, p.c[1]];
		pupils.push({
			op: "u",
			tag: "pupil",
			p: { k: "e", c, r: [pr, Math.min(pr, r[1] * 0.72)] },
		});
	}
	return [
		{ tag: "eye", ops: whites, accent: EYE_WHITE, limb: -1, ink: 0, shade: 0 },
		{ tag: "pupil", ops: pupils, accent: PUPIL, limb: -1, ink: 0, shade: 0 },
	];
}

/** One part of a `min()`, retagged, so a leg pair becomes one layer per leg. */
const partOp = (part: Prim, tag: string): Op => ({ op: "u", tag, p: part });

/**
 * The layers of one brush's shape, in the shader's paint order.
 *
 * A tag the accent table does not name is the unit's own body. A `min()` of legs or feet becomes one
 * layer per part, in the table's order, so the walk can step each foot on its own phase.
 */
export function layersOf(name: string, ops: Op[], paints: Paint[] = []): Layer[] {
	const table = { ...(ACCENTS[name] ?? {}), ...(EYE_ACCENTS[name] ?? {}) };
	const out: Layer[] = [];
	const body: Op[] = [];
	const eyes: Op[] = [];
	for (const o of ops) {
		if (o.tag === "eye") {
			eyes.push(o);
			continue;
		}
		const accent = table[o.tag];
		const prim = o.p as Prim;
		if (LIMB_TAGS.has(o.tag) && prim.k === "min") {
			const tag = o.tag === "feet" ? "foot" : "leg";
			// A foot's colour is the boots the shader paints it in; the table names it `foot`.
			const boot = table.foot ?? accent ?? BODY;
			prim.parts.forEach((part, i) => {
				out.push({
					tag: `${tag}.${i}`,
					ops: [partOp(part, tag)],
					accent: boot,
					limb: i,
					ink: inkOf(tag),
					shade: 0,
				});
			});
			continue;
		}
		if (accent)
			out.push({
				tag: o.tag,
				ops: [o],
				accent,
				limb: -1,
				// An eye part's own `inked()` weight comes from the shader's call site, carried on
				// the op; every other part takes its tag's.
				ink: o.ink ?? inkOf(o.tag),
				shade: 0,
			});
		else body.push(o);
	}
	if (body.length > 0)
		out.push({ tag: "body", ops: body, accent: BODY, limb: -1, ink: inkOf("body"), shade: 0 });
	out.push(...eyeLayers(eyes));
	// The `paint()` calls over an existing part, which the silhouette never contains.
	out.push(
		...paints.map((p) => ({
			tag: p.tag,
			ops: p.ops,
			accent: p.accent,
			limb: -1,
			ink: inkOf(p.tag),
			shade: p.tag === SHADE_TAG ? BODY_SHADE : 0,
		})),
	);
	// The shader's own order, so the renderer never sorts at draw time.
	out.sort(
		(a, b) => a.accent.stage - b.accent.stage || a.tag.localeCompare(b.tag),
	);
	return merge(out);
}

/**
 * Fold layers that share a tag and a colour into one fill: a brush's two goggles, two quiver arrows
 * and two bubbles are one part of the drawing, and two fills for them would cost more per unit for
 * no different a picture. Limbs are kept apart whatever their tag, because the walk moves them.
 */
function merge(layers: Layer[]): Layer[] {
	const out: Layer[] = [];
	for (const l of layers) {
		const twin = out.find(
			(o) =>
				o.tag === l.tag &&
				o.limb === -1 &&
				l.limb === -1 &&
				o.accent.color.join() === l.accent.color.join() &&
				o.accent.mul === l.accent.mul &&
				o.accent.blend === l.accent.blend,
		);
		if (twin) twin.ops.push(...l.ops);
		else out.push(l);
	}
	return out;
}
