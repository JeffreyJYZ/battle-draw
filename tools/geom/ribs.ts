// The rib overlays a risen beast paints: the shader's triangular stripe wave cut by a lens.
//
// `c3e6031.pretty.js:22213` draws each risen beast's ribs as
// `abs(fract(rq.x * P + 0.5) - 0.5) / P - w`, a triangular wave of period `1/P` and half-width
// `w`, intersected with the lens `|y| < reach - taper * |x|` and clipped to the brush's torso
// shrunk by a fixed amount. A stripe of half-width `w` is the same zero set as
// `|x - centre| - w`, so each stripe is the band that meets the lens.
//
// Kept apart from `undead.ts` so the stripe math and the paint table stay two readable files.

import { STAGE } from "./accents.ts";
import type { Accent } from "./accents.ts";
import type { Prim } from "./prims.ts";

const WHITE: [number, number, number] = [1, 1, 1];

/** A part in the unit's own colour, darkened: the shader's `base * mul`, as an overlay. */
export function tone(mul: number): Accent {
	return { color: WHITE, blend: 1, mul, stage: STAGE.overlay };
}

/**
 * One rib stripe: the band `|x - s| <= half` cut by the lens `|y| <= reach - taper * |x|`, as its
 * exact polygon. The lens is two slants meeting at `x` 0, so a band spanning it keeps that vertex;
 * away from it the stripe is a trapezoid. `null` when the band is past the lens's tip: nothing
 * there.
 */
export function lens(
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
export function ribs(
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
