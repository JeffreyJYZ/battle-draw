//! Per-brush wiring of the bundle's group-memory movement helper `m`
//! (`c3e6031.pretty.js:11849-11878`).
//!
//! `m` is not a global movement rule. Each brain calls it at its own no-target
//! branch with its own `contactMemory`, so a brush whose brain never calls it
//! must not change. [`super::cohort_intel::reaction_goal`] is the exact pure
//! reader; this module carries the measured per-brush table and the one bounded
//! hook the shared movement path uses for those brushes only.
//!
//! The Roman uses `y` (`:11893-11902`) instead, at `:5676` and `:5711`, and is
//! therefore not in this table.

use super::cohort_intel::reaction_goal;
use super::defs::UNIT_DEFS;
use super::motion;
use super::state;
use super::step_move::{integrate, step_speed};
use super::world::World;
use crate::types::Vec2;

#[path = "contact_false.rs"]
mod false_branch;
#[path = "contact_wander.rs"]
pub(crate) mod wander;

/// The `contactMemory` argument of every direct `m` call site, by production
/// brush name. Each entry is the literal at that call, not a unit default:
///
/// - Dragon 6 `:1781`, Flamethrower 4 `:4875`, Grenadier 4 `:5088`,
///   Rat 5 `:13975`, Ant 4 `:14805`, Zombie 6 `:15344`,
///   Cavalry 5 `:15722`, Ape 5 `:17583`, Mage 4 `:19415`,
///   Snake 5 `:20895`, Giant 6 `:21624`, Archer 4 `:22321`,
///   Ninja 4 `:22969`.
/// - Soldier 4 is the shared ranged brain `:12937`, reading the weapon block's
///   `contactMemory` (`:12348`); Sniper declares 4 too (`:20459`) but is
///   holds-ground, and its branch (`:12918-12936`) is `hold_alert`, not `m`.
/// - SoldierAnt shares the Ant brain (`module 527`, `C = {...R}` `:15012-15031`)
///   and reaches the same call with memory 4.
/// - Knight 5 (`:15988`) has no production brush in `unit-stats.json`.
const CONTACT_MEMORY: &[(&str, f32)] = &[
    ("Dragon", 6.0),
    ("Flamethrower", 4.0),
    ("Grenadier", 4.0),
    ("Rat", 5.0),
    ("Ant", 4.0),
    ("SoldierAnt", 4.0),
    ("Zombie", 6.0),
    ("Cavalry", 5.0),
    ("Ape", 5.0),
    ("Mage", 4.0),
    ("Snake", 5.0),
    ("Giant", 6.0),
    ("Archer", 4.0),
    ("Ninja", 4.0),
    ("Soldier", 4.0),
];

/// The brush's measured `contactMemory`, or `None` when its brain never calls
/// `m`.
pub fn memory(name: &str) -> Option<f32> {
    CONTACT_MEMORY
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, m)| *m)
}

/// True when this brush's brain reaches its `m` call in this world. Ant and
/// SoldierAnt call `m` only on the colony-invalid arm (`:14800-14806`); a
/// live colony runs its own brain branch instead. `hill_death::die` clears
/// every owned ant's `colony` to 0 (`:4547`, `:4552-4553`), so a positive
/// owner is the live-colony case here.
pub(super) fn reaches_m(w: &World, i: usize) -> bool {
    let name = &UNIT_DEFS[w.units[i].def].name;
    if matches!(name.as_str(), "Ant" | "SoldierAnt") {
        return w.units[i].colony <= 0;
    }
    true
}

/// `m`'s goal for this unit, at the call's own speed. `None` is the helper's
/// false return, including its strict 24 px refusal.
pub fn goal(w: &World, i: usize) -> Option<Vec2> {
    let def = &UNIT_DEFS[w.units[i].def];
    let memory = memory(&def.name)?;
    if !reaches_m(w, i) {
        return None;
    }
    // Snake's call passes `runSpeed` (`:20895`); every other site passes `walkSpeed`.
    let speed = if def.name == "Snake" {
        def.run_speed.unwrap_or_else(|| step_speed(&w.units[i]))
    } else {
        def.walk_speed.unwrap_or_else(|| step_speed(&w.units[i]))
    };
    reaction_goal(w, i, speed, memory)
}

/// Run the helper at a brush's no-target branch. On true it writes `Advance`
/// (`:11877`) and applies the goal; returns whether it took the body.
///
/// Snake's true branch is `Advance` plus `O(t,i,dt)` (`:20895-20896`), so its
/// goal and velocity go through the weave before the motion step.
pub fn apply(w: &mut World, i: usize, dt: f32) -> bool {
    let Some(goal) = goal(w, i) else {
        return false;
    };
    if w.units[i].state != state::ADVANCE {
        w.units[i].state = state::ADVANCE;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(state::ADVANCE, w.time);
    }
    let goal = if UNIT_DEFS[w.units[i].def].name == "Snake" {
        wander::snake_o(w, i, dt, goal)
    } else {
        goal
    };
    motion::apply(w, i, goal, dt);
    integrate(w, i, dt);
    true
}

/// Run the brush's false branch (Idle plus its own wander/reload gate). The
/// hook calls this only after `apply` declined and only for a targetless,
/// sighted body in Idle/Advance/Engage/Alert.
pub fn fallback(w: &mut World, i: usize, dt: f32) -> bool {
    false_branch::fallback(w, i, dt)
}

/// Shared ranged holds-ground fallthrough when `hold_alert` declines
/// (`c3e6031.pretty.js:12918-12942`): `O(t,i)` clear cover, `Idle` and the
/// `ammo < magazine && reload <= 0 -> reloadTime` gate. Normal Idle movement
/// then brakes and integrates without changing facing.
pub fn hold_fallthrough(w: &mut World, i: usize) {
    false_branch::hold_fallthrough(w, i);
}

#[cfg(test)]
#[path = "contact_reaction_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "contact_false_idle_tests.rs"]
mod false_idle_tests;

#[cfg(test)]
#[path = "contact_wander_tests.rs"]
mod wander_tests;

#[cfg(test)]
#[path = "contact_snake_tests.rs"]
mod snake_tests;
