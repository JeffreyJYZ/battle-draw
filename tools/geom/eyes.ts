// The beasts' eyes, transcribed from the reference shader (`c3e6031.pretty.js:22213`).
//
// Every beast is drawn by its own function in the shader, and each paints its face by hand: a
// white, an iris, a slit pupil, a glint, a brow. None of that is part of the body SDF, so it lives
// here rather than in `shapes.ts`, and `gen.ts` appends these ops to the brush after its own. The
// colours each part is painted are in `accents.ts` under the same tags, in `EYE_STAGE` order.
//
// Coordinates are body radii from the feet, -y up, in the frame the brush is drawn in. When the
// shader's own frame differs from the port's drawing (the shader scales a head, or places it
// elsewhere), the comment says so and the part is placed relative to the drawn head.

import { add, C, E, type Op, T } from "./shapes.ts";

/** `sdCircle` in the eye's own frame: a disc of `r` at `c`. */
export const EYES: Record<string, Op[]> = {
	// `boarBean`: at rest the head frame is `h = g - (0.62, -1.02)` unrotated, exactly as drawn.
	// An ivory eyeball inked at 0.07, an ink pupil, a heavy brow in half the body colour.
	Boar: [
		add(C([0.99, -1.16], 0.235), "eye.disc", 0.07),
		add(C([1.05, -1.14], 0.10935), "eye.pupil"),
		add(T([0.73, -1.39], [1.24, -1.32], 0.075, 0.075), "eye.brow"),
	],
	// `ratBean`: a beady ink eye with an ivory glint, both `paint()` (no rim).
	Rat: [
		add(C([0.95, -0.98], 0.13), "eye.disc", 0),
		add(C([0.98, -1.02], 0.045), "eye.glint"),
	],
	// `antBean`: an ink eye with an ivory glint, `hr * 0.28` at `h - (hr*0.35, -hr*0.2)` with
	// `hr = 0.28`, both `paint()` (no rim). The port's head is at (0.55, -0.9) and the shader's at
	// `h`'s (0.72, -0.95), so the eye keeps the shader's offset from the head.
	Ant: [
		add(C([0.648, -0.956], 0.0784), "eye.disc", 0),
		add(C([0.6676, -0.984], 0.0252), "eye.glint"),
	],
	// `apeHead`: a white eye, an ink pupil, the brow a dark ellipse turned 0.12. The head is drawn
	// 1.12 times bigger about `APE_NECK`; the port's head ellipse is (0.85, -1.9), so the parts
	// sit at the shader's skull-relative offsets from it.
	Ape: [
		add(C([1.01, -1.84], 0.1), "eye.disc", 0.6 * 0.0873),
		add(C([1.04, -1.83], 0.055), "eye.pupil"),
		{
			op: "u",
			tag: "eye.brow",
			p: { k: "rot", ang: 0.12, c: [1.0, -1.97], p: E([0, 0], [0.31, 0.1]) },
		},
	],
	// `alligatorBean`: an ivory disc inked at 0.06, a gold iris and an ink slit pupil, on the
	// bump the shader calls `sdCircle(e, 0.25)`. The port's bump is at (0.55, -1.05).
	Alligator: [
		add(C([0.55, -1.05], 0.17), "eye.disc", 0.06),
		add(C([0.6, -1.04], 0.1), "eye.iris"),
		add(E([0.61, -1.04], [0.04, 0.09]), "eye.pupil"),
	],
	// `piranhaBean`: ivory inked at 0.06, an ink pupil, a cross brow. The port draws it in the
	// shader's own `b` frame, so these are its coordinates.
	Piranha: [
		add(C([0.5, -0.18], 0.19), "eye.disc", 0.06),
		add(C([0.55, -0.17], 0.1), "eye.pupil"),
		add(T([0.3, -0.42], [0.7, -0.3], 0.045, 0.045), "eye.brow"),
	],
	// The snake branch: a pale disc inked at 0.6 of the body rim, an ink pupil and a white glint
	// at `SNAKE_EYE_AT (0.22, -0.2)`, `SNAKE_EYE` 0.27. The port draws the head in the shader's
	// `hq` units shifted to (0, -1.5), with no `SNAKE_HEAD_SCALE`.
	Snake: [
		add(C([-1.28, -0.2], 0.27), "eye.disc", 0.6 * 0.0873),
		add(E([-1.18, -0.19], [0.13, 0.16]), "eye.pupil"),
		add(C([-1.14, -0.27], 0.045), "eye.glint"),
	],
	// `cheetahBean`: an amber eye inked at 0.05, a narrow ink pupil. The head turns about
	// `hc (1.3, -1.78)`; the port draws its head ellipse at (1.1, -2.05).
	Cheetah: [
		add(E([1.23, -2.13], [0.11, 0.09]), "eye.disc", 0.05),
		add(E([1.26, -2.13], [0.04, 0.07]), "eye.pupil"),
	],
	// `giantBean`: one big ivory eye, `sdCircle(e, 0.31)`, `e = f - (0.02, -0.12)` in the face
	// frame `f = (gb - hc) / GIANT_HEAD` about `hc (0.3, -2.22)`, with an ink pupil `0.15` across
	// at the look: the shader paints `sdCircle(e - look, ...)`, so the pupil sits at
	// `+look * GIANT_HEAD` from the eye disc centre. At rest `look (0.1, 0.03) * 1.25 = (0.125,
	// 0.0375)`, putting it at `[0.45, -2.3325]`. The frame is 1.25 times the body's, so radii and
	// ink scale; `pupil_part` carries it by `+look * GIANT_HEAD` from there.
	Giant: [
		add(C([0.325, -2.37], 0.3875), "eye.disc", 0.0625),
		add(C([0.45, -2.3325], 0.1875), "eye.pupil"),
	],
	// `dragonBean`: a yellow eye, `sdEllipse(e, (0.1, 0.075))` inked at 0.05, an ink slit pupil,
	// `h = (g - n2) / DRAGON_HEAD` about `n2 (1.45, -2.35)` at rest.
	Dragon: [
		add(E([1.72, -2.485], [0.135, 0.101]), "eye.disc", 0.0675),
		add(E([1.693, -2.485], [0.0297, 0.0878]), "eye.pupil"),
	],
	// `cavalryBean`: an ink eye and a white highlight at `gn - (1.52, -2.34)`, both `paint()` (no
	// rim), placed on the port's horse head at (1.15, -1.95), its muzzle's own offset from the
	// shader's.
	Cavalry: [
		add(C([1.07, -2.19], 0.075), "eye.disc", 0),
		add(C([1.09, -2.22], 0.025), "eye.glint"),
	],
};
