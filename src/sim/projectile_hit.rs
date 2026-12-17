//! The body-hit test for a travelling projectile, split from
//! [`super::projectile_step`] so both stay under the repo's per-file cap.

use super::damage;
use super::projectile::Projectile;
use super::terrain_mask::{SHALLOW_LEVEL, SUBMERGE_DEPTH_MAX, WET_LEVEL};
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
/// The bundle's submerged radius multiplier `v = 2.2` (`c3:12302`).
const SUBMERGE_V: f32 = 2.2;
/// The two ends of the bundle's `x` ramp (`y = 4`, `w = 26`, `c3:12303-12304`).
const X_LOW: f32 = 4.0;
const X_HIGH: f32 = 26.0;

/// The nearest body whose circle the path crosses, with the hit point. The
/// bundle projects each body onto the step and keeps the smallest fraction
/// (`c3:6328-6334`), skipping the body already passed (`e === U`, `:6322`), a
/// submerged deep-walker (`c3:6325`) and a frozen aquatic body (`c3:6323`).
pub fn first_hit(w: &World, p: &Projectile, from: Vec2, to: Vec2) -> Option<(usize, Vec2)> {
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let extra = if p.plasma { PLASMA_HIT_RADIUS } else { 0.0 };
    let mut best: Option<(usize, f32)> = None;
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive
            || u.team == p.team
            || u.airborne()
            || j as i32 == p.passed
            || submerged(w, j)
            || (super::defs_table::aquatic_for(&super::defs::UNIT_DEFS[u.def].name)
                && w.ice.frozen_at(u.pos, &w.water))
        {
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

/// The bundle's `x(depth)` (`c3:12305-12310`): 0 below `f = 0.05`, linear up to
/// `y = 4` at `l = 0.45`, then a smoothstep to `w = 26` at `h = 1` (`:11952-11956`).
pub fn submerge_x(depth: f32) -> f32 {
    if depth < WET_LEVEL {
        0.0
    } else if depth <= SHALLOW_LEVEL {
        X_LOW * (depth / SHALLOW_LEVEL).min(1.0)
    } else {
        let e = ((depth - SHALLOW_LEVEL) / (SUBMERGE_DEPTH_MAX - SHALLOW_LEVEL)).min(1.0);
        X_LOW + (X_HIGH - X_LOW) * e * e * (3.0 - 2.0 * e)
    }
}

/// `d.submerged(u, e, O.c[h[e]])` (`c3:12258-12262`), the skip the bundle
/// applies at the arrow's final point (`c3:3851`) and inside the swept body
/// loop (`c3:6325`, gated there by `f = deepCells > 0` at `:6268`). No deep
/// cells, a non-deep-walker or a raised body all read dry; otherwise
/// `x(depthAt)` must reach the body's radius times `v = 2.2`.
pub fn submerged(w: &World, j: usize) -> bool {
    let u = &w.units[j];
    let deep_walker =
        super::defs_table::deep_walker_for(&super::defs::UNIT_DEFS[u.def].name) || u.undead;
    if w.water.deep_cells() == 0 || !deep_walker || u.z > 0.0 {
        return false;
    }
    submerge_x(w.water.depth_at(u.pos)) >= u.radius * SUBMERGE_V
}

/// The Archer's `ft` endpoint test (`c3:3852-3853`): once the life runs out, a
/// body counts when its distance to the final point *minus its radius* is
/// under 5 px, not when a swept segment crosses it mid-flight.
pub fn at_point(w: &World, p: &Projectile, at: Vec2) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive || u.team == p.team || u.airborne() || submerged(w, j) {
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

/// Extracted `B.p` push multiplier, the `1 *` in `1 * damage * l` (`c3:6394`).
pub const BULLET_PUSH: f32 = 1.0;
/// Extracted `d >= 50 ? 0.22 * l : 0` (`c3:6395`).
pub const BULLET_STUN_DAMAGE: f32 = 50.0;
pub const BULLET_STUN: f32 = 0.22;

/// Extracted `B.p` (`c3:6389-6395`): shove a struck body along the shot by
/// `1 * damage * blocked / max(0.25, mass)` and raise its stun to
/// `0.22 * blocked` when the shot's own damage reaches 50. `et` returns early
/// for a climbing body (`c3:11238`), so the gate stays here, outside the shared
/// `knockback` helper used by arrows, flames and blasts.
pub fn bullet_hit_push(w: &mut World, j: usize, from: Vec2, to: Vec2, damage: f32, blocked: f32) {
    if w.units[j].stance.climb > 0.0 {
        return;
    }
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let h = (sx * sx + sy * sy).max(1e-6).sqrt();
    let dir = Vec2 {
        x: sx / h,
        y: sy / h,
    };
    let stun = if damage >= BULLET_STUN_DAMAGE {
        BULLET_STUN * blocked
    } else {
        0.0
    };
    super::explosion::knockback(w, j, dir, BULLET_PUSH * damage * blocked, stun);
}
