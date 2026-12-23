//! The ant hill as a real unit, the extracted `Yt.c` block (`module527.txt:407-467`).
//!
//! The bundle does **not** keep the hill as a colony coordinate. It spawns a body
//! (`c3e6031.pretty.js:4501`, `t.spawnUnit(Y.e.AntHill, ...)`), stores its index
//! as `col.hill[e]` (`:4505`) and from then on finds it **by unit type**: the
//! colony count skips it (`:6740`, `u.type[i] === Y.e.AntHill`), the arrow hit
//! test special-cases it (`:3871`), and colony death reads its HP
//! (`:4562`, `u.hp[n] <= 0`). So the hill is shootable, burnable scenery that
//! carries the colony's life, never a marker beside it.
//!
//! This module owns the body, the damage watch and the death. Handling fire for
//! every body is [`super::fire`], and the pour loop that stops on death is
//! [`super::colony::tick`].
//!
//! The hill is `prop: true` (`:413`), so it is never steered, never acquires a
//! target and never counts toward a side's living strength.

use super::colony::Colony;
use super::colony_consts::DUG_PER_SIZE;
use super::defs::{HILL, index_of};
use super::state;
use super::world::{Unit, UnitKind, World, mk_unit};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted alarm hold `N = 5` (`module527.txt:375`, read by the hill's
/// `onDamaged` at `:449` and by the HP watch at `c3e6031.pretty.js:4641`).
pub const ALARM_ON_DAMAGE: f32 = 5.0;

/// Extracted colony size cap `Yt.j = 3` (`module527.txt:74`): the mound's size
/// tops out at 3, so `aim.x/3` (`c3e6031.pretty.js:26339`) is a 0..1 fraction.
pub const MAX_SIZE: f32 = 3.0;
/// Extracted entrance cap, `Math.min(4, 1 + floor(size))` (`:4578`): a full
/// colony's hill has four holes round it.
pub const MAX_ENTRANCES: f32 = 4.0;
/// Extracted ants per size point, `l / 8` (`:4568`): colony size grows one step
/// per eight ants indoors plus poured.
pub const ANTS_PER_SIZE: f32 = 8.0;

/// The extracted hill definition index, resolved once.
pub fn hill_def() -> usize {
    index_of(HILL)
}

/// True when `u` is an ant hill body (`Y.e.AntHill`).
pub fn is_hill(u: &Unit) -> bool {
    u.kind == UnitKind::AntHill
}

/// Spawn one hill at `pos` for `team`, the extracted
/// `t.spawnUnit(Y.e.AntHill, x, y, -1, 0, col.team[e])` (`c3e6031.pretty.js:4501`).
///
/// `slot` is the extracted `u.colony[r] = e + 1` owner stamp (`:4503`), the same
/// value a poured ant carries. `aim` carries the extracted `aimX`/`aimY` pair
/// (`module527.txt:435-436`): the colony size and its pour width, held as
/// `(0, 1)` at birth exactly as `init` writes it.
pub fn spawn_hill(w: &mut World, pos: Vec2, team: u8, slot: i32) -> usize {
    let mut u = mk_unit(0, team, hill_def(), pos);
    u.kind = UnitKind::AntHill;
    u.colony = slot;
    u.state = state::IDLE;
    u.sub_state = state::ANT_HOME;
    u.aim = Vec2 { x: 0.0, y: 1.0 };
    // `init` also rolls a small wander (`:437`, `0.3 * rng.signed()`), kept on
    // `forage_timer` because a prop has no colony deadline of its own. It is
    // derived from the body's own id rather than drawn from the shared stream:
    // a cosmetic roll must not shift the rng every other system reads, or the
    // same seed would replay a different battle once a hill exists.
    u.forage_timer = 0.3 * (2.0 * super::stance::hash01(w.units.len(), 0) - 1.0);
    // A prop has no perception: it never scans for a target.
    u.next_think = u64::MAX;
    u.cohort = -1;
    u.id = w.units.len() as u32;
    let i = w.units.len();
    w.units.push(u);
    i
}

/// The extracted hill tick.
///
/// The HP delta re-arms the alarm (`c3e6031.pretty.js:4639-4641`), and an HP of
/// zero kills the colony (`:4562`, `:4524-4561`). Fire itself is applied by
/// [`super::fire::tick`], which runs earlier in the same tick, so a hill that
/// burned down last tick is caught here.
pub fn tick(w: &mut World, colony: &mut Colony) {
    if !colony.alive {
        return;
    }
    let Some(i) = colony.hill_unit else { return };
    if i >= w.units.len() || !is_hill(&w.units[i]) {
        return;
    }
    if w.units[i].hp <= 0.0 || !w.units[i].alive {
        w.units[i].hp = 0.0;
        w.units[i].alive = false;
        die(w, colony);
        return;
    }
    // The extracted `onDamaged` hook (`module527.txt:445-452`): the blow's
    // attacker becomes the colony's remembered foe. `damage::apply` stamps it
    // on the body, and this tick consumes it once.
    let attacker = w.units[i].last_attacker;
    if attacker >= 0 {
        w.units[i].last_attacker = -1;
        on_damaged(w, colony, attacker);
    }
    grow(w, i, colony);
    let hp = w.units[i].hp;
    colony.watch_hill_hp(hp, w.time);
}

/// Extracted colony-size update (`c3e6031.pretty.js:4566-4578`): the hill's
/// `aimX` is the colony's size and `aimY` its entrance count.
///
/// `l = c + Qt`, `h = min(Yt.j, l / 8)`, `d = sqrt(dug / 16)` and
/// `size = max(size, min(h, d))`: ants raise `h`, but only excavation raises the
/// floor `d`, so a colony that never digs never grows. The size never shrinks,
/// exactly as the bundle's `max(col.size, ...)`.
fn grow(w: &mut World, hill: usize, colony: &Colony) {
    let ants = colony.workers + colony.soldiers + super::ant::live_ants(w, colony);
    let h = (ants as f32 / ANTS_PER_SIZE).min(MAX_SIZE);
    let d = (colony.dug / DUG_PER_SIZE).sqrt();
    let size = w.units[hill].aim.x.max(h.min(d));
    if size != w.units[hill].aim.x {
        let u = &mut w.units[hill];
        u.aim.x = size;
        u.aim.y = (1.0 + size.floor()).min(MAX_ENTRANCES);
    }
}

/// Extracted `onDamaged` for the hill (`module527.txt:445-452`): any damage
/// re-arms the colony alarm, and a known attacker becomes its remembered foe.
/// The port also catches this through the per-tick HP delta, which is the
/// bundle's own mechanism (`c3e6031.pretty.js:4641`); this entry point exists for
/// a caller that already knows the attacker.
pub fn on_damaged(w: &World, colony: &mut Colony, attacker: i32) {
    if !colony.alive {
        return;
    }
    colony.alarm_until = w.time + ALARM_ON_DAMAGE;
    if let Ok(a) = usize::try_from(attacker)
        && let Some(u) = w.units.get(a)
    {
        colony.foe = Some(a);
        colony.foe_gen = u.generation;
    }
}

/// How far a remembered foe may stray from the hill before the colony forgets
/// it, the extracted `dist > 450` drop (`module527.txt:181`).
pub const FOE_FORGET: f32 = 450.0;

/// The extracted foe validation (`module527.txt:177-182`): a remembered foe is
/// still current, alive, and within [`FOE_FORGET`] of the hill, else `None`.
pub fn foe_target(w: &World, colony: &Colony) -> Option<usize> {
    let f = colony.foe?;
    let u = w.units.get(f)?;
    if !u.alive || u.hp <= 0.0 || u.generation != colony.foe_gen {
        return None;
    }
    let d = (u.pos.x - colony.hill.x).det_hypot(u.pos.y - colony.hill.y);
    (d <= FOE_FORGET).then_some(f)
}

/// Extracted colony death lives in [`super::hill_death`] so the living hill and
/// its death stay separate files.
pub use super::hill_death::die;

#[cfg(test)]
#[path = "hill_tests.rs"]
mod tests;
