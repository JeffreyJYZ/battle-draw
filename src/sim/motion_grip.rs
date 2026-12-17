//! Per-definition ice grip, extracted from `c3e6031.pretty.js`.
//!
//! The bundle declares `iceGrip` on Dragon `1` (`:1446`), Cavalry `0.05`
//! (`:15614`), Ape `1` (`:17248`), Giant `1` (`:21359`) and Cheetah `0.6`
//! (`:23146`), and defaults an undeclared body to `S = 0.2` (`:16688`). On live
//! ice (`:17005-17010`) it sets `de = he * g` and `he *= max(g, M)` with
//! `M = 0.35` (`:16689`), so `(accelGrip, decelGrip) = (max(g, M), g)`.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::world::World;

/// Extracted `S` (`c3e6031.pretty.js:16688`): grip when a def declares none.
pub const ICE_GRIP_DEFAULT: f32 = 0.2;
/// Extracted `M` (`:16689`): floor on the iced acceleration factor.
pub const ICE_GRIP_FLOOR: f32 = 0.35;

/// The bundle's live-ice law at `:17009-17010`: `(accelGrip, decelGrip)`.
pub fn ice_grip_factors(g: f32) -> (f32, f32) {
    (g.max(ICE_GRIP_FLOOR), g)
}

/// Map the bundle's grip factors from the state this sim has. Keeps the
/// live-ice, non-prop, non-aquatic gates. There is no oil field here, so that
/// factor stays 1.
pub fn grip_for(w: &World, i: usize) -> (f32, f32) {
    let u = &w.units[i];
    let def = &UNIT_DEFS[u.def];
    let aquatic = def.name == "Piranha";
    if w.ice.cells() > 0 && !u.is_prop() && !aquatic && w.ice.hp_at(u.pos) > 0.0 {
        ice_grip_factors(def.ice_grip.unwrap_or(ICE_GRIP_DEFAULT))
    } else {
        (1.0, 1.0)
    }
}
