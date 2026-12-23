//! The Ape's shared reads and writes: speeds, state, steering, the damage
//! helpers and the body queries, split from [`super`] to stay under the cap.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

pub(crate) fn is_ape(w: &World, i: usize) -> bool {
    UNIT_DEFS[w.units[i].def].name == "Ape"
}

pub(crate) fn walk(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

pub(crate) fn run_speed(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0)
}

/// Extracted `_t.b` (`:11554-11556`): write the state and reset `stateTime` on
/// a change, never the timer.
pub(crate) fn set_state(w: &mut World, i: usize, s: u8) {
    if w.units[i].state != s {
        w.units[i].state = s;
        w.units[i].state_time = 0.0;
    }
}

/// The bundle's steering after a brain that set no goal: decelerate and move.
pub(crate) fn hold(w: &mut World, i: usize, dt: f32) {
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    step_move::brake(w, i, dt);
    step_move::integrate(w, i, dt);
}

/// A brain goal through flock steering, then the motion step.
pub(crate) fn move_goal(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    let goal = crate::sim::ai::steer(w, i, goal);
    crate::sim::motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted `isCurrent(n, gen)` (`:10976-10983`): a slot is still the body
/// the Ape remembered when it is alive, the generation matches and HP is up.
pub(crate) fn is_current(w: &World, n: i32, gen_id: u32) -> bool {
    n >= 0 && {
        let e = n as usize;
        e < w.units.len()
            && w.units[e].alive
            && w.units[e].generation == gen_id
            && w.units[e].hp > 0.0
    }
}

/// Extracted `r.r` = `Mt` (`:11319-11321`): drop the perch, the climb and the
/// concealment it gave.
pub(crate) fn clear_perch(w: &mut World, i: usize) {
    w.units[i].stance.perch = 0;
    w.units[i].stance.climb = 0.0;
    w.units[i].conceal.hidden = 0.0;
}

/// Extracted `U` (`:17658-17660`): five seconds of rage.
pub(crate) fn rage(w: &mut World, i: usize) {
    w.units[i].ape.rage = w.time + 5.0;
}

/// Extracted `et` (`:11236-11243`): a climbing body takes no shove, and the
/// impulse is divided by its mass floor.
pub(crate) fn push(w: &mut World, i: usize, dir: Vec2, force: f32, stun: f32) {
    if w.units[i].stance.climb > 0.0 {
        return;
    }
    let mass = crate::sim::motion::motion_for(w.units[i].def)
        .mass
        .max(0.25);
    let l = force / mass;
    w.units[i].vel.x += dir.x * l;
    w.units[i].vel.y += dir.y * l;
    if stun > w.units[i].stun {
        w.units[i].stun = stun;
    }
}

/// Extracted `J(t,i,e)` (`:17663-17676`): any live, visible enemy within
/// `e + radius`. The bundle's grid mask counts every enemy, the body in the
/// Ape's grip included, which would abort the hold before it starts (the grab
/// range sits deep inside `e + radius`); the port excludes the body the caller
/// is working with, so `except` is the hurl victim or the current target.
pub(crate) fn enemy_near(w: &World, i: usize, reach: f32, except: Option<usize>) -> bool {
    let p = w.units[i].pos;
    let r = reach + w.units[i].radius;
    w.units.iter().enumerate().any(|(k, o)| {
        Some(k) != except
            && k != i
            && o.alive
            && o.hp > 0.0
            && o.team != w.units[i].team
            && o.conceal.hidden <= 0.0
            && (o.pos.x - p.x).det_hypot(o.pos.y - p.y) <= r
    })
}
