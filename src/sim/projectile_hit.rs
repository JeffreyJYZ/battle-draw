//! The body-hit test for a travelling projectile, split from
//! [`super::projectile_step`] so both stay under the repo's per-file cap.

use super::damage;
use super::projectile::Projectile;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extra hit radius a plasma bolt has (`D = G ? 4 : 0`, `c3e6031.pretty.js:3602`).
pub const PLASMA_HIT_RADIUS: f32 = 4.0;
/// A shield facing the shot makes a body count as this much denser
/// (`Object(B.v)(...) > 0 ? 2 : 0` added to density, `c3:6360`).
pub const SHIELD_DENSITY: f32 = 2.0;
/// The arrow's final-point tolerance in px (`c3:3853`).
pub const AT_POINT_REACH: f32 = 5.0;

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

/// Every flammable body the Flamethrower's `ct` sweep reaches in one tick,
/// nearest first (`c3:3635-3643`). A body only takes flame when its own
/// definition declares `flammability > 0`, and the flame's age adds to the
/// reach (`j = 1 - life/maxLife` at `:3612`, `radius + j` at `:3642`).
/// Unlike `first_hit` this has no passed-body skip: the reference's flame
/// keeps meeting the same body while it is inside the growing reach. The
/// nested cell scan at `c3:3618-3659` hits every body in the sweep, so this
/// returns all of them and the caller applies the single `c3:3661` halving
/// after the whole loop.
pub fn flammable_hits(
    w: &World,
    p: &Projectile,
    from: Vec2,
    to: Vec2,
    extra: f32,
) -> Vec<(usize, Vec2)> {
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let mut hits = Vec::new();
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive || u.team == p.team || u.airborne() {
            continue;
        }
        if super::defs::UNIT_DEFS[u.def].flammability <= 0.0 {
            continue;
        }
        let dx = u.pos.x - from.x;
        let dy = u.pos.y - from.y;
        let t = ((dx * sx + dy * sy) / len2).clamp(0.0, 1.0);
        let cx = dx - sx * t;
        let cy = dy - sy * t;
        let reach = u.radius + extra;
        if cx * cx + cy * cy < reach * reach {
            hits.push((
                t,
                j,
                Vec2 {
                    x: from.x + sx * t,
                    y: from.y + sy * t,
                },
            ));
        }
    }
    // Nearest first, tie-broken by unit index: a stable order that keeps one
    // kindle draw pair per body (`c3:3645`) reproducible under a fixed seed.
    hits.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, j, at)| (j, at)).collect()
}

/// The Archer's `ft` endpoint test (`c3:3852-3853`): once the life runs out, a
/// body counts when its distance to the final point *minus its radius* is
/// under 5 px, not when a swept segment crosses it mid-flight.
pub fn at_point(w: &World, p: &Projectile, at: Vec2) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive || u.team == p.team || u.airborne() || super::damage::wet(w, j) {
            continue;
        }
        let gap = (u.pos.x - at.x).det_hypot(u.pos.y - at.y) - u.radius;
        if gap < AT_POINT_REACH && best.is_none_or(|(_, bg)| gap < bg) {
            best = Some((j, gap));
        }
    }
    best.map(|(j, _)| j)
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
