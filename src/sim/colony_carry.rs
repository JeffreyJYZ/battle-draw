//! Corpse hauling: the extracted `V` walk and the `se` bank
//! (`module527.txt:263-266`, `480-519`; `c3e6031.pretty.js:4419-4428`).
//!
//! A colony that wants a body pours a `Carrying` ant aimed at it (`:4670-4677`).
//! That ant then walks to the corpse at `runSpeed`, slowing to `min(runSpeed,
//! 8 * gap)` once close (`module527.txt:504`, `:510`), and once every wanted
//! hauler is inside the 14 px gather ring and one of them is within
//! `0.5 * size + 6` the corpse is banked for `Yt.g * mass` food
//! (`c3e6031.pretty.js:4621-4628`).
//!
//! Split from `colony_forage.rs` so a food run and a body haul stay separate
//! paths: the first banks `0.3` on arrival at the hill, the second banks `3 * mass`
//! at the body itself.
//!
//! `Yt.g` is module 527's export `g` (`module527.txt:12-13`), which resolves to
//! `j = 3` (`:74`).

use super::colony::Colony;
use super::colony_consts::{
    CARRY_REACH, CORPSE_BURNED, CORPSE_FOOD, CORPSE_MASS_FALLBACK, CORPSE_PLAGUE, HAULER_RING,
};
use super::defs::UNIT_DEFS;
use super::motion;
use super::state;
use super::step_move;
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Step every corpse haul this colony has in flight: walk the ant to the body,
/// and bank it once the whole wanted crew has arrived. A haul whose ant or
/// body is gone is dropped.
pub(super) fn step(w: &mut World, colony: &mut Colony) {
    let mut done: Vec<(usize, usize)> = Vec::new();
    for k in 0..colony.hauls.len() {
        let (corpse, ant) = colony.hauls[k];
        if corpse >= w.units.len()
            || ant >= w.units.len()
            || !w.units[ant].alive
            || w.units[corpse].corpse.eaten
        {
            done.push((corpse, ant));
            continue;
        }
        let gap = dist(w.units[corpse].pos, w.units[ant].pos);
        let reach = 0.5 * w.units[corpse].radius + CARRY_REACH;
        // The extracted bank waits for the whole crew (`c3e6031.pretty.js:4621`):
        // `if (Ut[q] < h) continue;` skips the bank until every wanted hauler is
        // inside the 14 px gather ring, so the first arrival never banks alone.
        if gap <= reach && arrived(w, colony, corpse) >= wanted(w, corpse) {
            bank(w, colony, corpse, ant);
            // The extracted `V` returns false once the body is eaten, and the ant
            // goes back to `Home` (`module527.txt:265`, `:263-266`). Every other
            // hauler of the same body is finished too.
            w.units[ant].sub_state = state::ANT_HOME;
            w.units[ant].haul = None;
            done.push((corpse, ant));
            done.extend(colony.hauls.iter().copied().filter(|&(c, _)| c == corpse));
            continue;
        }
        haul(w, ant, corpse);
    }
    if !done.is_empty() {
        colony.hauls.retain(|pair| !done.contains(pair));
    }
}

/// Walk one ant toward its body, the extracted `V` (`module527.txt:480-519`):
/// `runSpeed` while far, `min(runSpeed, 8 * gap)` close in.
fn haul(w: &mut World, ant: usize, corpse: usize) {
    let from = w.units[ant].pos;
    let to = w.units[corpse].pos;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let gap = (dx * dx + dy * dy).sqrt().max(1e-6);
    let run = UNIT_DEFS[w.units[ant].def].run_speed.unwrap_or(100.0);
    let want = gap.min(run);
    let goal = Vec2 {
        x: dx / gap * want,
        y: dy / gap * want,
    };
    w.units[ant].facing = dy.det_atan2(dx);
    motion::apply(w, ant, goal, 1.0 / 60.0);
    step_move::integrate(w, ant, 1.0 / 60.0);
}

/// The extracted `se` bank (`c3e6031.pretty.js:4419-4428): one corpse is eaten,
/// its mass decides the food, and a burning body is worth half. It also carries
/// the two side effects the bundle writes here: a burning corpse kindles the
/// hauler (`B.m(t, n, W.a)`) and a sick one raises the colony's plague window to
/// [`CORPSE_PLAGUE`] (`col.plague[e] = 20`).
fn bank(w: &mut World, colony: &mut Colony, corpse: usize, ant: usize) {
    let u = &w.units[corpse];
    let mass = UNIT_DEFS
        .get(u.def)
        .and_then(|d| d.mass)
        .unwrap_or(CORPSE_MASS_FALLBACK);
    let burning = u.burning > 0.0;
    let sick = u.plague > 0.0;
    let worth = worth(mass, burning);
    colony.bank_corpse(mass, burning);
    // The bundle's fade reads `H = min(1, meat/(c*y^2))` (`c3:27633`), with `meat` falling as
    // haulers feed (`:13959`). Here the whole worth is banked in this one step, so the remaining
    // fraction is `1 - banked/worth`; the helper pins that law and its clamp.
    w.units[corpse].corpse.meat = remaining_meat(worth, worth);
    w.units[corpse].corpse.eaten = true;
    w.units[corpse].corpse.claimed_by = 0;
    // Every other ant hauling this body is done too: it no longer exists, so
    // no ant may still carry it (the extracted ghost is marked eaten at
    // `c3e6031.pretty.js:4425`, and the claim loop drops the rest).
    for &(c, a) in &colony.hauls {
        if c == corpse {
            w.units[a].haul = None;
            w.units[a].sub_state = state::ANT_HOME;
        }
    }
    if burning {
        super::fire::kindle(w, ant, super::fire::IGNITE_SECONDS);
    }
    if sick {
        colony.plague = CORPSE_PLAGUE;
    }
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    (a.x - b.x).det_hypot(a.y - b.y)
}

/// Haulers for one corpse that are inside the extracted 14 px gather ring, the
/// bundle's `Ut[q]` (`c3e6031.pretty.js:6761-6763`). A dead hauler is already
/// on its way out of `colony.hauls`, so it never counts as arrived.
fn arrived(w: &World, colony: &Colony, corpse: usize) -> u32 {
    let at = w.units[corpse].pos;
    colony
        .hauls
        .iter()
        .filter(|&&(c, a)| {
            c == corpse && w.units[a].alive && dist(w.units[a].pos, at) < HAULER_RING
        })
        .count() as u32
}

/// How many `Carrying` ants one corpse wants, the extracted `ae`
/// (`c3e6031.pretty.js:4414-4418`) read over its mass.
pub fn wanted(w: &World, corpse: usize) -> u32 {
    let mass = UNIT_DEFS
        .get(w.units[corpse].def)
        .and_then(|d| d.mass)
        .unwrap_or(CORPSE_MASS_FALLBACK);
    hauler_count(mass)
}

/// The food one corpse is worth, the extracted `Yt.g * mass * (burning ? 0.5 : 1)`
/// (`c3e6031.pretty.js:4424`).
pub fn worth(mass: f32, burning: bool) -> f32 {
    let scale = if burning { CORPSE_BURNED } else { 1.0 };
    CORPSE_FOOD * mass * scale
}

/// Remaining meat fraction after `banked` food out of a corpse worth `worth`
/// (`c3e6031.pretty.js:27633-27636`). The bundle counts meat units down from `c*y^2`; this port
/// banks food instead, so the fraction is `1 - banked/worth`, clamped to `0..1`. A full bank
/// gives `0`, a half bank `0.5`, and a zero worth (nothing to eat) leaves a fresh body at `1`.
pub fn remaining_meat(banked: f32, worth: f32) -> f32 {
    if worth <= 0.0 {
        1.0
    } else {
        (1.0 - banked / worth).clamp(0.0, 1.0)
    }
}

/// How many `Carrying` ants one corpse wants, the extracted `ae`
/// (`c3e6031.pretty.js:4414-4418`): a body under `0.7` mass takes one, anything
/// heavier takes `min(8, ceil(2 * sqrt(mass)))`, so a Giant's seven and a
/// Dragon's eight haul the same body in parallel.
pub fn hauler_count(mass: f32) -> u32 {
    if mass < 0.7 {
        1
    } else {
        (2.0 * mass.sqrt()).ceil().min(8.0) as u32
    }
}

#[cfg(test)]
#[path = "colony_carry_tests.rs"]
mod tests;
