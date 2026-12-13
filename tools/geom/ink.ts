// The outline weight each part is inked at, from the shader's own `inked()` calls.
//
// `inked(acc, d, c, w, aa)` (`c3e6031.pretty.js:22213`) paints `rim(c)` in the band between the
// part's edge and the part edged in by `w * INKW`, then the fill inside that. So every part carries
// a rim `w * INKW` wide, where `w` is what the call site passes and `INKW` is the unit's own
// radius scaling (see `INK_RADIUS` below).
//
// Most parts pass `OL_BASE` (44 of the 76 calls). A handful pass a smaller literal — a rifle's
// barrel, a spear's shank, a skull — and those are the widths recorded here. A part painted with
// `paint()` and never `inked()` has no rim at all; `PAINT_ONLY` is that list, so a part the
// reference fills flat is not given an invented outline.

/** `const float OL_BASE = 0.0873;` (`:22213`): an outline's width in body radii, before `INKW`. */
export const OL_BASE = 0.0873;

/**
 * `INKW`'s clamp's top (`:22213`, `clamp(u_inkRadius / v_radius, 0.2, 2.0)`): a unit drawn tiny
 * gets at most twice the base outline.
 */
export const INKW_MAX = 2.0;

/**
 * The widest outline a unit can carry in body radii, `OL_BASE * INKW_MAX`. Anything the shader
 * clips to `body + OL` (a risen body's rot) is baked inside this, so it stays inside the inked
 * body at every radius: a narrower ink only ever adds room.
 */
export const OL_MAX = OL_BASE * INKW_MAX;

/**
 * `u_inkRadius` (`:25649`): `Soldier.radius * outlineScale(1) * 0.8`. The web build's Soldier is
 * radius 8.63, so the radius at which a rim is `OL_BASE` body radii wide is 6.904. A unit drawn
 * smaller gets a wider rim in body radii (`INKW` rises), which is what keeps its parts' rims
 * visible; the clamp holds `INKW` in [0.2, 2.0].
 */
export const INK_RADIUS = 8.63 * 0.8;

/** The rim width in body radii each tag is inked at, before `INKW`. Unlisted tags take `OL_BASE`. */
export const INK_WIDTH: Record<string, number> = {
	rifle: 0.06, // beanWeapon shape 0: `inked(..., 0.06)`
	spear: 0.06, // romanShield's pilum: `inked(..., 0.06)`
	"spear.head": 0.04, // `inked(..., sdEllipse(...), STEEL, 0.04)`
	lance: 0.06, // cavalry lance, same shape as a spear
	"lance.tip": 0.05, // cavalry lance tip, `inked(..., STEEL, 0.05, aa)`
	"lance.flag": 0.04, // cavalry pennant, `inked(..., GOLD_PLUME, 0.04, aa)`
	"rider.plume": 0.07, // HAT_19 plume, `inked(..., GOLD_PLUME, 0.07, aa)`
	bomb: 0.06, // beanWeapon shape 8, `inked(..., BOMB, 0.06, aa)`
	"katana.guard": 0.04, // beanWeapon shape 46 guard ellipse
	"katana.blade": 0.05, // beanWeapon shape 46 blade
	"arm.far": 0.09, // zombieArm, `inked(acc, arm, ..., 0.09, aa)`
	"arm.near": 0.09,
	staff: 0.06, // necromancer's staff shank and the mage's (both inked 0.06)
	"staff.skull": 0.07, // `inked(acc, skull, SKULL, 0.07, aa)`
	"staff.orb": 0.07, // mage orb, `inked(acc, sdCircle(o, 0.32), orb, 0.07, aa)`
	quiver: 0.1, // `inked(..., QUIVER, 0.1, aa)`
	goggles: 0.1, // flamethrower's goggles
	mask: 0.1, // flamethrower's gas mask
	"hat.brim": 0.09, // `inked(..., hat, 0.09, aa)`
	beard: 0.09, // the mage's beard, `inked(..., IVORY, 0.09, aa)`
	bubble: 0.0, // slime bubbles are `paint()` only
};

/**
 * Parts the shader fills with `paint()` and never inks: the eyes (their ink ring is the inset
 * `0.09 * s * INKW` that `beanFace` takes off the white), the pupils, the body overlays
 * (`beanBody`'s sash, bandolier, robe hem), and the paints ported in `paints.ts`. The shade overlay
 * is `paint()` too, and it must never be inked: its rim would draw a second outline inside the
 * body's own.
 */
export const PAINT_ONLY = new Set([
	"eye",
	"pupil",
	"eye.iris",
	"eye.pupil",
	"eye.glint",
	"eye.brow",
	"eye.lid",
	"sash",
	"bomb.fuse", // beanWeapon shape 8 fuse: a `paint()` segment
	"katana.grip", // beanWeapon shape 46 grip: two `paint()` segments
	"rider.eye", // beanFace shape 19 eyes: `paint()` (the ink ring is the inset white)
	"rider.pupil",
	"bandolier",
	"robe.hem",
	"robe.band",
	"shield.face",
	"body.shade",
	// The risen overlays are `paint()`s over the body (`:22213`): the ribs, the rot, and the gut,
	// which the shader inks only as part of the body's own union.
	"ribs",
	"rot",
	"gut",
]);

/** The rim width (body radii, before `INKW`) a layer is drawn with; 0 means no rim. */
export function inkOf(tag: string): number {
	if (PAINT_ONLY.has(tag)) return 0;
	return INK_WIDTH[tag] ?? OL_BASE;
}
