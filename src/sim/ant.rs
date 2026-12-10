//! Ant behaviour: the extracted `onDamaged` retreat, the carry walk, and the
//! spawn that every colony pour goes through.
//!
//! Split from `colony.rs` so the hill's loop and one ant's reaction stay
//! separate responsibilities.

use super::colony::Colony;
use super::colony_consts::{DEFENDING, LIVE_CAP, SPAWN_HOLD};
use super::defs::index_of;
use super::state;
use super::world::{Unit, World, mk_unit};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// True when a unit belongs to `colony` (match by spawn slot). A hill body
/// carries the same owner stamp as its ants (`c3e6031.pretty.js:4503`) but is
/// scenery, so it is never one of them: the bundle skips `AntHill` in every
/// colony count (`:6740`).
pub fn owns(u: &Unit, colony: &Colony) -> bool {
    u.colony == colony.spawning && u.team == colony.team && !u.is_prop()
}

/// Spawn one ant at `colony.hill` in `sub_state`, headed away from the hill.
/// The caller has already spent the worker or soldier from the reserve.
///
/// A dead slot this colony owns is reused, the extracted `alloc` free-list
/// (`c3e6031.pretty.js:6907`, `:2808`): an absorbed ant's index comes straight
/// back into service, so the world's unit list stays bounded however long the
/// colony forages. A slot reused inside the same tick reads alive again by the
/// next frame, so an absorb never shows up as a corpse.
pub fn spawn_ant(
    w: &mut World,
    colony: &mut Colony,
    soldier: bool,
    sub_state: u8,
) -> Option<usize> {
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
    u.facing = (aim.y - colony.hill.y).det_atan2(aim.x - colony.hill.x);
    u.vel = Vec2 {
        x: 40.0 * u.facing.det_cos(),
        y: 40.0 * u.facing.det_sin(),
    };
    // The extracted pour stamps the sub-state it spawned for (`:4732`); a
    // spawned ant is never a bare Home.
    u.sub_state = sub_state;
    u.timer = w.time + SPAWN_HOLD;
    // Extracted: a spawned ant joins the colony's cohort (`module527.txt:133-135`
    // sets `u.colony`, and the spawn's group id is that slot).
    u.cohort = colony.cohort;
    u.colony = colony.spawning;
    u.colony_state = colony.state;
    let cohort = colony.cohort;
    let faction = u.team;
    let slot = w.units.iter().position(|o| {
        // The extracted free list (`:6907`) is one shared pool, not one per
        // colony: a body whose corpse has already been eaten is free for anyone,
        // while a body still waiting to be eaten is not.
        let recyclable = o.colony == colony.spawning || o.corpse.eaten || o.corpse.gone;
        !o.alive && !o.is_prop() && recyclable && o.corpse.claimed_by == 0
    });
    let idx = match slot {
        Some(i) => {
            u.id = w.units[i].id;
            // The slot is reused, so the bundle's generation moves on: two ants
            // in one slot are one brush but two killers (`c3e6031:14314`).
            u.generation = w.units[i].generation.wrapping_add(1);
            w.units[i] = u;
            i
        }
        None => {
            let i = w.units.len();
            u.id = i as u32;
            w.units.push(u);
            i
        }
    };
    if cohort >= 0 {
        w.join_cohort(cohort, faction);
    }
    colony.spawned += 1;
    // Extracted pour infection (`c3e6031.pretty.js:4739`): while the colony's
    // plague window runs, a fresh ant catches it on a 50% roll.
    if colony.plague > 0.0 && w.rng.next_f32() < 0.5 {
        super::plague::infect(w, idx);
    }
    Some(idx)
}

/// Try to spawn one defender at `colony.hill`. Returns the new unit index.
pub fn try_spawn(w: &mut World, colony: &mut Colony) -> Option<usize> {
    if w.time < colony.next_spawn {
        return None;
    }
    // Extracted live cap `Qt[e] < 15` (`c3e6031.pretty.js:4664`, `:4675`).
    if live_ants(w, colony) >= LIVE_CAP {
        return None;
    }
    let defending = colony.state == DEFENDING;
    let soldier = colony.pick(defending)?;
    let sub_state = if defending {
        state::ANT_DEFENDING
    } else {
        state::ANT_FORAGING
    };
    let idx = spawn_ant(w, colony, soldier, sub_state)?;
    colony.next_spawn = w.time + SPAWN_HOLD;
    Some(idx)
}

/// Live ants this colony has in the field, the extracted `Qt[e]`.
pub fn live_ants(w: &World, colony: &Colony) -> u32 {
    w.units
        .iter()
        .filter(|u| u.alive && u.colony == colony.spawning && !u.is_prop())
        .count() as u32
}

/// Ants out foraging or returning, the extracted `Vt[e]` (`:6748`, `:4687`).
pub fn out_foraging(w: &World, colony: &Colony) -> u32 {
    w.units
        .iter()
        .filter(|u| {
            u.alive
                && u.colony == colony.spawning
                && !u.is_prop()
                && matches!(u.sub_state, state::ANT_FORAGING | state::ANT_RETURNING)
        })
        .count() as u32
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
