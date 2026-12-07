// The `paint()` calls the shader makes *inside* an existing part: a shield's face, a robe's hem,
// a zombie's teeth, a bean's lit-from-above shading. Each is a second fill over geometry that is
// already drawn, so each becomes an overlay layer of its own, in the shader's paint order
// (`beanBody`'s overlays, `beanFace`'s mouth, `romanShield`'s trim).
//
// They are listed here rather than in `shapes.ts` on purpose: a paint never changes the silhouette,
// so it must not enter the op list the silhouette is marched from. `layers.ts` appends these to the
// layer list only, which is why adding one cannot move a brush's outline.

import type { Accent } from "./accents.ts";
import { STAGE } from "./accents.ts";
import { B, E, type Op, type Op as ShapeOp, add, sub } from "./shapes.ts";

/** One paint: the layer it draws as, and the ops that make its shape. */
export type Paint = {
	tag: string;
	accent: Accent;
	ops: ShapeOp[];
	/** Drawn only for a risen unit: the shader's `if (undead)` blocks (`:22213`). */
	undead?: boolean;
};

/** A flat accent: no body tint mixed in, no darkening, at `stage`. */
const flat = (color: [number, number, number], stage: number): Accent => ({
	color,
	stage,
	blend: 0,
	mul: 1,
});

/** `o(186, 124, 44)`: `ROMAN_SHIELD`, "Shield face" (`c3e6031.pretty.js:20333`). */
const ROMAN_SHIELD: [number, number, number] = [186 / 255, 124 / 255, 44 / 255];
/** `GOLD_PLUME`, "Gold (plume, cross, mage trim)" (`:20381`): the robe's hem. */
const GOLD_PLUME: [number, number, number] = [0.95, 0.74, 0.22];
/** `beanFace` zombie mouth, `vec3(0.93, 0.9, 0.74)` (`:22213`): the teeth. */
const TEETH: [number, number, number] = [0.93, 0.9, 0.74];

/** The Roman's shield centre and half-size, as `shapes.ts` places the `shield` op. */
const SHIELD_C: [number, number] = [0.75, -0.795];
/** `beanBody`'s centre, `BODY_C (0,-1.345)`: the mage's hem is measured off it (`q = g - c`). */
const BODY_C: [number, number] = [0, -1.345];

/**
 * `romanShield` v0 (`:22213`): `paint(acc, max(abs(sdBox(s, (0.16,0.66))) - 0.05, shield + OL),
 * ROMAN_SHIELD, aa)` — a ring of half-width 0.05 just inside the shield's edge, in the shield-face
 * brown. `abs(sdBox(h)) - w` is the band between that box grown by `w` (an offset box rounds its
 * corners by `w`) and the box shrunk by it, which is what the two ops march.
 */
function shieldFace(): Paint {
	const ops: ShapeOp[] = [
		add(B(SHIELD_C, [0.16, 0.66], 0.05), "shield.face"),
		sub(B(SHIELD_C, [0.16, 0.66], -0.05), "shield.face"),
	];
	return { tag: "shield.face", accent: flat(ROMAN_SHIELD, STAGE.weapon), ops };
}

/**
 * The mage's robe (`beanBody` shape 21, `:22213`): `paint(acc, max(inner, abs(q.y - 0.82) - 0.1),
 * GOLD_PLUME, aa)` — a gold hem 0.2 deep across the robe, clipped to the body's inner. `q = g - c`,
 * so the band's edges sit at `g.y = BODY_C.y + 0.82 ± 0.1`.
 */
function robeBand(): Paint {
	const y = BODY_C[1] + 0.82; // -0.525
	const body = E(BODY_C, [1.02, 1.125]);
	const band = {
		k: "clip",
		y: y + 0.1,
		above: true,
		p: { k: "clip", y: y - 0.1, above: false, p: body },
	} as const;
	return {
		tag: "robe.band",
		accent: flat(GOLD_PLUME, STAGE.overlay),
		ops: [add(band, "robe.band")],
	};
}

/**
 * The zombie's teeth, at each end of the jaw's travel (`beanFace` kind 1, `:22213`). Both are at
 * `s = 1.0`, the scale `bean()` hands `beanFace`.
 *
 * - gaping (`jaw > 1.12`): four fangs `sdEllipse(c - (tx, -rad.y * 0.85), (0.04, 0.07))` along the
 *   mouth's centre line;
 * - clamped shut (`jaw < 0.15`): one rounded row `sdBox(c, (0.25,0.07)) - 0.03`.
 *
 * `c` is the mouth's centre, `m = (ex + 0.05, EYE_Y + 0.55)`, dropped a further `0.05`.
 */
function teeth(): [Paint, Paint] {
	const m: [number, number] = [0.33, -1.11]; // ex 0.28 + 0.05, EYE_Y -1.66 + 0.55
	const c: [number, number] = [m[0], m[1] + 0.05];
	const fangs: ShapeOp[] = [-0.16, -0.055, 0.05, 0.155].map((tx) =>
		add(E([c[0] + tx, c[1] - 0.256 * 0.85], [0.04, 0.07]), "teeth"),
	);
	const row = add(B(c, [0.25, 0.07], 0.03), "teeth");
	const accent = flat(TEETH, STAGE.pupil);
	return [
		{ tag: "teeth", accent, ops: fangs },
		{ tag: "teeth", accent, ops: [row] },
	];
}

/** The `paint()` calls each brush carries at rest: over an existing part, in its paint order. */
export const PAINTS: Record<string, Paint[]> = {
	Roman: [shieldFace()],
	Mage: [robeBand()],
};

/** The paints a named pose adds, keyed `Brush/pose`: the zombie's jaw has one mouth per end. */
export const POSE_PAINTS: Record<string, Paint[]> = {
	"Zombie/jaw-open": [teeth()[0]],
	"Zombie/jaw-shut": [teeth()[1]],
};

/** The shade overlay's tag, so the renderer and the tests can name it. */
export const SHADE_TAG = "body.shade";

/**
 * `beanBody`'s lit-from-above shading (`c3e6031.pretty.js:22213`): `paint(acc, inner, mix(fill,
 * vec3(1.0), 0.16 * (1.0 - down)), aa)`, `down = smoothstep(-1, 1, q.y / rad.y)`.
 *
 * An **overlay**, not a tinted body fill: the body keeps its own flat colour, so a unit's own colour
 * is still a real fill of that colour, and this layer composites `white` at alpha `0.16 -> 0` down
 * the part — which is exactly `mix(fill, white, 0.16 * (1 - down))` over it. It is given the body's
 * own ops, so it shades that silhouette and can never spill past it.
 */
export function bodyShade(bodyOps: ShapeOp[]): Paint {
	return {
		tag: SHADE_TAG,
		accent: flat([1, 1, 1], STAGE.overlay),
		ops: bodyOps.map((o) => ({ ...o, tag: SHADE_TAG }) as ShapeOp),
	};
}

/** How far the top of the body lifts towards white: the overlay's alpha at its top edge. */
export const BODY_SHADE = 0.16;
