//! The digging ant: the colony's Digging trigger (`c3e6031.pretty.js:4678-4686`),
//! the `he` aim helper (`:4743-4753`) and the Digging brain arm
//! (`module527.txt:303-330`).
//!
//! A digger walks to a point just outside the mound, faces it and strikes,
//! feeding `col.dug` two points a second. The hill's size is floored by
//! `sqrt(dug / 16)` (`:4569-4570`), so digging is the only source of growth.

use super::ant;
use super::colony::Colony;
use super::colony_consts::{DIG_REARM, DIG_TIMER, DIGGER_CAP, DUG_PER_TICK, digger_target};
use super::defs_table::HILL_RADIUS;
use super::dust::DustKind;
use super::hill::{ANTS_PER_SIZE, MAX_SIZE};
use super::motion;
use super::state;
use super::step_move;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted `r > 4` (`module527.txt:307`): a digger that is not engaged yet
/// advances while farther than this from its aim point.
pub const DIG_RANGE: f32 = 4.0;
/// Extracted `r > 10` once engaged (`module527.txt:307`): an engaged digger
/// only drops back to Advance beyond this.
pub const DIG_ENGAGE_RANGE: f32 = 10.0;
/// Extracted `r > 2` (`module527.txt:311`): inside this the digger stops
/// steering and only keeps striking.
pub const DIG_GOAL_MIN: f32 = 2.0;
/// Extracted `0.45 * rng.range(0.8, 1.25)` (`module527.txt:319`).
pub const DIG_COOLDOWN: f32 = 0.45;
/// Extracted `rng.next() < 0.3` (`module527.txt:320`).
pub const DIG_DUST_CHANCE: f32 = 0.3;
/// Extracted puff offset, `x + 6 * cos(face)` (`module527.txt:322-323`).
pub const DIG_DUST_AT: f32 = 6.0;
/// Extracted puff size (`module527.txt:325`).
pub const DIG_DUST_SIZE: f32 = 0.25;
/// Extracted hill radius per size point, `Yt.n = (G + B * size) * l.o` with
/// `G = 7`, `B = 5` (`module527.txt:399-404`); `l.o` is 1, the same scale that
/// makes the hill's definition radius [`HILL_RADIUS`].
pub const HILL_RADIUS_PER_SIZE: f32 = 5.0;
/// Extracted aim offset, `n + 4 + 6 * rng.next()` (`:4748`).
pub const DIG_AIM_INSET: f32 = 4.0;
pub const DIG_AIM_SPAN: f32 = 6.0;
/// Extracted vertical squash of the aim point, `... * 0.7` (`:4751`).
pub const DIG_AIM_SQUASH: f32 = 0.7;

/// Ants of this colony in the `Digging` sub-state, the extracted `Zt[e]`
/// (`c3e6031.pretty.js:6749`).
pub fn diggers(w: &World, colony: &Colony) -> u32 {
    w.units
        .iter()
        .filter(|u| u.alive && ant::owns(u, colony) && u.sub_state == state::ANT_DIGGING)
        .count() as u32
}

/// Extracted growth term `h = min(Yt.j, (c + Qt) / 8)` (`:4568`), with `c` the
/// pre-hatch indoor count and `Qt` the live ants.
pub fn growth(indoors: u32, live: u32) -> f32 {
    (((indoors + live) as f32) / ANTS_PER_SIZE).min(MAX_SIZE)
}

/// The extracted Digging pour (`c3e6031.pretty.js:4678-4686`):
///
/// ```text
/// k = h > size + 0.01;  A = min(15, 2 + floor(c / 3))
/// if (k && Zt < 3 && Qt < A) {
///   i = le(t, e, Digging, rng.int(aimY[hill]));  i >= 0 && he(t, i, e)
///   col.nextOut = time + 0.6 * rng.range(0.6, 1.4)
/// }
/// ```
///
/// Returns true when the pour arm ran, so the caller stops before the forage arm.
pub fn pour(w: &mut World, colony: &mut Colony, indoors: u32) -> bool {
    let Some(hill) = colony.hill_unit else {
        return false;
    };
    let Some(body) = w.units.get(hill) else {
        return false;
    };
    let size = body.aim.x;
    let entrances = body.aim.y.max(1.0);
    let live = ant::live_ants(w, colony);
    let h = growth(indoors, live);
    if h <= size + 0.01 || diggers(w, colony) >= DIGGER_CAP || live >= digger_target(indoors) {
        return false;
    }
    // `t.rng.int(u.aimY[n])` (`:4681`) is `(next() * n) | 0`. The entrance index
    // only picks a spawn hole in `le`, a position this port does not model (every
    // pour spawns at the hill centre), but the draw still happens first in the
    // stream, so it is taken here to keep every later draw aligned.
    let _entrance = (w.rng.next_f32() * entrances) as i32;
    let Some(soldier) = colony.pick(false) else {
        return false;
    };
    let Some(i) = ant::spawn_ant(w, colony, soldier, state::ANT_DIGGING) else {
        colony.absorb(soldier);
        return true;
    };
    // `he` (`:4743-4753`): the aim ring around the hill, flattened, and the
    // work timer. `Yt.n(size)` is the hill radius, `7 + 5 * size` here.
    let ring = HILL_RADIUS + HILL_RADIUS_PER_SIZE * size;
    let a = w.rng.next_f32() * std::f32::consts::TAU;
    let o = ring + DIG_AIM_INSET + DIG_AIM_SPAN * w.rng.next_f32();
    let u = &mut w.units[i];
    u.aim = Vec2 {
        x: colony.hill.x + a.det_cos() * o,
        y: colony.hill.y + a.det_sin() * o * DIG_AIM_SQUASH,
    };
    u.forage_timer = w.time + DIG_TIMER * w.rng.range(0.6, 1.4);
    // `:4684`: re-armed whatever the spawn returned.
    colony.next_spawn = w.time + DIG_REARM * w.rng.range(0.6, 1.4);
    true
}

/// The extracted Digging brain arm (`module527.txt:303-330`), run only while
/// `time < timer`. Returns true while the digger still owns its tick; on timer
/// expiry it drops to `Home` and returns false so the caller walks it home the
/// same tick, the bundle's fallthrough at `:331-354`.
pub fn step(w: &mut World, i: usize, hill: Vec2, dug: &mut f32, dt: f32) -> bool {
    if w.time >= w.units[i].forage_timer {
        w.units[i].sub_state = state::ANT_HOME;
        return false;
    }
    let (ex, ey) = (
        w.units[i].aim.x - w.units[i].pos.x,
        w.units[i].aim.y - w.units[i].pos.y,
    );
    let dist = ex.det_hypot(ey);
    let reach = if w.units[i].state == state::ENGAGE {
        DIG_ENGAGE_RANGE
    } else {
        DIG_RANGE
    };
    let speed = super::colony_forage::base_walk_speed(&w.units[i]);
    if dist > reach {
        // `v.a.Advance` and `f.c(aim, walkSpeed, true)` (`:308-309`).
        w.units[i].state = state::ADVANCE;
        let len = dist.max(1e-6);
        motion::apply(
            w,
            i,
            Vec2 {
                x: ex / len * speed,
                y: ey / len * speed,
            },
            dt,
        );
        step_move::integrate(w, i, dt);
        return true;
    }
    // `v.a.Engage` (`:310`): close in by `min(walkSpeed, 3 * r)`, face the hill,
    // and strike it.
    w.units[i].state = state::ENGAGE;
    let goal = if dist > DIG_GOAL_MIN {
        let k = speed.min(3.0 * dist);
        Vec2 {
            x: ex / dist * k,
            y: ey / dist * k,
        }
    } else {
        Vec2 { x: 0.0, y: 0.0 }
    };
    motion::apply(w, i, goal, dt);
    w.units[i].facing = (hill.y - w.units[i].pos.y).det_atan2(hill.x - w.units[i].pos.x);
    *dug += DUG_PER_TICK;
    // `u.cooldown[i] <= 0` (`:317-328`): the strike pose, its cooldown and the
    // 30% dust puff. The two draws happen in that order whether or not the puff
    // lands.
    if w.units[i].cooldown <= 0.0 {
        let cooldown = DIG_COOLDOWN * w.rng.range(0.8, 1.25);
        let roll = w.rng.next_f32();
        w.units[i].stance.attack = 1.0;
        w.units[i].cooldown = cooldown;
        if roll < DIG_DUST_CHANCE {
            let face = w.units[i].facing;
            let (x, y) = (
                w.units[i].pos.x + DIG_DUST_AT * face.det_cos(),
                w.units[i].pos.y + DIG_DUST_AT * face.det_sin(),
            );
            w.dust.add(
                x,
                y,
                face + std::f32::consts::PI,
                DIG_DUST_SIZE,
                DustKind::Dust,
            );
        }
    }
    step_move::integrate(w, i, dt);
    true
}

#[cfg(test)]
#[path = "colony_dig_brain_tests.rs"]
mod brain_tests;
#[cfg(test)]
#[path = "colony_dig_tests.rs"]
mod tests;
