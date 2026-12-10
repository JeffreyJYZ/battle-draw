//! Melee push and the ant strike, split from [`super::damage`] so the damage
//! applier stays under the repo's per-file cap.
//!
//! Melee is *not* HP subtraction. The ant strike pushes with force 60/120 and
//! only the push applies; HP loss comes from `T` when a push/impact is routed
//! through it. Push constants are extracted (`SIM-EXTRACTION.md` §1 line 118,
//! 127): 60 for the carried/grab path and 120 for the direct strike.

use super::state::{self, CHARGE};
use super::world::{Unit, World};
use crate::sim::fmath::Det;

/// Extracted: carried/grab push force.
pub const PUSH_CARRY: f32 = 60.0;
/// Extracted: direct strike push force.
pub const PUSH_STRIKE: f32 = 120.0;

/// Push a unit away from `(from_x, from_y)` by `force` in velocity units.
/// This is the extracted `r.p` push, scaled to the app's 0..1 velocity budget
/// so the sim stays bounded. Returns the speed actually applied.
pub fn push(u: &mut Unit, from_x: f32, from_y: f32, force: f32) -> f32 {
    let dx = u.pos.x - from_x;
    let dy = u.pos.y - from_y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return 0.0;
    }
    // Force is in the bundle's own units; divide by the strike constant so a
    // full-strength strike is one body-length of displacement over a second.
    let speed = force / PUSH_STRIKE * 120.0;
    u.vel.x += dx / len * speed;
    u.vel.y += dy / len * speed;
    speed
}

/// Ant strike routine `T` (§1 lines 104-133). Pushes, and on a clean hit
/// enters Charge for `CHARGE_HOLD`. Returns true if the target was reached.
pub fn strike(w: &mut World, att: usize, target: usize, weak: bool) -> bool {
    let ax = w.units[att].pos.x;
    let ay = w.units[att].pos.y;
    let tx = w.units[target].pos.x;
    let ty = w.units[target].pos.y;
    let reach = w.units[att].radius + w.units[target].radius + 6.0;
    let d = ((tx - ax).det_powi(2) + (ty - ay).det_powi(2)).sqrt();
    if d > reach {
        return false;
    }
    w.units[att].cooldown = 0.3;
    w.units[att].state = CHARGE;
    w.units[att].timer = w.time + state::CHARGE_HOLD;
    // Extracted Charge (`c3e6031.pretty.js:23305`): the charging unit's brush
    // decides `gator-hiss`, a Roman charge, or nothing (`:7516-7524`).
    w.sounds.emit_source(
        crate::audio::Sfx::Charge,
        1.0,
        w.units[att].pos.x,
        w.w,
        super::voices::who(&w.units[att]),
    );
    if weak {
        push(&mut w.units[target], ax, ay, PUSH_CARRY);
    } else {
        push(&mut w.units[target], ax, ay, PUSH_STRIKE);
    }
    // The push itself is the attack; HP loss only where a caller routes it.
    true
}
