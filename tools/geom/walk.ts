// The walk cycle: the shader's own `footStep` curve, and the per-brush reach it is scaled by.
//
// `c3e6031.pretty.js:22213`, the unit fragment shader:
//
//   vec2 footStep(float ph) {
//     float u = fract(ph / 6.28318);
//     if (u < 0.5) return vec2(1.0 - 4.0 * u, 0.0);            // planted, sliding back under the body
//     float w = (u - 0.5) * 2.0;
//     return vec2(-1.0 + 2.0 * smoothstep(0.0, 1.0, w), sin(3.14159 * w));  // lifted, swung forward
//   }
//
// So a foot is planted for half the cycle and steps for the other half, and a second foot at
// `ph + 3.14159` is half a cycle behind it: the two alternate, which is the whole walk. The
// displacement is `footStep(ph) * (reach, lift) * amp`, in body radii, with `amp` the shader's
// `clamp(walk.y, 0, 1)`.
//
// The reaches are the shader's own constants: each type's `Gait.stride` is `4 * reach` of its
// drawing, so a planted foot does not slide. The bean's feet are two `sdEllipse`s inside one
// `min()`, so each is separable and this is exact for them. The beasts' legs are re-drawn between
// a fixed hip and a moving ankle, which a rigid offset only approximates: see `LEG_APPROX`.

export type Step = { x: number; y: number };

/** The shader's `footStep`: where a foot is at phase `ph` (radians), in its own reach units. */
export function footStep(ph: number): Step {
	const twoPi = 6.283185307179586;
	let u = (ph / twoPi) % 1;
	if (u < 0) u += 1;
	if (u < 0.5) return { x: 1 - 4 * u, y: 0 };
	const w = (u - 0.5) * 2;
	const s = w * w * (3 - 2 * w); // smoothstep(0, 1, w)
	return { x: -1 + 2 * s, y: Math.sin(Math.PI * w) };
}

/** The two phases a static silhouette carries: one foot forward, then the other. */
export const WALK_PHASES = [0, Math.PI] as const;
export const WALK_NAMES = ["left", "right"] as const;

/** How far a foot reaches forward and back, and how high it lifts, per brush (`:22213`). */
export type Reach = { reach: number; lift: number; parity: number };

// The shader moves each foot by `footStep(ph + parity * PI)`, so the parity is the shader's own
// pairing: the first leg of a pair steps on the cycle, the second half a cycle later.
const BEAN: Reach = { reach: 0.75, lift: 0.16, parity: 0 }; // BEAN_REACH, `vec2(BEAN_REACH, 0.16)`
const DIGITIGRADE: Reach = { reach: 0.7, lift: 0.18, parity: 0 }; // APE_REACH, `(APE_REACH, 0.18)`
export const REACH: Record<string, Reach> = {
	// A bean's two feet, and the same curve for the boots it wears.
	Soldier: BEAN,
	Flamethrower: BEAN,
	Sniper: BEAN,
	Roman: BEAN,
	Grenadier: BEAN,
	Archer: BEAN,
	Ninja: BEAN,
	Zombie: BEAN,
	Mage: BEAN,
	Necromancer: BEAN,
	// The beasts: their own reach from the same shader, one foot pair each.
	Boar: { reach: 0.4, lift: 0.12, parity: 0 }, // BOAR_REACH, `(BOAR_REACH, 0.12)`
	Rat: { reach: 0.35, lift: 0.1, parity: 0 }, // RAT_REACH, `(RAT_REACH, 0.1)`
	Ant: { reach: 0.3, lift: 0.1, parity: 0 }, // ANT_REACH
	Ape: DIGITIGRADE,
	Cheetah: { reach: 0.45, lift: 0.16, parity: 0 }, // CHEETAH_REACH, `(CHEETAH_REACH, 0.16)`
	Alligator: { reach: 0.32, lift: 0.1, parity: 0 }, // GATOR_REACH, `(GATOR_REACH, 0.1)`
	Dragon: { reach: 0.45, lift: 0.14, parity: 0 }, // DRAGON_REACH, `(DRAGON_REACH, 0.14)`
	Giant: { reach: 0.6, lift: 0.22, parity: 0 }, // GIANT_REACH, `st.y * 0.22`
	Cavalry: { reach: 0.85, lift: 0.2, parity: 0 }, // HORSE_REACH
};

/**
 * What cannot be drawn exactly, said plainly so a reader can check it rather than trust it.
 *
 * A bean's foot is one `sdEllipse` in a `min()`, so offsetting it moves exactly what the shader
 * moves. A beast's leg is a `sdTaper` drawn from a *fixed* hip to a moving ankle (a boar's
 * `hipK = (x, -0.8 + lay)`, its foot `(x + st.x * reach, -0.12 - st.y * lift)`), so the shader also
 * rotates and stretches the leg; a rigid offset of the whole leg, applied here, gets the foot to
 * the right place with the hip moving half as far as it should. That is the approximation.
 */
export const LEG_APPROX =
	"a beast's leg is a taper re-drawn between a fixed hip and a moving ankle; " +
	"this port translates the whole leg instead, so the hip travels with the foot";

/** The offset a limb of `k`th parity takes at walk phase `ph`, in body radii, feet frame (-y up). */
export function limbOffset(r: Reach, ph: number, limb: number): Step {
	const s = footStep(ph + (limb % 2 === 0 ? r.parity : r.parity + Math.PI));
	// The shader's `-a.y` on the foot's y: a lifted foot moves up the screen, which is -y here.
	return { x: s.x * r.reach, y: -s.y * r.lift };
}
