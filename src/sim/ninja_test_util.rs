//! Shared setup for the Ninja brain tests: a two-body world and a step loop
//! that drives the production dispatch.

use crate::sim::defs::index_of;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

pub(super) const DT: f32 = 1.0 / 60.0;

pub(super) fn at(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

/// A Ninja of team 0 at `sp` with a Soldier of team 1 at `tp`.
pub(super) fn world(sp: Vec2, tp: Vec2) -> (World, usize, usize) {
    let mut w = World::new(1280.0, 720.0, 11);
    w.units.push(mk_unit(0, 0, index_of("Ninja"), sp));
    w.units.push(mk_unit(1, 1, index_of("Soldier"), tp));
    w.units[0].target = Some(1);
    w.units[0].react_target = Some(1);
    w.units[0].react = 0.0;
    (w, 0, 1)
}

/// Run the production step `n` times with `t` as the Ninja's target.
pub(super) fn ticks(w: &mut World, i: usize, t: Option<usize>, n: usize) {
    for _ in 0..n {
        w.units[i].react = 0.0;
        w.tick += 1;
        w.time += DT;
        step::step(w, i, t, None, DT);
    }
}
