//! The body-hit test for a travelling projectile, split from
//! [`super::projectile_step`] so both stay under the repo's per-file cap.

use super::damage;
use super::projectile::Projectile;
use super::world::World;
use crate::types::Vec2;

/// Extra hit radius a plasma bolt has (`D = G ? 4 : 0`, `c3e6031.pretty.js:3602`).
pub const PLASMA_HIT_RADIUS: f32 = 4.0;
/// A shield facing the shot makes a body count as this much denser
/// (`Object(B.v)(...) > 0 ? 2 : 0` added to density, `c3:6360`).
pub const SHIELD_DENSITY: f32 = 2.0;

/// The nearest body whose circle the path crosses, with the hit point. The
/// bundle projects each body onto the step and keeps the smallest fraction
/// (`c3:6328-6334`), skipping the body already passed (`e === U`, `:6322`).
pub fn first_hit(w: &World, p: &Projectile, from: Vec2, to: Vec2) -> Option<(usize, Vec2)> {
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let extra = if p.plasma { PLASMA_HIT_RADIUS } else { 0.0 };
    let mut best: Option<(usize, f32)> = None;
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive || u.team == p.team || u.airborne() || j as i32 == p.passed {
            continue;
        }
        let dx = u.pos.x - from.x;
        let dy = u.pos.y - from.y;
        let t = ((dx * sx + dy * sy) / len2).clamp(0.0, 1.0);
        let cx = dx - sx * t;
        let cy = dy - sy * t;
        let reach = u.radius + extra;
        if cx * cx + cy * cy < reach * reach && best.is_none_or(|(_, bt)| t < bt) {
            best = Some((j, t));
        }
    }
    best.map(|(j, t)| {
        (
            j,
            Vec2 {
                x: from.x + sx * t,
                y: from.y + sy * t,
            },
        )
    })
}

/// The shield term of the penetration density: a shield facing the incoming
/// shot blocks it harder.
pub fn shield_density(w: &World, j: usize, from: Vec2) -> f32 {
    if damage::shield_block(&w.units[j], from.x, from.y) > 0.0 {
        SHIELD_DENSITY
    } else {
        0.0
    }
}
