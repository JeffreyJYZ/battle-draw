//! Colony behaviour, ported from SIM-EXTRACTION.md §3.
//!
//! Spawn rule as extracted:
//! ```text
//! spawn(colony, state):
//!   if state==Defending and soldiers>0: type=SoldierAnt; soldiers--
//!   else: if workers==0: return -1; type=Ant; workers--
//!   spawn at hill position; subState=state; timer=now+SPAWN_HOLD
//! ```

use super::defs::index_of;
use super::world::{Unit, World, mk_unit};
use crate::types::Vec2;

// The extracted colony state enum. Not every state is entered by this port.
#[allow(dead_code)]
pub const HOME: u8 = 0;
#[allow(dead_code)]
pub const DIGGING: u8 = 1;
pub const DEFENDING: u8 = 2;
pub const FORAGING: u8 = 3;
#[allow(dead_code)]
pub const RETURNING: u8 = 4;
#[allow(dead_code)]
pub const CARRYING: u8 = 5;

/// Extracted as `Yt.e`, the spawn timer; the number itself is not in the
/// extraction, so this is a reconstructed cadence.
pub const SPAWN_HOLD: f32 = 2.5;

/// Reconstructed worker cap per colony; extraction shows `u.aimY[e]` workers
/// (`ce`) but not the number.
pub const FORAGE_CAP: u32 = 3;

/// Reconstructed cap on live units per colony. The extraction tracks a spawn
/// counter (`Qt[e]++`) but not the ceiling.
pub const MAX_ALIVE: u32 = 12;

#[derive(Clone, Debug)]
pub struct Colony {
    pub team: u8,
    pub hill: Vec2,
    pub state: u8,
    pub workers: u32,
    pub soldiers: u32,
    pub spawning: i32,
    pub spawned: u32,
    pub next_spawn: f32,
}

impl Colony {
    pub fn new(team: u8, hill: Vec2) -> Self {
        Self {
            team,
            hill,
            state: DEFENDING,
            workers: 4,
            soldiers: 2,
            // Extracted: `col.spawning = e + 1` during a spawn; the slot id is
            // stable per colony here so spawned units can be counted.
            spawning: team as i32 + 1,
            spawned: 0,
            next_spawn: 0.0,
        }
    }

    /// Extracted spawn: `true` from Defending uses a soldier when one is left,
    /// otherwise a worker; `false` (not defending) is a worker only.
    pub fn pick(&mut self, defending: bool) -> Option<bool> {
        if defending && self.soldiers > 0 {
            self.soldiers -= 1;
            Some(true)
        } else if self.workers > 0 {
            self.workers -= 1;
            Some(false)
        } else {
            None
        }
    }
}

/// Try to spawn one ant at `colony.hill`. Returns the new unit index.
pub fn try_spawn(w: &mut World, colony: &mut Colony) -> Option<usize> {
    if w.time < colony.next_spawn {
        return None;
    }
    // Reconstructed cap: the extraction counts spawns (`Qt[e]++`) but names no
    // ceiling, so live units per colony are bounded here.
    let live = w
        .units
        .iter()
        .filter(|u| u.alive && u.colony == colony.spawning)
        .count();
    if live as u32 >= MAX_ALIVE {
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
    u.sub_state = colony.state;
    u.timer = w.time + SPAWN_HOLD;
    let idx = w.units.len();
    u.id = idx as u32;
    w.units.push(u);
    colony.spawned += 1;
    colony.next_spawn = w.time + SPAWN_HOLD;
    Some(idx)
}

/// One colony tick: keep the hill occupied while workers and soldiers remain.
pub fn tick(w: &mut World, colony: &mut Colony) {
    if colony.workers == 0 && colony.soldiers == 0 {
        return;
    }
    // The extracted colony has 6 states; Defending spawns while under threat.
    let enemy_near = w
        .team_centroid(if colony.team == 0 { 1 } else { 0 })
        .map(|c| (c.x - colony.hill.x).powi(2) + (c.y - colony.hill.y).powi(2) < 400.0 * 400.0)
        .unwrap_or(false);
    colony.state = if enemy_near { DEFENDING } else { FORAGING };
    try_spawn(w, colony);
}

/// True when a unit belongs to `colony` (match by spawn slot).
pub fn owns(u: &Unit, colony: &Colony) -> bool {
    u.colony == colony.spawning && u.team == colony.team
}
