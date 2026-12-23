//! The Archer brain's two movement branches: the no-target `h.a`/Idle
//! (`c3e6031.pretty.js:22320-22323`) and `m.a` (`:22334-22342`).

use super::{run, set_state, walk};
use crate::sim::contact_reaction;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::step_move::{brake, integrate};
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

/// The no-target branch (`:22320-22323`): clear the draw, run `h.a` (module
/// 440 `m`, ported as [`contact_reaction`]) and otherwise go Idle.
pub(super) fn no_target(w: &mut World, i: usize, dt: f32) {
    w.units[i].archer.draw = 0.0;
    if contact_reaction::apply(w, i, dt) {
        return;
    }
    contact_reaction::fallback(w, i, dt);
}

/// `m.a` (`:22334-22342`, module 492 `G`, `:12969-12973`): write `Advance`, walk
/// at `walkSpeed` toward the target, and face it only with line of sight.
pub(super) fn move_helper(w: &mut World, i: usize, t: usize, dx: f32, dy: f32, dt: f32) {
    set_state(w, i, state::ADVANCE);
    let speed = walk(w, i);
    let len = dx.det_hypot(dy);
    let len = if len == 0.0 { 1.0 } else { len };
    let goal = Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    };
    motion::apply(w, i, goal, dt);
    integrate(w, i, dt);
    if line_of_sight(w, i, t) {
        w.units[i].facing = dy.det_atan2(dx);
    }
}

/// The bundle's `1 === u.los[i] || 0 === t.walls.count`: a clear line, or no
/// wall on the field at all.
fn line_of_sight(w: &World, i: usize, t: usize) -> bool {
    let wall = w.terrains.iter().any(|tr| tr.kind == TerrainKind::Wall);
    !wall || crate::sim::giant_attack::line_clear(w, w.units[i].pos, w.units[t].pos)
}

/// The Flee branch's goal (`:22319`, `r.l` = `It`): the production flee goal at
/// the def's run speed.
pub(super) fn flee(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let want = crate::sim::step_move::flee_goal(w, i, target, run(w, i), dt);
    motion::apply(w, i, want, dt);
    integrate(w, i, dt);
}

/// The Alert arm (`:22331-22333`): face the target and brake.
pub(super) fn alert(w: &mut World, i: usize, dx: f32, dy: f32, dt: f32) {
    set_state(w, i, state::ALERT);
    w.units[i].facing = dy.det_atan2(dx);
    brake(w, i, dt);
    integrate(w, i, dt);
}
