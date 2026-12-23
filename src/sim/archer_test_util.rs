//! Shared setup for the Archer brain tests: a two-body world, and a step loop
//! that skips the reaction pause.

use crate::sim::defs::index_of;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

pub(super) const DT: f32 = 1.0 / 60.0;

pub(super) fn world(shooter: &str, sp: Vec2, tp: Vec2) -> (World, usize, usize) {
    let mut w = World::new(800.0, 600.0, 7);
    w.units.push(mk_unit(0, 0, index_of(shooter), sp));
    w.units.push(mk_unit(1, 1, index_of("Soldier"), tp));
    w.units[0].react_target = Some(1);
    w.units[0].react = 0.0;
    (w, 0, 1)
}

/// Run the production step for the shooter `n` times with `t` as its target.
pub(super) fn ticks(w: &mut World, i: usize, t: Option<usize>, n: usize) {
    for _ in 0..n {
        w.units[i].react = 0.0;
        // The production step assumes the battle loop already advanced the
        // clock (`Battle::tick`); a direct call must do it itself.
        w.tick += 1;
        w.time += DT;
        step::step(w, i, t, None, DT);
    }
}
