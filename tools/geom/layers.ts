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

import { ACCENTS, type Accent } from "./accents.ts";
import { EYE_ACCENTS } from "./eye_accents.ts";
import { inkOf } from "./ink.ts";
import { eyeLayers, merge } from "./layer_parts.ts";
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
	/**
	 * The point a part bends about, body radii: an ear's base, a gut's middle. Only the movable
	 * parts read it; everything else carries (0, 0).
	 */
	pivot: [number, number];
	/** Drawn only for a risen unit: the shader's `if (undead)` blocks (`:22213`). */
	undead: boolean;
	/** Drawn only when the skeleton bit is set (`skeletal`, `:22213`): the rib cage. */
	skeletal: boolean;
};

/** The tags whose `min()` parts are limbs the shader steps one at a time. */
const LIMB_TAGS = new Set(["feet", "legs"]);

/** The unit's own colour: the body layer is the tint the renderer is handed. */
export const BODY: Accent = { color: [1, 1, 1], blend: 1, mul: 1, stage: 3 };

/** One part of a `min()`, retagged, so a leg pair becomes one layer per leg. */
const partOp = (part: Prim, tag: string): Op => ({ op: "u", tag, p: part });

/**
 * The leg that joins a standing bean's boot to its body, or null: `beanFeet`'s two ellipses
 * (`FEET`, r (0.33, 0.2) at (±0.42, -0.18)) only just kiss the body ellipse (bottom -0.32 at
 * x ±0.42 against the boot's top -0.38), so at any stride the boot floats as its own island.
 * The taper runs from inside the body (0, -1.0) to the boot's centre and rides in the boot's
 * own layer — same accent, one loop, no extra layer against the op budget — so it shifts with
 * the foot exactly as the shader shifts the foot, and the body painted over it hides its top.
 * The hip sits on the body's centre line, not above the boot: a foot at full stride is shifted
 * ±0.75, and a hip above the boot would shift out of the body with it, leaving the leg a post
 * beside the torso; (0, -1.0) shifted ±0.75 stays inside the body (half-width 0.93 there), so
 * the leg angles out of the body at every phase. The prone boots (centres at y -0.3) keep the
 * legs `poses.ts` already gives them.
 */
function standingLeg(part: Prim): Prim | null {
	if (part.k !== "e") return null;
	if (Math.abs(Math.abs(part.c[0]) - 0.42) > 0.001) return null;
	if (Math.abs(part.c[1] + 0.18) > 0.001) return null;
	return { k: "t", a: [0, -1.0], b: part.c, ra: 0.19, rb: 0.15 };
}

/** The point a tag bends about: an ear's wide base, a round ear's or a gut's centre. */
function pivotOf(tag: string, p: Prim): [number, number] {
	if (tag === "ear.flop") {
		if (p.k === "t") return p.a;
		if (p.k === "c" || p.k === "e") return p.c;
	}
	if (tag === "gut" && p.k === "e") return p.c;
	return [0, 0];
}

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
			// A foot's colour is the boots the shader paints it in; the table names it `foot`. A
			// limb can name its own (`leg.0`), for a pair the shader paints in another tone.
			prim.parts.forEach((part, i) => {
				const boot =
					table[`${tag}.${i}`] ?? table.foot ?? accent ?? BODY;
				const leg = tag === "foot" ? standingLeg(part) : null;
				out.push({
					tag: `${tag}.${i}`,
					ops: leg ? [partOp(leg, tag), partOp(part, tag)] : [partOp(part, tag)],
					accent: boot,
					limb: i,
					ink: inkOf(tag),
					shade: 0,
					pivot: [0, 0],
					undead: false,
					skeletal: false,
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
				pivot: pivotOf(o.tag, prim),
				undead: false,
				skeletal: false,
			});
		else body.push(o);
	}
	if (body.length > 0)
		out.push({
			tag: "body",
			ops: body,
			accent: BODY,
			limb: -1,
			ink: inkOf("body"),
			shade: 0,
			pivot: [0, 0],
			undead: false,
			skeletal: false,
		});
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
			pivot: p.ops[0] ? pivotOf(p.tag, p.ops[0].p as Prim) : [0, 0],
			undead: p.undead ?? false,
			skeletal: false,
		})),
	);
	// The shader's own order, so the renderer never sorts at draw time.
	out.sort(
		(a, b) => a.accent.stage - b.accent.stage || a.tag.localeCompare(b.tag),
	);
	return merge(out);
}
