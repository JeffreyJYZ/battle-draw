//! Ant behaviour: the extracted `onDamaged` retreat and the carry walk.
//!
//! Split from `colony.rs` so the hill's loop and one ant's reaction stay
//! separate responsibilities.

use super::colony::Colony;
use super::colony_consts::{DEFENDING, LIVE_CAP, SPAWN_HOLD};
use super::defs::index_of;
use super::state;
use super::world::{Unit, World, mk_unit};
use crate::types::Vec2;

/// True when a unit belongs to `colony` (match by spawn slot).
pub fn owns(u: &Unit, colony: &Colony) -> bool {
    u.colony == colony.spawning && u.team == colony.team
}

/// Try to spawn one ant at `colony.hill`. Returns the new unit index.
pub fn try_spawn(w: &mut World, colony: &mut Colony) -> Option<usize> {
    if w.time < colony.next_spawn {
        return None;
    }
    // Extracted live cap `Qt[e] < 15` (`c3e6031.pretty.js:4664`, `:4675`).
    let live = w
        .units
        .iter()
        .filter(|u| u.alive && u.colony == colony.spawning)
        .count();
    if live as u32 >= LIVE_CAP {
        return None;
    }
    let defending = colony.state == DEFENDING;
    let soldier = colony.pick(defending)?;
    let def = if soldier {
        index_of("SoldierAnt")
    } else {
        index_of("Ant")
    };
    let mut u = mk_unit(0, colony.team, def, colony.hill);
    // Extracted: spawned with a heading away from the hill toward the enemy.
    let enemy = if colony.team == 0 { 1 } else { 0 };
    let aim = w.team_centroid(enemy).unwrap_or(Vec2 {
        x: colony.hill.x + 100.0,
        y: colony.hill.y,
    });
    u.facing = (aim.y - colony.hill.y).atan2(aim.x - colony.hill.x);
    u.vel = Vec2 {
        x: 40.0 * u.facing.cos(),
        y: 40.0 * u.facing.sin(),
    };
    u.colony = colony.spawning;
    u.colony_state = colony.state;
    u.sub_state = state::ANT_HOME;
    u.timer = w.time + SPAWN_HOLD;
    // Extracted: a spawned ant joins the colony's cohort (`module527.txt:133-135`
    // sets `u.colony`, and the spawn's group id is that slot).
    u.cohort = colony.cohort;
    let cohort = colony.cohort;
    let faction = u.team;
    let idx = w.units.len();
    u.id = idx as u32;
    w.units.push(u);
    if cohort >= 0 {
        w.join_cohort(cohort, faction);
    }
    colony.spawned += 1;
    colony.next_spawn = w.time + SPAWN_HOLD;
    Some(idx)
}

/// Extracted ant `onDamaged` retreat trigger (`c3e6031.pretty.js:23353-23356`):
/// when an ant in the mid-strike sub-state takes a blow of at least
/// `0.3 * maxHp`, it drops to the retreat sub-state, clears its victim and goes
/// Idle for `2.5` s (the `L` routine, `23441-23448`).
///
/// Returns true when the retreat was entered.
pub fn retreat_on_damage(w: &mut World, i: usize, damage: f32) -> bool {
    let u = &mut w.units[i];
    if u.sub_state != state::CARRY_HOLD {
        return false;
    }
    if damage < state::RETREAT_DAMAGE_FRACTION * u.max_hp {
        return false;
    }
    // `L`: retreat to Home and go Idle for 2.5 s.
    u.sub_state = state::ANT_HOME;
    u.timer = w.time + state::RETREAT_HOLD;
    u.state = state::IDLE;
    true
}

/// Drive one ant's colony sub-state from its `colony_state`, the way the
/// extracted brain's Carrying branch does (`module527.txt:263-266`): a unit in
/// `Carrying` walks to its hill and, on arrival, returns to `Home`.
pub fn step_carry(w: &mut World, i: usize, hill: Vec2) {
    let u = &mut w.units[i];
    if u.sub_state != state::ANT_CARRYING {
        return;
    }
    let dx = hill.x - u.pos.x;
    let dy = hill.y - u.pos.y;
    if (dx * dx + dy * dy).sqrt() > u.radius + 8.0 {
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        u.vel.x = dx / len * 60.0;
        u.vel.y = dy / len * 60.0;
    } else {
        u.sub_state = state::ANT_HOME;
    }
}
