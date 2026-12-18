//! The sim half of near-miss morale suppression (`c3e6031.pretty.js:6335-6338`,
//! the `B.x` call at `:11228-11235`). Kept out of `first_hit`, which borrows
//! `&World`: `B.x` mutates morale, so this is a separate `&mut World` pass.

use super::defs::UNIT_DEFS;
use super::defs_table::aquatic_for;
use super::projectile::Projectile;
use super::projectile_hit::{PLASMA_HIT_RADIUS, submerged};
use super::world::World;
use crate::types::Vec2;

/// The near-miss band `n = M + 10` (`c3:6336`), added to the body's radius and
/// the plasma extra (`D = 4`, `c3:6302`).
pub const NEAR_MISS_EXTRA: f32 = 10.0;

/// The near-miss duck window (`c3:24198-24207`): 0.61 s from `flinchAt`.
pub const DUCK_WINDOW: f32 = 0.61;
/// The duck rise time (`c3:23778`): 0.06 s.
pub const DUCK_RISE: f32 = 0.06;
/// The duck hold before fall (`c3:24207`): 0.15 s.
pub const DUCK_HOLD: f32 = 0.15;
/// The duck fall time (`c3:24207`): 0.4 s.
pub const DUCK_FALL: f32 = 0.4;

/// Per-unit-frame duck factor (`c3:24198-24207`). `melee` is the brush's melee flag.
pub fn duck(flinch_at: f32, time: f32, melee: bool) -> f32 {
    if !melee || flinch_at <= 0.0 {
        return 0.0;
    }
    let et = time - flinch_at;
    if et < 0.0 || et >= DUCK_WINDOW {
        return 0.0;
    }
    if et < DUCK_RISE {
        et / DUCK_RISE
    } else {
        1.0 - ((et - DUCK_RISE - DUCK_HOLD) / DUCK_FALL).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "flinch_tests.rs"]
mod flinch_tests;

/// Apply `B.x` to every body whose closest approach falls outside the hit
/// radius but inside `radius + 10` (`c3:6330-6338`). The direct-hit arm is
/// `A < M*M`, so a body inside that radius, including a non-nearest one whose
/// `y >= W`, takes no near-miss charge. The bundle's per-body wall gate
/// `y < z` (`z = walls.raycast`, `c3:6303`) has no port counterpart; the
/// port's endpoint-only wall model uses `t <= 1` as the bound.
///
/// The skip predicates are the same ones `first_hit` applies (`c3:6322-6326`):
/// dead, same team, airborne, the passed body, a submerged deep-walker and a
/// frozen aquatic body. A wall crossing still returns before this pass in
/// `projectile_step`, as the bundle's `continue` does at `c3:6371`.
pub fn suppress(w: &mut World, p: &Projectile, from: Vec2, to: Vec2) {
    let sx = to.x - from.x;
    let sy = to.y - from.y;
    let len2 = (sx * sx + sy * sy).max(1e-6);
    let extra = if p.plasma { PLASMA_HIT_RADIUS } else { 0.0 };
    // Collect first: the scan holds `&World`, while B.x needs `&mut World`.
    // Only the two shipped nonzero brushes enter the vector, so an ordinary
    // volley adds one scan but no allocation.
    let mut charged: Vec<(usize, f32)> = Vec::new();
    for (j, u) in w.units.iter().enumerate() {
        if !u.alive
            || u.team == p.team
            || u.airborne()
            || j as i32 == p.passed
            || submerged(w, j)
            || (aquatic_for(&UNIT_DEFS[u.def].name) && w.ice.frozen_at(u.pos, &w.water))
        {
            continue;
        }
        let dx = u.pos.x - from.x;
        let dy = u.pos.y - from.y;
        let t = ((dx * sx + dy * sy) / len2).clamp(0.0, 1.0);
        let cx = dx - sx * t;
        let cy = dy - sy * t;
        let a2 = cx * cx + cy * cy;
        let reach = u.radius + extra;
        let n = reach + NEAR_MISS_EXTRA;
        // Strict inner and outer bounds: `A < M*M` is the hit arm, and
        // `A < n*n` is the near-miss arm, both from `c3:6334-6337`.
        let amount = super::morale_table::suppression(&UNIT_DEFS[u.def].name);
        if amount > 0.0 && t <= 1.0 && a2 >= reach * reach && a2 < n * n {
            charged.push((j, amount));
        }
    }
    for (j, amount) in charged {
        let u = &mut w.units[j];
        u.morale = (u.morale - amount).max(0.0);
        u.flinch_at = w.time;
    }
}
