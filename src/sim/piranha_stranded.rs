//! The Piranha's stranded arm (`c3e6031.pretty.js:5263-5295`): out of water it
//! drains `maxHp/7` HP a second, then flops toward the nearest wet cell (or a
//! random way) on a jittered timer.

use super::HOP_SCALE;
use super::helpers::set_state;
use crate::sim::damage;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;

/// One tick of the dry arm, called before the stun test (the bundle returns
/// from here first) and from the stun block for a dry body.
pub(super) fn run(w: &mut World, i: usize, dt: f32) {
    set_state(w, i, state::IDLE);
    w.units[i].facing = w.units[i].piranha.heading;
    // `B.h(t, i, (maxHp/7)*dt, -1)`: a self-drain with no attacker.
    damage::apply(w, i, (w.units[i].max_hp / 7.0) * dt, -1);
    if w.units[i].hp <= 0.0 || w.units[i].z > 0.0 || w.units[i].vz > 0.0 {
        return;
    }
    if w.units[i].timer == 0.0 {
        w.units[i].timer = w.time + HOP_SCALE * w.rng.range(0.3, 1.0);
    }
    if w.time < w.units[i].timer {
        return;
    }
    w.units[i].timer = w.time + HOP_SCALE * w.rng.range(0.6, 1.5);
    let p = w.units[i].pos;
    let mut e;
    let mut n;
    let nearest = if w.water.cells() > 0 {
        step_move::nearest_wet(w, p, 40.0)
    } else {
        None
    };
    if let Some(q) = nearest {
        e = q.x - p.x;
        n = q.y - p.y;
    } else {
        let a = w.rng.next_f32() * std::f32::consts::TAU;
        e = a.det_cos();
        n = a.det_sin();
    }
    let o = {
        let len = e.det_hypot(n);
        if len == 0.0 { 0.001 } else { len }
    };
    e /= o;
    n /= o;
    let side = 45.0 * w.rng.range(0.6, 1.2);
    let up = 110.0 * w.rng.range(0.7, 1.2);
    crate::sim::toss::toss(w, i, e, n, side, up);
}
