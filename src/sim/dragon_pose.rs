//! The Dragon's published pose channels, the extracted `at(t, i)`
//! (`c3e6031.pretty.js:2035-2070`): how far its wings are out and flapping,
//! its jaws, its tail and where its head turns.
//!
//! The renderer owns the drawing; this is only the state it reads, computed
//! from the unit's own leap/kick phase, attack pose and target. Split from
//! [`super`] so the state machine and the pose stay separate files.

use super::{Dragon, KICK_TIME, PHASE_KICK};
use crate::sim::fmath::Det;
use crate::sim::world::World;

/// The Dragon's five draw channels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub wings: f32,
    pub flap: f32,
    pub jaws: f32,
    pub tail: f32,
    pub head: f32,
}

/// The pose channels at this instant.
pub fn pose(w: &World, i: usize) -> Pose {
    let u = &w.units[i];
    let d: &Dragon = &u.dragon;
    let leap = d.in_leap();
    let kick = d.phase == PHASE_KICK;
    let attack = u.stance.attack.clamp(0.0, 1.0);
    let towards = u
        .target
        .filter(|&t| t < w.units.len())
        .map(|t| (w.units[t].pos.y - u.pos.y).det_atan2(w.units[t].pos.x - u.pos.x));
    Pose {
        // `o` (`:2041-2046`): 1 through every leap phase, 0.35 through the kick.
        wings: if leap {
            1.0
        } else if kick {
            0.35
        } else {
            0.0
        },
        // `n ? 1 : 0` (`:2061`).
        flap: if leap { 1.0 } else { 0.0 },
        // `r` (`:2047-2056`): a leap's bite is a held 0.8.
        jaws: if attack <= 0.0 {
            0.0
        } else if leap {
            0.8
        } else {
            (std::f32::consts::PI * attack).det_sin()
        },
        // `c` (`:2057`): the kick's tail settles as its timer runs out.
        tail: if kick {
            (1.0 - (d.timer - w.time) / KICK_TIME).clamp(0.0, 1.0)
        } else {
            0.0
        },
        // `head` (`:2064-2069`): only a leap that is biting turns its head.
        head: match towards {
            Some(a) if leap && attack > 0.0 => head_turn(d.wander, a),
            _ => 0.0,
        },
    }
}

/// Extracted `Q` (`:1920-1923`): the head's limited turn toward `a`, `I = 0.85`
/// of it, clamped to `H = 0.8`.
fn head_turn(side: f32, a: f32) -> f32 {
    let p = a.det_sin().det_atan2(a.det_cos() * side) * 0.85;
    p.clamp(-0.8, 0.8)
}
