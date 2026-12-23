//! False-branch behaviour of the per-brush `m` call sites and the shared
//! ranged brain's post-`hold_alert` fallthrough (`c3e6031.pretty.js`): state
//! becomes `Idle`, then the brush's own idle wander, heading wander or reload
//! gate runs. Every brain clears its goal before the branch, so pure Idle
//! bodies brake and stop.

use super::wander;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::step_move::{brake, integrate};
use crate::sim::world::World;
use crate::types::Vec2;

/// The bundle's fixed brain step (`r.a`, module 380 `:10858`), used by the
/// Rat and Giant brains whose signatures take no `dt`.
const BUNDLE_DT: f32 = 1.0 / 60.0;

fn set_idle(w: &mut World, i: usize) {
    if w.units[i].state != state::IDLE {
        w.units[i].state = state::IDLE;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(state::IDLE, w.time);
    }
}

fn brake_and_integrate(w: &mut World, i: usize, dt: f32) {
    brake(w, i, dt);
    integrate(w, i, dt);
}

/// Run the brush's false branch after `m` declined. Returns false when the
/// brush's brain does not reach the branch (Ant with a live colony) or when
/// the brush is not a caller.
pub(super) fn fallback(w: &mut World, i: usize, dt: f32) -> bool {
    let name = UNIT_DEFS[w.units[i].def].name.clone();
    if super::memory(&name).is_none() || !super::reaches_m(w, i) {
        return false;
    }
    set_idle(w, i);
    match name.as_str() {
        // Flamethrower `:4875-4877`: ammo < 90 and reload <= 0 -> 2.2 s.
        "Flamethrower" => {
            if w.units[i].ammo < 90.0 && w.units[i].reload <= 0.0 {
                w.units[i].reload = 2.2;
            }
            brake_and_integrate(w, i, dt);
        }
        // Grenadier `:5088-5090`: ammo < 6 and reload <= 0 -> 4 s.
        "Grenadier" => {
            if w.units[i].ammo < 6.0 && w.units[i].reload <= 0.0 {
                w.units[i].reload = 4.0;
            }
            brake_and_integrate(w, i, dt);
        }
        // Shared ranged `:12937-12942` (`O` clears cover, absent here).
        "Soldier" => {
            ranged_idle_reload(w, i);
            brake_and_integrate(w, i, dt);
        }
        // Dragon `:1781-1785`: wander 0.5 * walkSpeed, reach 120, dt param.
        "Dragon" => {
            let speed = 0.5 * walk(w, i);
            wander_then_move(w, i, dt, speed, 120.0, false);
        }
        // Rat `:13975-13979`: wander 0.5 * walkSpeed, reach 7, fixed 1/60.
        "Rat" => {
            let speed = 0.5 * walk(w, i);
            wander_then_move(w, i, BUNDLE_DT, speed, 7.0, false);
        }
        // Ape `:17583-17587`: wander 0.6 * walkSpeed, reach 38, dt param.
        "Ape" => {
            let speed = 0.6 * walk(w, i);
            wander_then_move(w, i, dt, speed, 38.0, false);
        }
        // Snake `:20895-20902`: Idle + wander 0.6 * walkSpeed, reach 40, then O.
        "Snake" => {
            let speed = 0.6 * walk(w, i);
            wander_then_move(w, i, dt, speed, 40.0, true);
        }
        // Giant `:21624-21628`: wander walkSpeed * J (0.5), reach Q (45), 1/60.
        "Giant" => {
            let speed = walk(w, i) * 0.5;
            wander_then_move(w, i, BUNDLE_DT, speed, 45.0, false);
        }
        // Zombie `:15344-15353`: inline heading wander, no RNG.
        "Zombie" => {
            let walk_speed = walk(w, i);
            let phase =
                w.time * (0.35 + (0.618034 * i as f32).det_fmod(1.0) * 0.4) + 2.39996 * i as f32;
            let u = &mut w.units[i];
            u.wander += 1.2 * phase.det_sin() * dt;
            let a = u.wander;
            let speed = walk_speed * 0.3;
            let goal = Vec2 {
                x: a.det_cos() * speed,
                y: a.det_sin() * speed,
            };
            motion::apply(w, i, goal, dt);
            integrate(w, i, dt);
        }
        // Ant/SoldierAnt `:14805-14806`, Cavalry `:15722-15723`, Mage
        // `:19415-19416`, Archer `:22321-22322`, Ninja `:22969-22970`: Idle only.
        _ => brake_and_integrate(w, i, dt),
    }
    true
}

/// Shared ranged reload gate (`c3e6031.pretty.js:12940-12942`): an idle
/// ranged body below its magazine starts its block's reload timer.
pub(super) fn ranged_idle_reload(w: &mut World, i: usize) {
    if let Some(p) = UNIT_DEFS[w.units[i].def].projectile.as_ref()
        && w.units[i].ammo < p.magazine()
        && w.units[i].reload <= 0.0
    {
        w.units[i].reload = p.reload();
    }
}

/// Shared ranged brain's holds-ground fallthrough after `hold_alert` declines
/// (`c3e6031.pretty.js:12918-12942`): clear cover (not carried here), write
/// `Idle`, then run the magazine reload gate. The caller's Idle movement brakes.
pub(super) fn hold_fallthrough(w: &mut World, i: usize) {
    set_idle(w, i);
    ranged_idle_reload(w, i);
}

fn walk(w: &World, i: usize) -> f32 {
    UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(60.0)
}

fn wander_then_move(w: &mut World, i: usize, dt: f32, speed: f32, reach: f32, snake: bool) {
    match wander::wander(w, i, dt, speed, reach) {
        Some(goal) => {
            let goal = if snake {
                wander::snake_o(w, i, dt, goal)
            } else {
                goal
            };
            motion::apply(w, i, goal, dt);
        }
        None => {
            if snake {
                wander::snake_o(w, i, dt, Vec2 { x: 0.0, y: 0.0 });
            }
            brake(w, i, dt);
        }
    }
    integrate(w, i, dt);
}
