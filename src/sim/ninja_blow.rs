//! The shared blow helpers the Ninja's melee and dash sweep both call: the
//! extracted push `r.p` (`c3e6031.pretty.js:11236-11243`) and credit `r.g`
//! (`:11254-11266`).

use crate::audio::Sfx;
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::world::World;

/// Extracted `r.p` push (`:11236-11243`): a climbing body is skipped, else the
/// shove is `force / max(0.25, mass)` along `(nx, ny)` and the stun is the
/// larger of the two.
pub(super) fn push(w: &mut World, e: usize, nx: f32, ny: f32, force: f32, stun: f32) {
    if w.units[e].stance.climb > 0.0 {
        return;
    }
    let mass = motion::motion_for(w.units[e].def).mass.max(0.25);
    let l = force / mass;
    w.units[e].vel.x += nx * l;
    w.units[e].vel.y += ny * l;
    if stun > w.units[e].stun {
        w.units[e].stun = stun;
    }
}

/// Extracted `r.g` credit (`:11254-11266`): a blocked victim rings a `Block`
/// and sprays one Spark puff from the blow's direction, fanned by the RNG.
pub(super) fn credit(w: &mut World, attacker: usize, victim: usize, m: f32) {
    if m >= 1.0 {
        return;
    }
    let (vx, vy, vr) = {
        let v = &w.units[victim];
        (v.pos.x, v.pos.y, v.radius)
    };
    let who = crate::sim::voices::who(&w.units[victim]);
    w.sounds.emit_source(Sfx::Block, 1.0 - m, vx, w.w, who);
    let dx = w.units[attacker].pos.x - vx;
    let dy = w.units[attacker].pos.y - vy;
    let len = dx.det_hypot(dy).max(1.0);
    let side = if w.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
    let angle = dy.det_atan2(dx) + side * (0.9 + 0.6 * w.rng.next_f32());
    w.dust.add(
        vx + (dx / len) * vr,
        vy + (dy / len) * vr,
        angle,
        0.8,
        DustKind::Spark,
    );
}
