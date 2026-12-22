//! The attack and aim pose curves, and the per-part transform they resolve to.
//!
//! Every formula here is copied from the unit fragment program (`c3e6031.pretty.js:22213`):
//! `jab`, `recoil` and `swordSwing` are its own curve helpers, and [`layer_part`] is the
//! attack/aim term each weapon branch applies about its pivot. The extracted layer geometry is
//! the branch at rest (`attack = 0`, `aim = 0`), so each transform below is the *difference*
//! from that rest, never the branch's absolute angle.

use super::{HAND, Motion};
use crate::types::BrushId;
use crate::visuals::frame::Part;

/// The `4.71239` in both attack curves, the shader's literal (`:22213`), not `1.5 * PI`.
const CURVE_K: f32 = 4.71239;
/// The Zombie's catalogue index (`src/data.rs` order): its arms are the only `arm.*` layers
/// the shader swings, so the arm transform is scoped to it.
const BRUSH_ZOMBIE: u32 = 16;
/// The Mage's catalogue index (`src/data.rs` order).
const BRUSH_MAGE: u32 = 18;
/// The point the Mage's staff turns about, `HAND + vec2(0.25, 0.0)` (`:22213`).
pub const MAGE_STAFF_PIVOT: [f32; 2] = [HAND[0] + 0.25, HAND[1]];
/// How far a cast raises the staff, the branch's `0.4 * raise` (`:22213`).
pub const MAGE_STAFF_RAISE: f32 = 0.4;
/// How far the spell's release kicks the staff back, `-0.3 * pose.y` (`:22213`).
pub const MAGE_STAFF_ATTACK: f32 = 0.3;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shader's `jab(a)` (`:22213`): snaps out over the first fifth of the attack, then
/// follows through past rest and back.
pub fn jab(a: f32) -> f32 {
    let t = 1.0 - a;
    if t < 0.2 {
        let s = t / 0.2;
        return 1.0 - (1.0 - s) * (1.0 - s) * (1.0 - s);
    }
    let u = (t - 0.2) / 0.8;
    (1.0 - u) * (1.0 - u) * (CURVE_K * u).cos()
}

/// The shader's `recoil(a)` (`:22213`): kicked all the way at once, then back.
pub fn recoil(a: f32) -> f32 {
    let t = 1.0 - a;
    (1.0 - t) * (1.0 - t) * (CURVE_K * t).cos()
}

/// The shader's `swordSwing(t)` (`:22213`), over an attack's time `t` 0 -> 1.
pub fn sword_swing(t: f32) -> f32 {
    if t < 0.12 {
        return (t / 0.12) * (t / 0.12) * 1.08;
    }
    if t < 0.25 {
        return 1.08 - 0.08 * smoothstep(0.12, 0.25, t);
    }
    1.0 - smoothstep(0.35, 1.0, t)
}

/// The attack/aim transform a layer takes, or `None` when its tag has no verified branch.
///
/// The returned `Part` replaces the plain sway transform for that layer, because the shader
/// turns the whole weapon about the branch's own pivot, not about the hand the sway uses.
pub fn layer_part(brush: BrushId, tag: &str, m: &Motion) -> Option<Part> {
    let a = m.attack.clamp(0.0, 1.0);
    let lean = m.weapon_lean();
    match tag {
        // A rifle (`beanWeapon` shapes 0 and 6, Soldier and Sniper): `rot(g - HAND,
        // held.x - kick * 0.35) + vec2(kick * 0.35, 0)`.
        "rifle" => {
            let kick = if a > 0.0 { recoil(a) } else { 0.0 };
            Some(Part {
                turn: Some((HAND, lean + m.aim - kick * 0.35)),
                shift: (kick * 0.35, 0.0),
                scale: None,
            })
        }
        // The Roman spear (shape 7, lowered): `rot(g - HAND, held.x * 0.7) - vec2(0.4 *
        // thrust, 0)` (the rest of its offset is already in the geometry).
        "spear" | "spear.head" => {
            let thrust = if a > 0.0 { jab(a) } else { 0.0 };
            Some(Part {
                turn: Some((HAND, 0.7 * (lean + m.aim))),
                shift: (-0.4 * thrust, 0.0),
                scale: None,
            })
        }
        // The Mage's staff (shape 21): `rot(g - HAND - vec2(0.25, 0.0),
        // -1.45 + 0.4 * raise - pose.y * 0.3)`, with no `held.x` lean. The extracted geometry
        // is that branch at rest (already turned -1.45 about the same pivot), so only the
        // difference from rest is applied, as one turn about `HAND + (0.25, 0)`.
        "staff" | "staff.orb" if brush.0 == BRUSH_MAGE => Some(Part {
            turn: Some((
                MAGE_STAFF_PIVOT,
                MAGE_STAFF_RAISE * m.raise - MAGE_STAFF_ATTACK * a,
            )),
            ..Part::STILL
        }),
        // The bow (shape 11): `rot(g - HAND, held.x - 0.12 * draw + shake)`; the draw is a
        // signature channel this port does not publish.
        "bow" => Some(Part {
            turn: Some((HAND, lean + m.aim)),
            ..Part::STILL
        }),
        // The katana (shape 46): `rot(g - pivot, -0.75 + held.x * 0.4 + cut)` about
        // `HAND - (0.05, 0.05)`, the rest angle already in the geometry.
        "katana.grip" | "katana.guard" | "katana.blade" => {
            let cut = if a > 0.0 {
                -0.95 + 2.15 * sword_swing(1.0 - a)
            } else {
                0.0
            };
            Some(Part {
                turn: Some(([HAND[0] - 0.05, HAND[1] - 0.05], 0.4 * (lean + m.aim) + cut)),
                ..Part::STILL
            })
        }
        // The Cavalry lance: `- vec2(thrust, 0)` with `thrust = jab * LANCE_THRUST` (0.5).
        // Its angle reads a signature/charge channel this port does not publish.
        "lance" | "lance.tip" | "lance.flag" => {
            let thrust = if a > 0.0 { jab(a) * 0.5 } else { 0.0 };
            Some(Part {
                turn: Some((HAND, lean)),
                shift: (-thrust, 0.0),
                scale: None,
            })
        }
        // A Zombie's arms (`zombieArm`): `rot(g - HAND, pose.x * 0.5)` and a box whose far
        // end grows by `2 * jab * 0.35`, i.e. a scale about its fixed near end `x = -0.3`.
        "arm.far" | "arm.near" if brush.0 == BRUSH_ZOMBIE => {
            let reach = if a > 0.0 { jab(a) * 0.35 } else { 0.0 };
            Some(Part {
                turn: Some((HAND, 0.5 * m.aim)),
                scale: Some(([-0.3, 0.0], [(1.35 + reach) / 1.35, 1.0])),
                shift: (0.0, 0.0),
            })
        }
        _ => None,
    }
}
