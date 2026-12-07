// The undead overlays: what a risen unit paints over its living self.
//
// `c3e6031.pretty.js:22213` has one `if (undead)` block per beast and one in `bean()`. Each paints a
// darker patch over the body it already filled, so each is a Paint here (an overlay layer), never
// part of the silhouette the SDF is marched from.
//
// - Boar, Rat, Alligator, Cheetah: ribs through the flank, `base * 0.55` (a rat's `0.6`), clipped
//   to the brush's torso shrunk by 0.12-0.15.
// - Giant: rot, `base * 0.65`, two lobes clipped to its bulk, and, instead of its club, a bare
//   forearm `inked()` in its own colour.
// - Frog: rot, `base * 0.62`, two lobes clipped to its body. This port has no Frog brush (the
//   reference draws it as an unpaintable prop, `faction: Props`, and nothing in `src/data.rs`
//   spawns one), so the entry is the transcription only: it applies the day a Frog is added.
// - Every bean: a blotch of rot, `base * 0.72`, two ellipses low on the body, inside its inked
//   edge (`max(rot1, body + OL)`, `bean()`).
//
// The rot's clip is baked at `OL_MAX`, the widest ink a unit can carry (see `ink.ts`), so the
// patch never exceeds the inked body at any radius; `OL_BASE` alone was narrower than a small
// unit's rim.

import { OL_MAX } from "./ink.ts";
import type { Paint } from "./paints.ts";
import type { Prim } from "./prims.ts";
import { ribs, tone } from "./ribs.ts";
import {
	BEAN_BODY,
	BOAR_TORSO,
	C,
	CHEETAH_TORSO,
	E,
	GATOR_TORSO,
	GIANT_BULK,
	RAT_TORSO,
	S,
	T,
} from "./shapes.ts";

/** One rib overlay: `mul` of the body's colour, the mask from `ribs`. */
function ribbed(
	mul: number,
	c: [number, number],
	period: number,
	half: number,
	reach: number,
	taper: number,
	torso: Prim,
	shrink: number,
): Paint {
	return {
		tag: "ribs",
		accent: tone(mul),
		ops: [{ op: "u", tag: "ribs", p: ribs(c, period, half, reach, taper, torso, shrink) }],
		undead: true,
	};
}

/** One rot overlay: `mul` of the body's colour, two lobes clipped to the inked body. */
function rotted(mul: number, lobes: Prim, body: Prim): Paint {
	return {
		tag: "rot",
		accent: tone(mul),
		ops: [
			{
				op: "u",
				tag: "rot",
				p: { k: "max", parts: [lobes, { k: "off", by: OL_MAX, p: body }] },
			},
		],
		undead: true,
	};
}

/** The two rot lobes `min()` of a blob's risen patch. */
const lobes = (a: [number, number, number, number], b: [number, number, number, number]): Prim => ({
	k: "min",
	parts: [E([a[0], a[1]], [a[2], a[3]]), E([b[0], b[1]], [b[2], b[3]])],
});

/**
 * `frogBean`'s body at rest, the clip of its rot: body, head and haunch smin'd, then the two eye
 * bumps. `inside` in the shader is this plus `OL`.
 */
const FROG_BODY: Prim = S(
	0.12,
	S(
		0.1,
		S(
			0.25,
			S(0.25, E([-0.1, -0.54], [0.86, 0.5]), E([0.56, -0.84], [0.48, 0.32])),
			{ k: "rot", ang: 0.35, c: [-0.5, -0.42], p: E([-0.5, -0.42], [0.42, 0.3]) },
		),
		C([0.36, -1.12], 0.21),
	),
	C([0.7, -1.09], 0.23),
);

/** The paint each brush adds when risen, in the shader's paint order. */
export const UNDEAD_PAINTS: Record<string, Paint[]> = {
	Boar: [ribbed(0.55, [-0.3, -1.0], 2.6, 0.035, 0.32, 0.1, BOAR_TORSO, 0.15)],
	Rat: [ribbed(0.6, [-0.25, -0.8], 3.0, 0.04, 0.26, 0.1, RAT_TORSO, 0.12)],
	Alligator: [ribbed(0.55, [-0.15, -0.68], 2.6, 0.045, 0.28, 0.08, GATOR_TORSO, 0.12)],
	Cheetah: [ribbed(0.55, [0.2, -1.3], 2.8, 0.03, 0.25, 0.1, CHEETAH_TORSO, 0.12)],
	Giant: [
		rotted(0.65, lobes([-0.45, -1.4, 0.3, 0.2], [-0.2, -2.25, 0.18, 0.12]), GIANT_BULK),
		{
			// Its risen arm replaces the club: `inked(acc, sdTaper(g, shoulder, (1.3,-1.32),
			// 0.32, 0.26), base, OL_BASE, aa)`, shoulder at (0.36,-1.22).
			tag: "arm.risen",
			accent: tone(1.0),
			ops: [{ op: "u", tag: "arm.risen", p: T([0.36, -1.22], [1.3, -1.32], 0.32, 0.26) }],
			undead: true,
		},
	],
	Frog: [rotted(0.62, lobes([-0.3, -0.85, 0.22, 0.14], [0.35, -0.45, 0.15, 0.1]), FROG_BODY)],
};

/** The rot every bean body paints when risen, keyed by its brush name. */
export function beanRot(): Paint {
	return rotted(0.72, lobes([-0.45, -0.895, 0.28, 0.2], [0.2, -0.595, 0.2, 0.13]), BEAN_BODY);
}
