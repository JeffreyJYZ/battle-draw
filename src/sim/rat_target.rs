//! The Rat's target branch (`c3e6031.pretty.js:13980-14077`): the Charge lead
//! pursuit and the Engage bite with its plague and undead arms.

use super::{WANDER_SCALE, run_speed, set_state};
use crate::sim::damage;
use crate::sim::fmath::Det;
use crate::sim::plague;
use crate::sim::specials_apply;
use crate::sim::state;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted target present branch (`:13980-14077`). Returns the angle to face
/// when the bundle writes `u.face`, `None` on the Charge arm.
pub(super) fn run(w: &mut World, i: usize, e: usize, goal: &mut Vec2) -> Option<f32> {
    let n = w.units[e].pos.x - w.units[i].pos.x;
    let o = w.units[e].pos.y - w.units[i].pos.y;
    let l = n.det_hypot(o).max(0.001);
    let contact = w.units[i].radius + w.units[e].radius;
    if l > contact + 3.0 {
        set_state(w, i, state::CHARGE);
        // The wall route (`:13986-14049`) needs `los` and a wall nav grid this
        // port lacks; the direct Charge goal below is the bundle's own non-wall
        // branch. See the report for the exact dependency.
        let mut r = n;
        let mut c = o;
        if l < 90.0 {
            // `atan2(-o,-n) + wander * S * (1 - l/90)`, then the lead point
            // `target + (contact + 1) * dir`.
            let a = (-o).det_atan2(-n) + w.units[i].wander * WANDER_SCALE * (1.0 - l / 90.0);
            r = w.units[e].pos.x + a.det_cos() * (contact + 1.0) - w.units[i].pos.x;
            c = w.units[e].pos.y + a.det_sin() * (contact + 1.0) - w.units[i].pos.y;
        }
        let g = r.det_hypot(c).max(0.001);
        let speed = run_speed(w, i);
        *goal = Vec2 {
            x: (r / g) * speed,
            y: (c / g) * speed,
        };
        return None;
    }
    set_state(w, i, state::ENGAGE);
    *goal = Vec2 { x: 0.0, y: 0.0 };
    let face = o.det_atan2(n);
    if w.units[i].cooldown > 0.0 {
        return Some(face);
    }
    // `x = r.B(t,e)`: the perch redirect resolves to the victim itself here.
    let x = e;
    // `r.h(t,x, 6 + 1.5*rng.signed(), i)` returns the shield multiplier `m`, the
    // same value `damage::apply` returns. The jitter draw is read first so the
    // world is not borrowed twice.
    let jitter = 1.5 * w.rng.signed();
    let m = damage::apply(w, x, 6.0 + jitter, i as i32);
    // `x === e && rng.next() < 0.35 -> v.d(t,e)`: the plague roll always runs
    // on this port's identity redirect, consuming one draw.
    if w.rng.next_f32() < 0.35 {
        plague::infect(w, x);
    }
    // `look.undead && c.n(t,x,i,0.3*m,0)`: the undead body's infection attempt.
    if w.units[i].undead {
        specials_apply::infect(w, x, i, 0.3 * m);
    }
    let (px, who) = (w.units[i].pos.x, crate::sim::voices::who(&w.units[i]));
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, px, w.w, who);
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = 0.5 * w.rng.range(0.8, 1.25);
    Some(face)
}
