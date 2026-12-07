// Two passes of the layer split, kept apart from `layers.ts` so each file stays one job:
// the eye white and its pupil (from the brush's `eye` ops), and the fold that merges twins.

import { EYE_WHITE, PUPIL } from "./accents.ts";
import type { Layer } from "./layers.ts";
import type { Op } from "./shapes.ts";

/**
 * The eye white and its pupil, from the eye ellipses the brush carries as `eye` ops.
 *
 * `beanFace` paints `e` (the eye) in `INK`, then `white = e + 0.09 * s * INKW` in `IVORY`, then the
 * pupil at `c + (rr * 0.35, sin(look) * h * 0.35)`, `rr * 0.5` across. The white is therefore the
 * ink eye taken in by its ring width, which leaves the ink showing as the rim.
 */
export function eyeLayers(eyes: Op[]): Layer[] {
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
		{
			tag: "eye",
			ops: whites,
			accent: EYE_WHITE,
			limb: -1,
			ink: 0,
			shade: 0,
			pivot: [0, 0],
			undead: false,
			skeletal: false,
		},
		{
			tag: "pupil",
			ops: pupils,
			accent: PUPIL,
			limb: -1,
			ink: 0,
			shade: 0,
			pivot: [0, 0],
			undead: false,
			skeletal: false,
		},
	];
}

/**
 * Fold layers that share a tag and a colour into one fill: a brush's two goggles, two quiver arrows
 * and two bubbles are one part of the drawing, and two fills for them would cost more per unit for
 * no different a picture. Limbs are kept apart whatever their tag, because the walk moves them.
 */
export function merge(layers: Layer[]): Layer[] {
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
