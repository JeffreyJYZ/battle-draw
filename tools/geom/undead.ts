// The undead overlays: what a risen unit paints over its living self.
//
// `c3e6031.pretty.js:22213` has one `if (undead)` block per beast and one in `bean()`. Each paints a
// darker patch over the body it already filled, so each is a Paint here (an overlay layer), never
// part of the silhouette the SDF is marched from.
//
// - Boar: ribs through the flank, `base * 0.55`, clipped to its torso shrunk 0.15.
// - Rat: ribs, `base * 0.6`, torso shrunk 0.12.
// - Alligator: ribs, `base * 0.55`, torso shrunk 0.12.
// - Every bean: a blotch of rot, `base * 0.72`, two ellipses low on the body, inside its inked
//   edge (`max(rot1, body + OL)`, `bean()`).
//
// The shader's rib distance is a triangular wave; a stripe of half-width `w` is the same zero set as
// `|x - centre| - w`, so each stripe is the band that meets the lens `|y| < reach - taper * |x|`.
// That intersection is transcribed exactly below: a box with the lens read at the stripe's centre
// would be `2 * w * taper` wrong at the stripe's own corners.

import { STAGE } from "./accents.ts";
import { OL_BASE } from "./ink.ts";
import type { Paint } from "./paints.ts";
import type { Prim } from "./prims.ts";
import { BOAR_TORSO, E, GATOR_TORSO, RAT_TORSO } from "./shapes.ts";

const WHITE: [number, number, number] = [1, 1, 1];

/** A part in the unit's own colour, darkened: the shader's `base * mul`. */
const tone = (mul: number) => ({
	color: WHITE,
	blend: 1,
	mul,
	stage: STAGE.overlay,
});

/**
 * One rib stripe: the band `|x - s| <= half` cut by the lens `|y| <= reach - taper * |x|`, as its
 * exact polygon. The lens is two slants meeting at `x` 0, so a band spanning it keeps that vertex;
 * away from it the stripe is a trapezoid. `null` when the band is past the lens's tip: nothing
 * there.
 */
function lens(
	s: number,
	half: number,
	reach: number,
	taper: number,
): Prim | null {
	const x0 = s - half;
	const x1 = s + half;
	const tip = reach / taper;
	const lo = Math.max(x0, -tip);
	const hi = Math.min(x1, tip);
	if (hi - lo < 1e-4) return null;
	const y = (x: number) => reach - taper * Math.abs(x);
	const pts: [number, number][] = [[lo, y(lo)]];
	if (lo < 0 && hi > 0) pts.push([0, reach]);
	pts.push([hi, y(hi)], [hi, -y(hi)]);
	if (lo < 0 && hi > 0) pts.push([0, -reach]);
	pts.push([lo, -y(lo)]);
	return { k: "p", pts };
}

/**
 * The shader's rib mask: three stripes either side of `c`, `half` wide and a period apart, each cut
 * by the lens `|y| < reach - taper * |x|` as the real intersection (see `lens`), then the brush's
 * torso shrunk by `shrink`.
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
		const stripe = lens(k / period, half, reach, taper);
		if (stripe) parts.push({ k: "tr", d: c, p: stripe });
	}
	return {
		k: "max",
		parts: [
			{ k: "min", parts },
			{ k: "off", by: shrink, p: torso },
		],
	};
}

/**
 * `bean()`'s risen blotch: `min(sdEllipse(...), sdEllipse(...))` over the body, inside its inked
 * edge: `paint(acc, max(rot1, sdEllipse(g - bodyC, bodyR) + OL), ...)`. The lobes are `bodyC`'s
 * offsets (`-0.45, 0.45`) and (`0.2, 0.75`), and `OL` is baked at its base width `OL_BASE` (the
 * unit's `INKW` scaling is a runtime value).
 */
const ROT: Prim = {
	k: "max",
	parts: [
		{ k: "min", parts: [E([-0.45, -0.895], [0.28, 0.2]), E([0.2, -0.595], [0.2, 0.13])] },
		{ k: "off", by: OL_BASE, p: E([0, -1.345], [1.02, 1.125]) },
	],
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
