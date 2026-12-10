//! Starting one of the Giant's blows: the extracted gate in front of the
//! stomp, the hurl and the swing (`c3e6031.pretty.js:21706-21786`).
//!
//! Split from [`super::giant_attack`] so the start gate and the running
//! machine stay separate files, as the repo's line cap asks.

use crate::sim::fmath::Det;
use crate::sim::world::World;

use super::{
    AIM_TOLERANCE, COOLDOWN_MAX, COOLDOWN_MIN, PHASE_WINDUP, SMALL_TARGET, STOMP_COOLDOWN,
    SWING_COOLDOWN, SWING_DELAY, WINDUP, hurl,
};

/// Try to start one of the Giant's attacks. Called from the attack dispatch
/// while the body is engaged; the bundle's own gates are re-checked here.
pub fn start(w: &mut World, i: usize, target: usize) {
    let t = target;
    if t >= w.units.len() || !w.units[t].alive || w.units[t].team == w.units[i].team {
        return;
    }
    let (ux, uy, uradius, ufacing) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.facing)
    };
    let (vx, vy, vradius, vprop, vclimb, vteam) = {
        let v = &w.units[t];
        (
            v.pos.x,
            v.pos.y,
            v.radius,
            v.is_prop(),
            v.stance.climb,
            v.team,
        )
    };
    let aim = (vy - uy).det_atan2(vx - ux);
    if crate::sim::motion::shortest_angle(ufacing - aim).abs() >= AIM_TOLERANCE {
        return;
    }
    let small =
        vprop || (vradius < SMALL_TARGET * uradius && vteam != w.units[i].team && vclimb == 0.0);
    if small {
        let p = crate::sim::stomp::point(w, i);
        let gap = (vx - p.x).det_hypot(vy - p.y);
        // The bundle charges instead while the target is outside the stomp
        // point's reach (`:21718-21733`).
        if gap > vradius + crate::sim::stomp::STOMP_REACH * uradius * 0.8 {
            return;
        }
        let cd = STOMP_COOLDOWN * w.rng.range(COOLDOWN_MIN, COOLDOWN_MAX);
        w.units[i].cooldown = cd;
        let g = &mut w.units[i].giant;
        g.phase = PHASE_WINDUP;
        g.timer = w.time + WINDUP;
        g.held = None;
        return;
    }
    // Sub-state `N` (`:21768-21782`): a light, grounded, non-prop victim is
    // grabbed rather than swung at, on a 20% roll.
    if hurl::begin(w, i, t) {
        return;
    }
    let cd = SWING_COOLDOWN * w.rng.range(COOLDOWN_MIN, COOLDOWN_MAX);
    w.units[i].cooldown = cd;
    w.units[i].stance.attack = 1.0;
    let g = &mut w.units[i].giant;
    g.phase = super::PHASE_SWING;
    g.timer = w.time + SWING_DELAY;
    g.held = None;
}
