// The undead overlays: what a risen unit paints over its living self.
//
// `c3e6031.pretty.js:22213` has one `if (undead)` block per beast and one in `bean()`. Each paints a
// darker patch over the body it already filled, so each is a Paint here (an overlay layer), never
// part of the silhouette the SDF is marched from.
//
// - Boar: ribs through the flank, `base * 0.55`, clipped to its torso shrunk 0.15.
// - Rat: ribs, `base * 0.6`, torso shrunk 0.12.
// - Alligator: ribs, `base * 0.55`, torso shrunk 0.12.
// - Every bean: a blotch of rot, `base * 0.72`, two ellipses low on the body.
//
// The shader's rib distance is a triangular wave; a stripe of half-width `w` is the same zero set as
// `|x - centre| - w`, so each stripe is one box and the wave is their `min`. Its lens cut
// (`abs(rq.y) - reach + taper * abs(rq.x)`) is a box whose half-height is read at the stripe's own
// centre, where the stripe is 0.07 wide, so the error across one rib is `0.007 * taper`.

import { STAGE } from "./accents.ts";
import type { Paint } from "./paints.ts";
import type { Prim } from "./prims.ts";
import { B, BOAR_TORSO, E, GATOR_TORSO, RAT_TORSO } from "./shapes.ts";

const WHITE: [number, number, number] = [1, 1, 1];

/** A part in the unit's own colour, darkened: the shader's `base * mul`. */
const tone = (mul: number) => ({
	color: WHITE,
	blend: 1,
	mul,
	stage: STAGE.overlay,
});

/**
 * The shader's rib mask: three stripes either side of `c`, `half` wide and a period apart, cut by
 * the lens `|y| < reach - taper * |x|` and by the brush's torso shrunk by `shrink`.
 */
function ribs(
	c: [number, number],
	period: number,
	half: number,
	reach: number,
	taper: number,
	torso: Prim,
	shrink: number,
): Prim {
	const parts: Prim[] = [];
	for (let k = -1; k <= 1; k++) {
		const x = k / period;
		parts.push(B([c[0] + x, c[1]], [half, reach - taper * Math.abs(x)]));
	}
	return {
		k: "max",
		parts: [
			{ k: "min", parts },
			{ k: "off", by: shrink, p: torso },
		],
	};
}

/** `bean()`'s risen blotch: `min(sdEllipse(...), sdEllipse(...))` painted over the body. */
const ROT: Prim = {
	k: "min",
	parts: [E([-0.45, -0.895], [0.28, 0.2]), E([-0.2, -0.595], [0.2, 0.13])],
};

/** The paint each brush adds when risen, in the shader's paint order. */
export const UNDEAD_PAINTS: Record<string, Paint[]> = {
	Boar: [
		{
			tag: "ribs",
			accent: tone(0.55),
			ops: [
				{
					op: "u",
					tag: "ribs",
					p: ribs(
						[-0.3, -1.0],
						2.6,
						0.035,
						0.32,
						0.1,
						BOAR_TORSO,
						0.15,
					),
				},
			],
			undead: true,
		},
	],
	Rat: [
		{
			tag: "ribs",
			accent: tone(0.6),
			ops: [
				{
					op: "u",
					tag: "ribs",
					p: ribs(
						[-0.25, -0.8],
						3.0,
						0.04,
						0.26,
						0.1,
						RAT_TORSO,
						0.12,
					),
				},
			],
			undead: true,
		},
	],
	Alligator: [
		{
			tag: "ribs",
			accent: tone(0.55),
			ops: [
				{
					op: "u",
					tag: "ribs",
					p: ribs(
						[-0.15, -0.68],
						2.6,
						0.045,
						0.28,
						0.08,
						GATOR_TORSO,
						0.12,
					),
				},
			],
			undead: true,
		},
	],
};

/** The rot every bean body paints when risen, keyed by its brush name. */
export function beanRot(): Paint {
	return {
		tag: "rot",
		accent: tone(0.72),
		ops: [{ op: "u", tag: "rot", p: ROT }],
		undead: true,
	};
}
