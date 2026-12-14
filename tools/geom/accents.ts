// The colours the reference shader paints each part in, and which part of a brush each tag is.
//
// Every colour is either a `u_palette` entry (`c3e6031.pretty.js:20201`-`:20411`, one `key`/`rgb`
// pair each) or a `const vec3` beside the SDFs (`:22213`). The cited line is the palette row, so a
// colour can be checked against the bundle rather than trusted to a memory of which brush used it.
//
// A part is painted `(colour * (1 - blend) + bodyTint * blend) * mul`: `blend` is how much of the
// unit's own colour the shader mixes in (a slime's bubble is `mix(base, white, 0.45)`), and `mul`
// darkens it (a ninja's sash is `fill * 0.62`).
//
// `stage` is the order `bean()` paints in: feet, then carried-on-the-back kit, the body, the body
// overlays (`beanBody`), the face (`beanFace`), the headgear, and the weapon last. The layers array
// is generated already sorted by it, so the renderer draws front to back without sorting.

export type Accent = {
	color: [number, number, number];
	/** Weight of the unit's own body colour mixed in, 0..1. */
	blend: number;
	/** Multiplier applied after the blend (`fill * 0.62`). */
	mul: number;
	/** Paint order, one stage per part of `bean()`. */
	stage: number;
};

/** Paint order: `bean()`'s own sequence (`:22213`). */
export const STAGE = {
	feet: 0,
	back: 1,
	body: 2,
	overlay: 3,
	eye: 4,
	pupil: 5,
	head: 6,
	weapon: 7,
} as const;

/**
 * Paint order for a beast's eye parts. The shader paints them at the end of its own beast
 * function, over the body and the kit (`boarBean`, `giantBean`, `:22213`), so they sit after every
 * `STAGE`, in the order the shader draws them: the eye, its iris, the pupil, a glint, then the brow
 * and the lid over all of it.
 */
// (The eye parts' colours and this order live together in `eye_accents.ts`.)

const A = (
	color: [number, number, number],
	stage: number,
	blend = 0,
	mul = 1,
): Accent => ({ color, stage, blend, mul });

const hex = (r: number, g: number, b: number): [number, number, number] => [
	r / 255,
	g / 255,
	b / 255,
];

// `u_palette`, by key.
export const INK = [0.114, 0.102, 0.133] as [number, number, number]; // :20201
export const IVORY = [0.984, 0.98, 0.965] as [number, number, number]; // :20207
export const FEET = [0.165, 0.153, 0.188] as [number, number, number]; // :20213
const STEEL = [0.6, 0.63, 0.67] as [number, number, number]; // :20219
const GUNMETAL = [0.24, 0.255, 0.28] as [number, number, number]; // :20225
const LIGHT_WOOD = [0.8, 0.6, 0.34] as [number, number, number]; // :20231
const SOLDIER_HELMET = [0.18, 0.256, 0.331] as [number, number, number]; // :20243
const SNIPER_HAT = [0.354, 0.306, 0.198] as [number, number, number]; // :20249
const FLAMER_TANK = [0.7, 0.15, 0.12] as [number, number, number]; // :20273
const FLAMER_MASK = [0.43, 0.45, 0.48] as [number, number, number]; // :20279
const FLAMER_GOGGLES = [0.96, 0.76, 0.106] as [number, number, number]; // :20285
const GRENADIER_HELMET = [0.184, 0.227, 0.173] as [number, number, number]; // :20291
const BANDOLIER = [0.45, 0.3, 0.16] as [number, number, number]; // :20297
const BOMB = [0.13, 0.13, 0.15] as [number, number, number]; // :20303
const GOLD_PLUME = [0.95, 0.74, 0.22] as [number, number, number]; // :20381
const HORSE_COAT = [0.88, 0.84, 0.78] as [number, number, number]; // :20369 HORSE, the cavalry mount's coat
const MANE = [0.36, 0.26, 0.19] as [number, number, number]; // :20375 MANE, mane/tail/hooves and the rider's boot
const NINJA_GRIP = hex(40, 34, 44); // :20411
const MAGE_ORB = [0.55, 0.95, 1.0] as [number, number, number]; // beanWeapon 21 default orb (spell 0)
const HOOD = [0.36, 0.56, 0.33] as [number, number, number]; // :20309
const QUIVER = [0.43, 0.27, 0.15] as [number, number, number]; // :20315
const ROMAN_CREST = [0.88, 0.16, 0.15] as [number, number, number]; // :20321
const BRONZE = hex(237, 176, 80); // :20327
const ROMAN_BOOTS = [0.42, 0.267, 0.137] as [number, number, number]; // :20339
const MAGE_HAT = [0.17, 0.2, 0.46] as [number, number, number]; // :20387
const NINJA_BAND = hex(214, 48, 49); // :20399
// Beside the SDFs rather than in the palette table.
const NECRO_HOOD = [0.17, 0.11, 0.23] as [number, number, number];
const NECRO_STAFF = [0.24, 0.18, 0.15] as [number, number, number];
const SKULL = [0.9, 0.87, 0.78] as [number, number, number];
const SOCKET = [0.1, 0.06, 0.12] as [number, number, number]; // beside SKULL (`:22213`): the skull's dark sockets
const WHITE = [1, 1, 1] as [number, number, number];
const ZOMBIE_FEET = [0.745, 0.784, 0.588] as [number, number, number];

/** The face's two layers: the eye white, and the pupil drawn inside it (`beanFace`, `:22213`). */
export const EYE_WHITE: Accent = A(IVORY, STAGE.eye);
export const PUPIL: Accent = A(INK, STAGE.pupil);
/** Every bean's boots are `FEET`, not its body colour (`bean()`, `:22213`). */
export const BOOT: Accent = A(FEET, STAGE.feet);

/** Per brush, the tags the shader paints in something other than the body colour. */
export const ACCENTS: Record<string, Record<string, Accent>> = {
	Soldier: {
		foot: BOOT, // beanFeet's own colour
		helmet: A(SOLDIER_HELMET, STAGE.head), // beanHelmet (HAT_0)
		"helmet.brim": A(SOLDIER_HELMET, STAGE.head),
		rifle: A(GUNMETAL, STAGE.weapon), // beanWeapon shape 0
		// Holding forearm: a shade of the body's own tint (mul 0.8), its own layer now that
		// the Roman is the only brush left at the cap. See docs/reports/2026-12-14-arm-layer.md.
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Flamethrower: {
		foot: BOOT,
		tank: A(FLAMER_TANK, STAGE.back), // SHAPE_4's fuel tank
		goggles: A(FLAMER_GOGGLES, STAGE.head),
		mask: A(FLAMER_MASK, STAGE.head), // the gas mask stands in for the face
	},
	Sniper: {
		foot: BOOT,
		"hat.brim": A(SNIPER_HAT, STAGE.head), // HAT_6
		"hat.crown": A(SNIPER_HAT, STAGE.head),
		rifle: A(GUNMETAL, STAGE.weapon),
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Roman: {
		foot: A(ROMAN_BOOTS, STAGE.feet), // `shape == 7 ? ROMAN_BOOTS : FEET`
		crest: A(ROMAN_CREST, STAGE.head), // HAT_7, romanV 0
		helmet: A(BRONZE, STAGE.head),
		shield: A(BRONZE, STAGE.weapon), // romanShield; its face is painted in paint, not a layer
		spear: A(LIGHT_WOOD, STAGE.weapon),
		"spear.head": A(STEEL, STAGE.weapon),
	},
	Grenadier: {
		foot: BOOT,
		helmet: A(GRENADIER_HELMET, STAGE.head), // HAT_8
		"helmet.brim": A(GRENADIER_HELMET, STAGE.head),
		bandolier: A(BANDOLIER, STAGE.overlay), // beanBody shape 8
		bomb: A(BOMB, STAGE.weapon), // beanWeapon shape 8
		"bomb.fuse": A(INK, STAGE.weapon),
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Archer: {
		foot: BOOT,
		hood: A(HOOD, STAGE.head), // HAT_11
		quiver: A(QUIVER, STAGE.back),
		"quiver.arrow": A(IVORY, STAGE.back),
		bow: A(LIGHT_WOOD, STAGE.weapon),
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Cavalry: {
		// The mount's coat is HORSE (`cavalryBean`'s `coat`, :22213), not the unit tint the rider
		// wears: the horse's parts share one `coat` tag in `shapes.ts` (the shader inks them as a
		// single union), so the torso reads against the barrel and the head against the background.
		coat: A(HORSE_COAT, STAGE.body),
		"leg.0": A(HORSE_COAT, STAGE.feet), // horseLeg's leg fill is the coat; MANE is only its hoof paint
		"leg.1": A(HORSE_COAT, STAGE.feet),
		// The boot down the flank: `inked(..., MANE * 0.6, 0.05)` after the saddle cloth, before the
		// rider's bean. Stage 3 sorts it after the body layer (its tag sorts after `body`), so it
		// paints over the cloth; the op carries ink 0, as one more rim layer busts MAX_OPS.
		"rider.boot": A(MANE, STAGE.overlay, 0, 0.6),
		"rider.eye": A(IVORY, STAGE.eye), // beanFace shape 19, scaled 0.46
		"rider.pupil": A(INK, STAGE.pupil),
		"rider.helmet": A(STEEL, STAGE.head), // HAT_19
		"rider.plume": A(GOLD_PLUME, STAGE.head),
		lance: A(LIGHT_WOOD, STAGE.weapon),
		"lance.tip": A(STEEL, STAGE.weapon),
		"lance.flag": A(GOLD_PLUME, STAGE.weapon),
	},
	Ninja: {
		foot: BOOT,
		sash: A(WHITE, STAGE.overlay, 1, 0.62), // beanBody shape 46: fill * 0.62
		"headband.knot": A(NINJA_BAND, STAGE.head), // HAT_46
		"headband.tails": A(NINJA_BAND, STAGE.head),
		"katana.grip": A(NINJA_GRIP, STAGE.weapon, 0, 0.6), // beanWeapon shape 46 outer grip: `NINJA_GRIP * 0.6`
		"katana.guard": A(GUNMETAL, STAGE.weapon),
		"katana.blade": A(STEEL, STAGE.weapon),
	},
	Boar: {
		tusk: A(IVORY, STAGE.overlay),
		// `inked(acc, ear, base * 0.85, 0.07, aa)`: the ear is the body's own tone, darkened.
		"ear.flop": A(WHITE, STAGE.overlay, 1, 0.85),
		// `legC = far ? dark * 0.8 : dark`: the far leg pair is a shade darker than the near.
		// Same paint stage as a leg's default (the body's), so only the tone differs.
		"leg.0": A(WHITE, STAGE.overlay, 1, 0.8),
		"leg.1": A(WHITE, STAGE.overlay, 1, 0.8),
	},
	// `inked(acc, sdCircle(h - earAt, 0.3), base, OL_BASE, aa)`: the round ear is the body colour.
	Rat: { "ear.flop": A(WHITE, STAGE.overlay, 1, 1) },
	// `smin(bean, gut)`: the gut is painted as the body's own fill (`giantBean`, `:22213`), after it.
	Giant: { gut: A(WHITE, STAGE.overlay, 1, 1) },
	Mage: {
		foot: BOOT,
		hat: A(MAGE_HAT, STAGE.head),
		beard: A(IVORY, STAGE.head),
		staff: A(LIGHT_WOOD, STAGE.weapon), // beanWeapon shape 21
		"staff.orb": A(MAGE_ORB, STAGE.weapon),
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Necromancer: {
		foot: BOOT,
		hood: A(NECRO_HOOD, STAGE.head), // HAT_45
		"robe.hem": A(WHITE, STAGE.overlay, 1, 0.72), // beanBody shape 45: fill * 0.72
		staff: A(NECRO_STAFF, STAGE.weapon),
		"staff.skull": A(SKULL, STAGE.weapon),
		// A `paint()` over the skull, never `inked()`: the sockets (`eyes` at raise 0 is SOCKET,
		// `beanWeapon` shape 45, `:22213`).
		"staff.socket": A(SOCKET, STAGE.weapon),
		arm: A(WHITE, STAGE.overlay, 1, 0.8),
	},
	Zombie: {
		// `mix(base, (0.745,0.784,0.588), 0.3)`: a third of the way from the body to pale cloth.
		foot: A(ZOMBIE_FEET, STAGE.feet, 0.7),
		"arm.far": A(WHITE, STAGE.back, 1, 0.78), // zombieArm far: base * 0.78, behind the body
		"arm.near": A(WHITE, STAGE.weapon, 1, 1), // zombieArm near, in beanWeapon
	},
	Slime: { bubble: A(WHITE, STAGE.overlay, 0.55) }, // mix(base, white, 0.45)
};
