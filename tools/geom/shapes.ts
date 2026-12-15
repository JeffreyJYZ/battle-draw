// Per-brush shape definitions, transcribed from the reference fragment shader's per-shape SDFs
// (`c3e6031.pretty.js`, the DRAW_UNITS program). Coordinates are body radii from the unit's feet,
// -y up: exactly the shader's `g` frame.
//
// Ops are applied in order. `u` unions a primitive in, `s` subtracts one (a hole: an eye socket, the
// gap between a slime's dome and the ground). Only kit primitives the shader itself writes are
// here; a `note` records anything the shader leaves to state (a pose, a variant) and that this
// geometry therefore fixes at rest.

import type { Prim } from "./prims.ts";

export type Op = { op: "u" | "s"; p: Prim; tag: string; ink?: number };
export type Shape = {
  name: string;
  /** The SDF family the reference draws this brush with. */
  body: string;
  /** Kit parts actually drawn, by tag. */
  kit: string[];
  /** Composition key: brushes sharing one are expected to share one silhouette. */
  comp: string;
  note?: string;
  ops: Op[];
};

const E = (c: [number, number], r: [number, number]): Prim => ({ k: "e", c, r });
const C = (c: [number, number], r: number): Prim => ({ k: "c", c, r });
const B = (c: [number, number], h: [number, number], round = 0, rot = 0): Prim => ({
  k: "b",
  c,
  h,
  round,
  rot,
});
const T = (a: [number, number], b: [number, number], ra: number, rb: number): Prim => ({
  k: "t",
  a,
  b,
  ra,
  rb,
});
const U = (...parts: Prim[]): Prim => ({ k: "min", parts });
const S = (kk: number, a: Prim, b: Prim): Prim => ({ k: "smin", kk, parts: [a, b] });
const Y = (c: [number, number], r: [number, number], v: number): Prim => ({
  k: "e",
  c,
  r,
  cut: { kind: "y", v },
});
const add = (p: Prim, tag: string, ink?: number): Op => ({ op: "u", p, tag, ink });
/** A hole in the fill: the ice sheet's chip. Eyes are `add` now, not holes (see `layers.ts`). */
const sub = (p: Prim, tag: string): Op => ({ op: "s", p, tag });

/** The primitive constructors and constants the pose builders reuse (exported for `poses.ts`). */
export { E, C, B, T, U, S, Y, add, sub };

/** `beanBody`: `BODY_C (0,-1.345)`, `BODY_R (1.02,1.125)`. */
export const BEAN_BODY = E([0, -1.345], [1.02, 1.125]);
/** `beanFeet`: r (0.33,0.2) at (-0.42,-0.18) and (0.42,-0.18). */
const FEET = U(E([-0.42, -0.18], [0.33, 0.2]), E([0.42, -0.18], [0.33, 0.2]));
/** `beanFace` eyes: `ex` 0.28, `c.x` +/-0.38, r 0.3, at `EYE_Y` -1.66. */
const EYE_L = E([-0.1, -1.66], [0.3, 0.3]);
const EYE_R = E([0.66, -1.66], [0.3, 0.3]);

// The shader's kit primitives, one constant each, with its own branch's numbers.
/** `beanHelmet`: (0,-1.92) r (0.98,0.62), cut at g.y + 1.92, plus the brim segment. */
const HELMET = Y([0, -1.92], [0.98, 0.62], -1.92);
const HELMET_BRIM = T([-1.05, -1.92], [1.2, -1.92], 0.065, 0.065);
/** `beanHeadgear` shape 7, `romanV` 0: tall plume over a bronze helmet. */
const ROMAN_CREST = Y([-0.08, -2.5], [0.74, 0.64], -2.5);
const ROMAN_HELM = Y([0, -1.87], [1.02, 0.66], -1.87);
/** `beanHeadgear` shape 6: wide brim, low crown. */
const HAT_BRIM = E([0, -1.97], [1.55, 0.26]);
const HAT_CROWN = Y([0, -2.05], [0.7, 0.55], -2.05);
/** `beanHeadgear` shape 11: a hood peaked at the back, its edge a parabola in x
/// (`edge = -1.52 - 0.5 * (1 - min(1, x^2/1.21))`). */
const HOOD = S(
  0.25,
  { k: "e", c: [-0.05, -1.95], r: [1.15, 1.0], cut: { kind: "par", c: -2.02, b: 0.4132, dx: 0 } },
  E([-0.45, -2.85], [0.35, 0.22]),
);
/** `beanHeadgear` shape 45: the necromancer's deeper hood (`edge = -1.48 - 0.55 * (1 - x^2/1.21)`). */
const NECRO_HOOD = S(
  0.25,
  { k: "e", c: [-0.05, -1.98], r: [1.18, 1.05], cut: { kind: "par", c: -2.03, b: 0.4545, dx: 0 } },
  E([-0.5, -2.95], [0.38, 0.22]),
);
/** `beanHeadgear` shape 21: a tall crooked cone with a wide brim. */
const MAGE_HAT = U(T([0, -1.98], [-0.5, -3.2], 0.82, 0.05), E([0, -1.94], [1.45, 0.27]));
/** A holding forearm: from inside the body to a hand under the weapon's grip, tagged `arm` with no
/// accent, so it folds into the body layer (no new layer or loop against MAX_OPS/MAX_LAYERS) and
/// paints in the body's own tint. The reference rigs no arm for a carried weapon — `beanWeapon`
/// pivots the weapon at HAND (0.55,-0.795), inside the bean — so this is a deliberate divergence:
/// the part of the weapon outside the body silhouette needs something under it. */
const arm = (a: [number, number], b: [number, number]): Op => add(T(a, b, 0.24, 0.17), "arm");
/** `beanBody` shape 8: the bandolier, clear of the mouth. */
const BANDOLIER = T([-1.1, -1.665], [1.1, -0.145], 0.14, 0.14);
/** `beanBody` shape 46: a ninja's sash, wrapped twice. */
const SASH = Y([0, -1.345], [1.02, 1.125], -0.19);
/** The held kit below is each `beanWeapon` branch at rest (pose and sway channels 0), its `w`/`h`
/// segments turned back into the `g` frame from `HAND (0.55,-0.795)` (each branch names its pivot). */
/** `beanHeadgear` shape 46: a red headband `max(sdEllipse(g-BODY_C, BODY_R), abs(g.y+2.02+0.06*g.x)-0.12)`. */
const NINJA_BAND: Prim = {
  k: "min",
  parts: [
    BEAN_BODY,
    { k: "t", a: [-1.4, -1.99], b: [1.4, -1.79], ra: 0.12, rb: 0.12 },
  ],
};

function bean(kit: Op[] = [], comp = "bean"): Shape {
  return {
    name: "",
    body: "bean",
    kit: kit.map((o) => o.tag),
    comp,
    ops: [
      add(FEET, "feet"),
      add(BEAN_BODY, "body"),
      ...kit,
      add(EYE_L, "eye"),
      add(EYE_R, "eye"),
    ],
  };
}

const BEAN = bean();

/** `PEEL_FRONT` (42 points) in quad px, from PEEL_V, shifted so the peel stands on y 0. */
const PEEL_FRONT: [number, number][] = [
  [-4.92, -12.68], [-5.22, -11.19], [-5.442, -9.569], [-5.596, -7.871], [-5.691, -6.15],
  [-5.736, -4.462], [-5.743, -2.86], [-5.72, -1.4], [-6.265, -0.194], [-7.144, 0.774],
  [-8.247, 1.541], [-9.469, 2.142], [-10.7, 2.615], [-11.833, 2.996], [-12.76, 3.32],
  [-12.728, 3.679], [-12.454, 3.939], [-11.979, 4.107], [-11.347, 4.193], [-10.598, 4.205],
  [-9.775, 4.151], [-8.92, 4.04], [-7.056, 3.671], [-5.495, 3.08], [-4.218, 2.319],
  [-3.206, 1.438], [-2.438, 0.49], [-1.896, -0.473], [-1.56, -1.4], [-1.423, -2.858],
  [-1.358, -4.467], [-1.367, -6.188], [-1.453, -7.987], [-1.618, -9.826], [-1.866, -11.669],
  [-2.2, -13.48], [-2.565, -13.616], [-2.963, -13.678], [-3.38, -13.661], [-3.799, -13.557],
  [-4.206, -13.363], [-4.585, -13.073],
].map(([x, y]) => [x * 0.055, (y + 4.2) * 0.055] as [number, number]);

/** `PEEL_RIGHT` (29 points), same transform. */
const PEEL_RIGHT: [number, number][] = [
  [-2.8, -13.72], [-1.816, -13.256], [-1.005, -12.224], [-0.341, -10.752], [0.205, -8.966],
  [0.658, -6.993], [1.048, -4.962], [1.4, -3.0], [2.103, -2.152], [3.158, -1.607],
  [4.523, -1.275], [6.159, -1.065], [8.024, -0.889], [10.078, -0.657], [12.28, -0.28],
  [12.326, 0.102], [12.127, 0.422], [11.692, 0.677], [11.033, 0.866], [10.158, 0.984],
  [9.077, 1.03], [7.8, 1.0], [6.093, 0.962], [4.429, 0.839], [2.852, 0.622], [1.406, 0.3],
  [0.132, -0.137], [-0.924, -0.7], [-1.72, -1.4],
].map(([x, y]) => [x * 0.055, (y + 4.2) * 0.055] as [number, number]);

/** `boarBean`'s torso: shoulders and rump smin'd, the clip the undead ribs paint inside. */
export const BOAR_TORSO = S(0.3, E([0.12, -1.12], [0.74, 0.76]), E([-0.55, -0.98], [0.82, 0.58]));
/** `ratBean`'s torso, shared by its body and its undead ribs. */
export const RAT_TORSO = E([-0.15, -0.78], [1.0, 0.62]);
/** `alligatorBean`'s torso. */
export const GATOR_TORSO = S(
  0.2,
  S(0.25, E([-0.1, -0.68], [1.15, 0.5]), T([-1.1, -0.6], [-2.4, -0.3], 0.48, 0.06)),
  T([-0.1, -0.16], [1.28, -0.05], 0.4, 0.17),
);
/** `cheetahBean`'s torso: chest, waist and rump smin'd, the clip its undead ribs paint inside. */
export const CHEETAH_TORSO = S(
  0.25,
  S(0.25, E([0.45, -1.32], [0.6, 0.48]), E([-0.25, -1.4], [0.8, 0.3])),
  E([-0.8, -1.4], [0.45, 0.4]),
);
/** `giantBean`'s bulk: its bean smin'd with its gut, the clip its undead rot paints inside. */
export const GIANT_BULK = S(0.3, E([0.02, -1.62], [1.12, 1.16]), E([0.18, -1.0], [0.92, 0.56]));

export const SHAPES: Shape[] = [
  {
    ...bean(
      [
        add(HELMET, "helmet"),
        add(HELMET_BRIM, "helmet.brim"),
        arm([0.12, -0.95], [1.24, -0.56]), // hand under the rifle's fore-end
        add(T([0.3, -0.62], [1.55, -0.78], 0.075, 0.06), "rifle"),
      ],
      "bean+soldierHelmet",
    ),
    name: "Soldier",
    note: "HAT_0. The rifle is beanWeapon shape 0 (a box along the aim, GUNMETAL); its angle is pose.x.",
  },
  {
    ...bean(
      [
        add(B([-0.9, -1.27], [0.2, 0.47], 0.15), "tank"),
        add(C([0.28, -1.66], 0.3), "goggles"),
        add(C([1.04, -1.66], 0.3), "goggles"),
        add(E([0.38, -1.11], [0.32, 0.26]), "mask"),
      ],
      "bean+flamerRig",
    ),
    name: "Flamethrower",
    note: "The verdict calls this body-only, but SHAPE_4 draws a tank (sdBox at (-0.9,-1.27)), a gas mask and two goggles, and paints the lower half FLAMER_LOWER.",
  },
  {
    ...bean(
      [
        add(HAT_BRIM, "hat.brim"),
        add(HAT_CROWN, "hat.crown"),
        arm([0.12, -0.95], [1.38, -0.56]), // hand under the rifle's fore-end
        add(T([-0.6, -0.66], [1.85, -0.74], 0.06, 0.045), "rifle"),
      ],
      "bean+wideHat",
    ),
    name: "Sniper",
    note: "HAT_6 is the wide-brimmed hat; beanWeapon shape 6 adds a scope (sdBox at (0.7,-0.28) r (0.36,0.08)).",
  },
  {
    ...bean(
      [
        add(ROMAN_CREST, "crest"),
        add(ROMAN_HELM, "helmet"),
        arm([0.2, -0.9], [0.62, -0.28]), // hand up to the spear, behind the shield
        add(B([0.75, -0.795], [0.17, 0.7], 0.14), "shield"),
        add(T([0.2, -0.35], [1.62, -0.5], 0.06, 0.05), "spear"),
        add(E([1.85, -0.52], [0.34, 0.16]), "spear.head"),
      ],
      "bean+roman",
    ),
    name: "Roman",
    note: "HAT_7. romanV picks the crest (brush, plume, gold) and the shield (sdBox r (0.22,0.8) round 0.12); the spear is a leaf head at HAND+(1.83,-0.45). Variant 2 swaps the body for plate bands.",
  },
  {
    ...bean(
      [
        add(HELMET, "helmet"),
        add(HELMET_BRIM, "helmet.brim"),
        add(BANDOLIER, "bandolier"),
        arm([0.25, -1.0], [0.95, -0.3]), // hand under the bomb, now at hand height
        // `beanWeapon` shape 8, moved to hand height: a circle at HAND+(0.45,0.5) r 0.5 with a lit
        // fuse; the animated spark star moves with time and is not geometry. Size is not the lever
        // (see docs/reports/2026-12-14-scale-at-1x.md); placement is.
        add(C([1.0, -0.3], 0.5), "bomb"),
        add(T([0.87, -0.6], [1.02, -0.85], 0.06, 0.06), "bomb.fuse"),
      ],
      "bean+grenadier",
    ),
    name: "Grenadier",
    note: "HAT_8 plus the shape-8 bandolier. The bomb is beanWeapon shape 8, held at rest (`pose.y<=0.5`): a circle at HAND+(0.25,0) r 0.38 with a lit fuse; the animated spark star moves with time and is not geometry.",
  },
  {
    ...bean(
      [
        add(HOOD, "hood"),
        add(B([-0.75, -1.75], [0.12, 0.55], 0.1, -0.35), "quiver"),
        add(C([-0.81, -2.5], 0.12), "quiver.arrow"),
        add(C([-0.63, -2.48], 0.1), "quiver.arrow"),
        arm([0.35, -1.25], [1.8, -0.98]), // forearm out to the bow grip
        add(U(T([1.32, -2.35], [1.9, -1.05], 0.055, 0.055), T([1.9, -1.05], [1.32, 0.25], 0.055, 0.055)), "bow"),
      ],
      "bean+archer",
    ),
    name: "Archer",
    note: "SHAPE_11 is the archer: a hood (HAT_11, `smin(max(sdEllipse(g-(-0.05,-1.95),(1.15,1.0)), g.y - edge), ear)`, its edge -1.52 - 0.5*(1 - x^2/1.21)), a quiver (sdBox at (-0.75,-1.7) r (0.12,0.55) round 0.1, rot -0.35) and the bow. The verdict's 'body only, HAT_11 hood' row is right about the hood and wrong to call it body-only.",
  },
  {
    name: "Cavalry",
    body: "horse",
    kit: ["saddle", "rider.boot", "rider", "rider.eye", "rider.pupil", "rider.helmet", "rider.plume", "lance", "lance.tip", "lance.flag"],
    comp: "horse",
    note: "SHAPE_18 is cavalryBean(rider=true): a saddle cloth in the unit tint under a boot down the flank, then the rider as a bean at scale 0.46 about (-0.18,-2.2) (beanBody/beanFace shape 19, HAT_19 steel helm with gold plume), not the full-size wide hat. The lance is raised from (0.3,-1.78) at rot -0.62 at rest, with steel tip and gold pennant.",
    ops: [
      // One `coat` tag for the whole horse: `cavalryBean` inks barrel/chest/neck/head as a single
      // coat union (then the rider over it), so the parts march as one layer in the coat colour.
      add(E([0.45, -1.32], [0.6, 0.48]), "coat"),
      add(S(0.25, E([-0.25, -1.4], [0.9, 0.4]), E([-0.8, -1.4], [0.45, 0.4])), "coat"),
      add(T([0.75, -1.45], [1.05, -1.85], 0.32, 0.24), "coat"),
      add(E([1.15, -1.95], [0.36, 0.31]), "coat"),
      add(T([1.15, -1.95], [1.5, -1.85], 0.2, 0.15), "coat"),
      add(U(T([0.4, -1.1], [0.35, -0.1], 0.22, 0.12), T([-0.7, -1.2], [-0.75, -0.1], 0.24, 0.12)), "legs"),
      add(T([-1.15, -1.35], [-1.75, -1.05], 0.16, 0.06), "coat"),
      // The saddle cloth in the unit tint (`sdBox(g-(-0.18,-1.76),(0.42,0.24))-0.08`, inked before the
      // rider): no accent of its own, so it rides in the body layer with the rider's bean under it and
      // its lower edge and corners show on the flank and either side of the seat. The cloth's own rim
      // and darker inner band are dropped: a layer of their own busts MAX_OPS (see accents.ts).
      add(B([-0.18, -1.76], [0.42, 0.24], 0.08), "saddle"),
      // The boot down the flank (`sdEllipse(g-(0.02,-1.5),(0.15,0.11))` in MANE*0.6): the rider's leg
      // on the horse's side. Paint only (ink 0): its 0.05 rim would bust MAX_OPS, so the fill alone
      // carries it (accents.ts).
      add(E([0.02, -1.5], [0.15, 0.11]), "rider.boot", 0),
      // The rider: `rg = (g-rc)/0.46 + BODY_C`, rc (-0.18,-2.2); its body ellipse is BODY_R scaled,
      // carried in the body layer (the shader paints it in the unit's own `base`, as the horse is here).
      add(E([-0.18, -2.2], [0.4692, 0.5175]), "rider"),
      add(E([-0.226, -2.3449], [0.138, 0.138]), "rider.eye"),
      add(E([0.1236, -2.3449], [0.138, 0.138]), "rider.eye"),
      add(E([-0.1777, -2.3449], [0.069, 0.069]), "rider.pupil"),
      add(E([0.1719, -2.3449], [0.069, 0.069]), "rider.pupil"),
      // HAT_19: the dome cut at rg.y+1.82, and the plume ellipse turned 0.5 about its centre.
      add(Y([-0.18, -2.4553], [0.4692, 0.3128], -2.4185), "rider.helmet"),
      add(
        { k: "rot", ang: 0.5, c: [-0.295, -2.7543], p: E([-0.295, -2.7543], [0.0828, 0.1564]) },
        "rider.plume",
      ),
      // The lance at rest: `w = rot(g-(0.3,-1.78), -0.62)`, shaft -0.2..1.95 r 0.085, tip to 2.18, flag 1.5..1.92.
      add(T([0.1372, -1.6638], [1.8871, -2.913], 0.085, 0.085), "lance"),
      add(T([1.8871, -2.913], [2.0743, -3.0467], 0.1, 0.012), "lance.tip"),
      add(T([1.5905, -2.5539], [1.9324, -2.7979], 0.11, 0.02), "lance.flag"),
    ],
  },
  {
    ...bean(
      [
        add(SASH, "sash"),
        add(C([-0.86, -2.0], 0.14), "headband.knot"),
        add(U(T([-0.85, -2.02], [-1.75, -1.86], 0.12, 0.05), T([-0.85, -1.98], [-1.55, -1.62], 0.11, 0.05)), "headband.tails"),
        // `beanWeapon` shape 46 at rest: pivot HAND-(0.05,0.05), angle -0.75, `w = rot(g-pivot, -0.75)`.
        // Grip -0.5..0.04 (r 0.095, `NINJA_GRIP * 0.6` in accents.ts); the inner grip paint
        // -0.47..0.02 (r 0.05) rides the guard layer, lighter gunmetal over the darkened grip,
        // because the Ninja sits at MAX_LAYERS 15 and the stripe gets no layer of its own.
        // Guard ellipse at w (0.1,0): the reference (0.06,0.2) is 0.4 radii across, in gunmetal.
        // At 1x chip and kit-field its dark notch across the blade root still reads at the
        // reference's exact 0.06 along radius, so this ellipse lands over the 0.08 trial and the
        // old (0.08,0.30) enlargement; see docs/reports/2026-12-15-katana-guard06.md.
        // Blade: constant half-width 0.075 from w 0.14 to the tip wedge at 1.85, the reference SDF's
        // own half-width, curved by `0.07*x^2/3` in w.y and carried as two segments; the wedge base
        // follows the blade to 0.075 so no shoulder appears at the joint, tip stays 0.012. The old
        // taper to 0.055 washed out past the body edge; 0.12/0.10/0.09 were wider than the
        // reference, and 0.08 and 0.075 were re-tested at chip and field 1x where 0.075 still reads
        // (`docs/reports/2026-12-15-katana-blade075.md`).
        add(T([0.1342, -0.5042], [0.5293, -0.8723], 0.095, 0.095), "katana.grip"),
        add(T([0.1561, -0.5247], [0.5147, -0.8586], 0.05, 0.05), "katana.guard"),
        add(
          { k: "rot", ang: -0.75, c: [0.5732, -0.9132], p: E([0.5732, -0.9132], [0.06, 0.20]) },
          "katana.guard",
        ),
        add(T([0.6027, -0.9401], [1.7515, -1.9199], 0.075, 0.075), "katana.blade"),
        add(T([1.7515, -1.9199], [1.9081, -2.0476], 0.075, 0.012), "katana.blade"),
      ],
      "bean+ninja",
    ),
    name: "Ninja",
    note: "The verdict says no hat branch for shape 7; that is wrong. SHAPE_46 (ninja) has HAT_46: a headband `max(sdEllipse(g-BODY_C, BODY_R), abs(g.y+2.02+0.06*g.x)-0.12)` plus two tapered tails and a knot at (-0.86,-2.0) r 0.14. The mask is SHAPE_46's own `sdBox(face-(0.3,EYE_Y), (0.62,0.17))`, and the sash is beanBody shape 46 (`max(inner, abs(q.y-0.3)-0.11)`). The katana is beanWeapon shape 46 held low and forward at rest (-0.75 about the hand), its blade at the reference's own 0.075 half-width with the tip wedge base at 0.075; the guard is the bundle's exact `sdEllipse(w - vec2(0.1,0.0), vec2(0.06,0.2))` (0.4 across radii, 0.06 along) with its dark notch across the blade root still reading at 1x chip and kit-field, and the grip darkened to the reference's *0.6 outer paint with its inner stripe riding the guard layer, all at MAX_LAYERS 15 (see docs/reports/2026-12-15-katana-guard.md and 2026-12-15-katana-guard06.md).",
  },
  {
    name: "Boar",
    body: "boar",
    kit: ["mane", "legs", "tusk", "ear"],
    comp: "boar",
    note: "SHAPE_1 is boarBean: its own rump/shoulder/head SDF and a 12-tuft mane, NOT a bean with a grenadier helmet. That verdict row merged shape 8 (grenadier) with shape 1 (boar).",
    ops: [
      add(BOAR_TORSO, "torso"),
      add(T([0.7, -1.08], [1.48, -0.92], 0.5, 0.28), "head"),
      add(
        U(
          // Four legs, far pair first: the shader loops k 0..3, far = k < 2, fore = k 1 or 3,
          // x = (k 0 or 2 ? -0.78 : 0.55) + (far ? 0.2 : 0), the fore legs thicker at the hip.
          T([-0.58, -0.8], [-0.58, -0.12], 0.17, 0.11),
          T([0.75, -0.8], [0.75, -0.12], 0.19, 0.11),
          T([-0.78, -0.8], [-0.78, -0.12], 0.17, 0.11),
          T([0.55, -0.8], [0.55, -0.12], 0.19, 0.11),
        ),
        "legs",
      ),
      add(T([-1.02, -1.05], [-1.16, -1.34], 0.14, 0.035), "mane"),
      add(T([0.6, -0.8], [0.82, -1.16], 0.085, 0.025), "tusk"),
      add(T([-0.16, -1.9], [-0.3, -2.32], 0.15, 0.03), "ear.flop"),
      add(T([-1.3, -1.2], [-1.48, -0.78], 0.04, 0.04), "tail"),
    ],
  },
  {
    name: "Rat",
    body: "rat",
    kit: ["tail", "ear"],
    comp: "rat",
    note: "SHAPE_26 is ratBean, drawn at RAT_SCALE 1.35. Body-only in the verdict; wrong, it has its own torso/head taper and a six-segment tail.",
    ops: [
      add(S(0.3, RAT_TORSO, T([0.55, -0.92], [1.45, -0.66], 0.5, 0.11)), "torso"),
      add(C([0.42, -1.72], 0.3), "ear.flop"),
      add(
        U(
          T([-0.55, -0.5], [-0.55, -0.1], 0.13, 0.1),
          T([0.55, -0.5], [0.55, -0.1], 0.13, 0.1),
        ),
        "feet",
      ),
      add(T([-0.9, -0.62], [-2.15, -0.15], 0.11, 0.02), "tail"),
    ],
  },
  {
    name: "Ant",
    body: "ant",
    kit: ["antennae", "legs"],
    comp: "ant",
    note: "SHAPE_29 is antBean at ANT_SCALE 1.45: gaster + waist + thorax + head, six legs, two antennae.",
    ops: [
      add(S(0.06, E([-0.82, -0.78], [0.62, 0.48]), T([-0.3, -0.76], [-0.02, -0.78], 0.12, 0.1)), "gaster"),
      add(E([0.18, -0.82], [0.34, 0.22]), "thorax"),
      add(E([0.55, -0.9], [0.3, 0.24]), "head"),
      add(
        U(
          T([-0.6, -0.55], [-0.62, -0.05], 0.05, 0.03),
          T([0.1, -0.6], [0.12, -0.05], 0.06, 0.03),
          T([0.45, -0.62], [0.5, -0.05], 0.06, 0.03),
        ),
        "legs",
      ),
      add(
        U(T([0.6, -1.1], [0.78, -1.5], 0.04, 0.02), T([0.48, -1.1], [0.4, -1.5], 0.04, 0.02)),
        "antennae",
      ),
    ],
  },
  {
    name: "Ape",
    body: "ape",
    kit: ["arms", "head", "legs"],
    comp: "ape",
    note: "SHAPE_32 is apeBean: huge shoulders, low rump, long knuckle-walking arms, a head sunk between the shoulders. Not a bean with a hood.",
    ops: [
      add(S(0.32, E([-0.02, -1.5], [0.92, 0.7]), C([0.42, -1.9], 0.64)), "shoulders"),
      add(C([-0.62, -1.26], 0.48), "rump"),
      add(E([0.85, -1.9], [0.34, 0.32]), "head"),
      add(T([-0.5, -1.55], [-0.55, -0.2], 0.3, 0.24), "arm.far"),
      add(T([0.55, -1.5], [0.62, -0.2], 0.28, 0.22), "arm.near"),
      add(
        U(T([-0.45, -0.9], [-0.5, -0.1], 0.24, 0.18), T([0.5, -0.9], [0.55, -0.1], 0.24, 0.18)),
        "legs",
      ),
      add(E([0.95, -1.75], [0.3, 0.14]), "brow"),
    ],
  },
  {
    name: "Alligator",
    body: "gator",
    kit: ["tail", "scutes", "legs"],
    comp: "gator",
    note: "SHAPE_33 is alligatorBean: a low torso, a long banded tail, a skull taper and a lower jaw, a brow bump with the eye on it. Not a bean.",
    ops: [
      add(GATOR_TORSO, "torso"),
      add(T([-0.1, 0.0], [1.2, 0.03], 0.26, 0.11), "jaw"),
      add(C([0.55, -1.05], 0.25), "brow"),
      add(
        U(T([-0.7, -0.6], [-0.75, -0.08], 0.22, 0.13), T([0.5, -0.6], [0.55, -0.08], 0.22, 0.13)),
        "legs",
      ),
    ],
  },
  {
    name: "Piranha",
    body: "fish",
    kit: ["tail", "fins", "jaw"],
    comp: "fish",
    note: "SHAPE_34 is piranhaBean at PIRANHA_SCALE 1.45: a deep oval body, a forked tail, a jaw taper, dorsal and pectoral fins.",
    ops: [
      add(S(0.2, E([0.02, 0.02], [0.92, 0.66]), E([-0.25, 0.22], [0.6, 0.5])), "body"),
      add(S(0.12, T([0.05, 0.0], [-0.62, 0.5], 0.17, 0.07), T([0.05, 0.0], [-0.62, -0.5], 0.17, 0.07)), "tail"),
      add(T([-0.05, 0.0], [0.5, -0.06], 0.22, 0.13), "jaw"),
      add(T([-0.15, 0.55], [-0.48, 0.98], 0.2, 0.05), "fin.dorsal"),
      add(T([-0.3, -0.5], [-0.58, -0.85], 0.17, 0.05), "fin.pectoral"),
    ],
  },
  {
    name: "Snake",
    body: "snake",
    kit: ["head", "body"],
    comp: "snake",
    note: "SHAPE_41/42: a three-stretch tapering body (sdTaper per stretch, SNAKE_SLIM 0.551 of the body radius) plus a head drawn at SNAKE_HEAD_SCALE 2.3 about SNAKE_HEAD_AT (-1.5,0): two smin'd ellipses, broad at the back, narrowing to the snout.",
    ops: [
      add(T([-2.0, 0.3], [-1.1, 0.0], 0.2, 0.24), "tail"),
      add(T([-1.1, 0.0], [-0.2, -0.25], 0.24, 0.26), "body.mid"),
      add(T([-0.2, -0.25], [0.6, 0.1], 0.26, 0.24), "body.front"),
      add(S(0.22, E([-1.58, 0.0], [0.8, 0.56]), E([-0.98, 0.07], [0.6, 0.4])), "skull"),
    ],
  },
  {
    name: "Cheetah",
    body: "cat",
    kit: ["tail", "legs", "head"],
    comp: "cat",
    note: "SHAPE_48 is cheetahBean: chest/waist/rump torso, a neck taper, a skull and muzzle, four legs and a two-stretch tail.",
    ops: [
      add(CHEETAH_TORSO, "torso"),
      add(S(0.15, T([0.75, -1.45], [1.0, -1.95], 0.32, 0.24), E([1.1, -2.05], [0.36, 0.31])), "head"),
      add(E([1.4, -1.95], [0.2, 0.15]), "muzzle"),
      add(
        U(T([0.4, -1.15], [0.42, -0.1], 0.17, 0.09), T([-0.75, -1.2], [-0.78, -0.1], 0.2, 0.09)),
        "legs",
      ),
      add(U(T([-0.9, -1.5], [-1.5, -1.05], 0.12, 0.085), T([-1.5, -1.05], [-1.95, -1.3], 0.085, 0.07)), "tail"),
      add(E([1.02, -2.4], [0.12, 0.1]), "ear"),
    ],
  },
  {
    ...bean(
      [
        add(E([0.3, -1.45], [0.26, 0.2]), "jaw"),
        // `zombieArm` at rest: `sdBox(w-(0.475, far?-0.3:0.2), (0.575,0.05))-0.1` in `w = g-HAND`;
        // the far arm (higher, darker) is drawn behind the body, the near in beanWeapon.
        add(B([1.025, -1.095], [0.575, 0.05], 0.1), "arm.far"),
        add(B([1.025, -0.595], [0.575, 0.05], 0.1), "arm.near"),
      ],
      "bean+zombieJaw",
    ),
    name: "Zombie",
    note: "SHAPE_3: beanBody's shape-3 branch paints a torn shirt, and beanFace kind 1 draws the mismatched eyes and the hanging jaw (rad (0.26,0.16) at (ex+0.05, EYE_Y+0.55)). The shirt is paint only, so it adds no silhouette. Both forward arms are `zombieArm` in every living state; only a dead zombie's hang limp (ZOMBIE_LIMP), which the rest shape does not model.",
  },
  {
    name: "Slime",
    body: "blob",
    kit: ["dome.bubbles"],
    comp: "blob",
    note: "SHAPE_13 is slimeBean: `max(sdEllipse(g-(0,-0.75), (1.15,1.0)), g.y)` - a dome cut flat at the feet, no feet, no bean body.",
    ops: [
      add(Y([0, -0.75], [1.15, 1.0], 0), "dome"),
      add(C([-0.55, -0.5], 0.1), "bubble"),
      add(C([0.6, -0.38], 0.07), "bubble"),
      add(EYE_L, "eye"),
      add(EYE_R, "eye"),
    ],
  },
  {
    ...bean(
      [
        add(MAGE_HAT, "hat"),
        add(T([0.3, -1.0], [0.42, -0.2], 0.44, 0.06), "beard"),
        arm([0.25, -0.95], [0.77, -0.55]), // hand to the staff
        // `beanWeapon` shape 21 at rest: pivot HAND+(0.25,0), `w = rot(g-pivot, -1.45)`, staff
        // segment -0.8..1.6 r 0.12, orb circle at w (1.9,0) r 0.32 (its pulsing glow and flare star are paint/time, not geometry).
        add(T([0.7036, -0.0008], [0.9928, -2.3833], 0.12, 0.12), "staff"),
        add(C([1.029, -2.6812], 0.32), "staff.orb"),
      ],
      "bean+mageHat",
    ),
    name: "Mage",
    note: "HAT_21: a wide brim, a tall cone tapering to a floppy tip, a gold band and a star. The beard is `sdTaper(gHead,(0.3,-1.0),(0.42,-0.2),0.44,0.06)`. The staff and orb are beanWeapon shape 21 raised at rest (rot -1.45 about HAND+(0.25,0)).",
  },
  {
    name: "Giant",
    body: "giant",
    kit: ["gut", "arms", "legs"],
    comp: "giant",
    note: "SHAPE_25 is giantBean: a bean (1.12,1.16) at (0.02,-1.62) smin'd with a gut ellipse, so it is NOT the shared bean. Its arms are sdTaper'd clubs and its legs two tapers.",
    ops: [
      add(GIANT_BULK, "body"),
      add(E([0.18, -1.0], [0.92, 0.56]), "gut"),
      add(T([-0.5, -1.55], [-0.55, -0.3], 0.3, 0.24), "arm.far"),
      add(T([0.55, -1.5], [0.62, -0.3], 0.28, 0.22), "arm.near"),
      add(
        U(T([-0.45, -0.9], [-0.5, -0.1], 0.24, 0.18), T([0.5, -0.9], [0.55, -0.1], 0.24, 0.18)),
        "legs",
      ),
      add(S(0.06, T([-0.38, -2.16], [-0.66, -2.58], 0.16, 0.03), C([-0.38, -2.16], 0.15)), "ear"),
    ],
  },
  {
    name: "Dragon",
    body: "dragon",
    kit: ["neck", "tail", "spines", "legs"],
    comp: "dragon",
    note: "SHAPE_35 is dragonBean: a two-ellipse torso, a two-taper neck, a skull smin'd with a snout taper, a long tapered tail with a spade, and back spines.",
    ops: [
      add(S(0.3, E([-0.2, -1.2], [1.0, 0.6]), E([0.45, -1.3], [0.55, 0.6])), "torso"),
      add(U(T([0.65, -1.45], [1.05, -2.05], 0.42, 0.3), T([1.05, -2.05], [1.45, -2.35], 0.3, 0.24)), "neck"),
      add(S(0.1, E([1.6, -2.4], [0.32, 0.24]), T([1.6, -2.4], [2.1, -2.35], 0.2, 0.11)), "skull"),
      add(T([-0.95, -1.2], [-2.85, -0.4], 0.42, 0.06), "tail"),
      add(
        U(T([-0.1, -0.85], [-0.15, -0.1], 0.26, 0.18), T([0.5, -0.85], [0.55, -0.1], 0.26, 0.18)),
        "legs",
      ),
      add(T([0.3, -1.75], [0.55, -2.05], 0.1, 0.02), "spine"),
    ],
  },
  {
    ...bean(
      [
        add(NECRO_HOOD, "hood"),
        add(Y([0, -1.345], [1.02, 1.125], -0.06), "robe.hem"),
        arm([0.25, -0.95], [0.73, -0.55]), // hand to the staff
        // `beanWeapon` shape 45 at rest: pivot HAND+(0.2,0), `w = rot(g-pivot, -1.5)`, staff segment
        // -0.85..1.55 r 0.11 (its `0.04*sin(w.x*6)` gnarl is under half its radius and dropped);
        // the skull counter-rotates upright, so its dome circle and jaw box are axis-aligned here.
        add(T([0.6899, 0.0529], [0.8596, -2.3411], 0.11, 0.11), "staff"),
        add(S(0.1, C([0.8879, -2.7901], 0.38), B([0.9079, -2.4701], [0.2, 0.12], 0.04)), "staff.skull"),
        // The skull's socket `paint()` at rest (`raise` 0, so `eyes` is SOCKET, not the NECRO_EYE
        // glow): r 0.1 at `o + (0.15k + 0.04, -0.04)` for k -1, 1. `o` here is [0.8879, -2.7401]:
        // the dome at `o + (0, -0.05)` and the jaw at `o + (0.02, 0.27)` above give it exactly.
        // Interior fill, ink 0 (paint, never inked). The shader's teeth bars (0.03 wide on the jaw)
        // are omitted: sub-pixel at unit scale, and the generator's bounds sampling drops one.
        add(C([0.7779, -2.7801], 0.14), "staff.socket", 0),
        add(C([1.0779, -2.7801], 0.14), "staff.socket", 0),
      ],
      "bean+necro",
    ),
    name: "Necromancer",
    note: "SHAPE_45 / HAT_45. The hood's hood-shape is smin'd with a peak; the robe's hem and belt are paint. The staff is beanWeapon shape 45 raised at rest (rot -1.5 about HAND+(0.2,0)): a long taper with the skull (dome smin jaw box) upright at its head-height end, keeping the `staff`/`staff.skull` tags. The skull's dark sockets are the shader's own `paint()` at rest (raise 0: SOCKET, not the cast glow), carried as interior `staff.socket` fills; its 0.03-wide teeth bars are omitted as sub-pixel (see the ops).",
  },
  {
    name: "Wall",
    body: "layer",
    kit: [],
    comp: "wall",
    note: "The verdict lists Wall as a bean body. It is not drawn as a unit at all: it is the walls layer (WALL_HEIGHT 7 px of face under a stone top, FACE_STEPS 6, WALL_SHADOW 4). This is a stand-in silhouette at that proportion.",
    ops: [
      add(B([0, -0.72], [1.05, 0.42], 0.05), "top"),
      add(B([0, -0.2], [1.02, 0.5], 0.04), "face"),
      add(B([0, 0.34], [1.05, 0.1], 0.04), "foot"),
    ],
  },
  {
    name: "Water",
    body: "layer",
    kit: [],
    comp: "water",
    note: "Not a unit: the water layer is a shore mask with two depth steps and a tainted swirl. This is a stand-in pool silhouette.",
    ops: [add(E([0, -0.3], [1.3, 0.4]), "pool"), add(E([-0.55, -0.62], [0.34, 0.14]), "ripple")],
  },
  {
    name: "Ice",
    body: "layer",
    kit: [],
    comp: "ice",
    note: "Not a unit: the ice layer is a frost mask with Voronoi cracks. Stand-in floe silhouette.",
    ops: [add(E([0, -0.3], [1.25, 0.42]), "floe"), add(T([0.2, -0.62], [0.7, -0.95], 0.1, 0.02), "shard")],
  },
  {
    name: "Mines",
    body: "mine",
    kit: ["plate", "light"],
    comp: "mine",
    note: "SHAPE_44, drawn in MINE_HALF 18.9 px: top ellipse r (MINE_SIZE 9.45, x MINE_SLANT 0.62) at -MINE_SIDE/2, a swept side, a plate r 5.46, a light r 2.23. Rescaled here to body radii.",
    ops: [
      add(B([0, -0.05], [0.5, 0.14], 0.02), "side"),
      add(Y([0, -0.17], [0.5, 0.31], -0.31), "top"),
      add(E([0, -0.15], [0.29, 0.18]), "plate"),
      add(C([0, -0.16], 0.12), "light"),
    ],
  },
  {
    name: "Banana Peel",
    body: "peel",
    kit: ["front", "right", "neck", "knob"],
    comp: "peel",
    note: "SHAPE_49: PEEL_V traced at PEEL_SCALE 0.04, its ground PEEL_GROUND 2.6 px below the quad's middle. The flaps are closed polygons (PEEL_FRONT 42 points, PEEL_RIGHT 29); the sheen is a line, not a flap.",
    ops: [
      add({ k: "p", pts: PEEL_FRONT }, "front"),
      add({ k: "p", pts: PEEL_RIGHT }, "right"),
      add(T([-0.13, 0.06], [-0.15, 0.0], 0.024, 0.02), "neck"),
      add(C([-0.19, -0.03], 0.035), "knob"),
    ],
  },
  {
    name: "Barrel",
    body: "barrel",
    kit: ["lid", "bung"],
    comp: "barrel",
    note: "SHAPE_17 is barrelBean: a drum `min(max(|x|-bulge, |y+1|-1), sdEllipse(g,(0.82,0.26)))` with a lid ellipse at -2.0 and a bung. Not a bean.",
    ops: [
      add(B([0, -1.0], [0.82, 1.0], 0.18), "drum"),
      add(E([0, -2.0], [0.86, 0.28]), "lid"),
      add(E([0.38, -2.03], [0.14, 0.07]), "bung"),
    ],
  },
  {
    name: "Tree",
    body: "tree",
    kit: ["canopy", "boughs", "roots"],
    comp: "tree",
    note: "SHAPE_28 is treeBean: a trunk taper, roots, boughs and a canopy of five smin'd circles. Not a bean.",
    ops: [
      add(T([0, -0.02], [0, -1.75], 0.25, 0.13), "trunk"),
      add(
        U(
          T([-0.05, -0.18], [-0.42, 0.0], 0.13, 0.04),
          T([0.05, -0.18], [0.4, 0.0], 0.13, 0.04),
        ),
        "roots",
      ),
      add(U(T([0, -1.05], [-0.55, -1.75], 0.08, 0.03), T([0, -1.3], [0.6, -1.95], 0.08, 0.03)), "boughs"),
      add(
        S(
          0.15,
          S(0.15, S(0.15, S(0.15, C([0, -2.2], 0.85), C([-0.62, -1.9], 0.62)), C([0.64, -1.98], 0.64)), C([0.1, -2.6], 0.58)),
          C([-0.3, -1.5], 0.45),
        ),
        "canopy",
      ),
    ],
  },
];

/** The one obvious shared shape: the plain bean with no kit. */
export const PLAIN = BEAN;
