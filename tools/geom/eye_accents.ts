// The colours of a beast's eye parts, and the order they are painted in.
//
// Every beast is drawn by its own function in the reference shader (`c3e6031.pretty.js:22213`), and
// each paints its face by hand: a white, an iris, a slit pupil, a glint, a brow. Their geometry is
// in `eyes.ts`; this is what each part is painted in, keyed by the same tag.
//
// Kept apart from `accents.ts` so the two tables stay readable: the bean brushes' kit there, the
// beasts' faces here. `layers.ts` reads both as one table per brush.

import type { Accent } from "./accents.ts";
import { INK, IVORY } from "./accents.ts";

/**
 * Paint order for a beast's eye parts. The shader paints them at the end of its own beast
 * function, over the body and the kit, so they sit after every `STAGE`, in the order it draws them:
 * the eye, its iris, the pupil, a glint, then the brow and the lid over all of it.
 */
export const EYE_STAGE = {
	"eye.disc": 20,
	"eye.iris": 21,
	"eye.pupil": 22,
	"eye.glint": 23,
	"eye.brow": 24,
	"eye.lid": 25,
} as const;

const WHITE: [number, number, number] = [1, 1, 1];
// The beasts' own eye colours, `const vec3` beside the SDFs (`:22213`).
const GATOR_EYE: [number, number, number] = [0.86, 0.74, 0.22]; // `GATOR_EYE`
const CHEETAH_EYE: [number, number, number] = [0.93, 0.68, 0.2]; // `cheetahBean`: amber
const DRAGON_EYE: [number, number, number] = [0.98, 0.82, 0.2]; // `dragonBean`: yellow
const SNAKE_EYE_WHITE: [number, number, number] = [0.98, 0.97, 0.93]; // `vec3(0.98, 0.97, 0.93)`

/** A flat accent at its place in the eye's paint order. */
const at = (color: [number, number, number], tag: keyof typeof EYE_STAGE): Accent => ({
	color,
	blend: 0,
	mul: 1,
	stage: EYE_STAGE[tag],
});

/** A part in the body's own colour, darkened: `base * k`. */
const ofBody = (tag: keyof typeof EYE_STAGE, k: number): Accent => ({
	color: WHITE,
	blend: 1,
	mul: k,
	stage: EYE_STAGE[tag],
});

/** Per beast, the colours its eye parts are painted in, by tag. */
export const EYE_ACCENTS: Record<string, Record<string, Accent>> = {
	// `boarBean`: ivory eyeball, ink pupil (red when it charges), a brow in half its colour.
	Boar: {
		"eye.disc": at(IVORY, "eye.disc"),
		"eye.pupil": at(INK, "eye.pupil"),
		"eye.brow": ofBody("eye.brow", 0.5),
	},
	// `ratBean`: a beady ink eye with an ivory glint.
	Rat: { "eye.disc": at(INK, "eye.disc"), "eye.glint": at(IVORY, "eye.glint") },
	// `antBean`: an ink eye with an ivory glint.
	Ant: { "eye.disc": at(INK, "eye.disc"), "eye.glint": at(IVORY, "eye.glint") },
	// `apeHead`: a white eye, an ink pupil, a brow in 0.62 of its colour.
	Ape: {
		"eye.disc": at(WHITE, "eye.disc"),
		"eye.pupil": at(INK, "eye.pupil"),
		"eye.brow": ofBody("eye.brow", 0.62),
	},
	// `alligatorBean`: ivory sclera, a gold iris (`GATOR_EYE`), an ink slit pupil.
	Alligator: {
		"eye.disc": at(IVORY, "eye.disc"),
		"eye.iris": at(GATOR_EYE, "eye.iris"),
		"eye.pupil": at(INK, "eye.pupil"),
	},
	// `piranhaBean`: ivory eye, ink pupil, a brow in `dark * 0.8` (`dark = base * 0.62`).
	Piranha: {
		"eye.disc": at(IVORY, "eye.disc"),
		"eye.pupil": at(INK, "eye.pupil"),
		"eye.brow": ofBody("eye.brow", 0.62 * 0.8),
	},
	// The snake branch: a pale eye, an ink pupil, a white glint.
	Snake: {
		"eye.disc": at(SNAKE_EYE_WHITE, "eye.disc"),
		"eye.pupil": at(INK, "eye.pupil"),
		"eye.glint": at(WHITE, "eye.glint"),
	},
	// `cheetahBean`: an amber eye, an ink pupil.
	Cheetah: {
		"eye.disc": at(CHEETAH_EYE, "eye.disc"),
		"eye.pupil": at(INK, "eye.pupil"),
	},
	// `giantBean`: a big ivory eye, an ink pupil.
	Giant: { "eye.disc": at(IVORY, "eye.disc"), "eye.pupil": at(INK, "eye.pupil") },
	// `dragonBean`: a yellow eye, an ink slit pupil.
	Dragon: { "eye.disc": at(DRAGON_EYE, "eye.disc"), "eye.pupil": at(INK, "eye.pupil") },
	// `cavalryBean`: an ink eye with a white glint.
	Cavalry: { "eye.disc": at(INK, "eye.disc"), "eye.glint": at(WHITE, "eye.glint") },
};
