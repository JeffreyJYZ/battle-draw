//! Unit storage, spatial grid, world clock.

use super::rng::Rng;
use super::terrain::Terrain;
use crate::types::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub team: u8,
    pub alive: bool,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: u32,
    pub team: u8,
    pub def: usize,
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub alive: bool,
    pub cooldown: f32,
    pub radius: f32,
    pub strength: f32,
    pub water_pace: f32,
    pub state: u8,
    pub sub_state: u8,
    pub timer: f32,
    /// Seconds in the current state. The extracted morale pass reads `stateTime`
    /// before rallying out of Flee (`c3e6031:6142`).
    pub state_time: f32,
    pub morale: f32,
    pub flash: f32,
    pub hit_at: f32,
    /// Seconds of the extracted `stun` timer; a stunned unit is not steered or
    /// allowed to attack (`c3e6031:6164`, `17106`).
    pub stun: f32,
    /// Seconds of infection left, `f32::INFINITY` while it never expires (the
    /// extracted `turnsWhenKilled` case, `c3e6031:11049`).
    pub infection: f32,
    /// Team the infection will raise the corpse for (`infectTeam`).
    pub infect_team: u8,
    /// Slime split generation, 0 for a whole slime (`c3e6031:19002`).
    pub split: u8,
    pub colony: i32,
    pub colony_state: u8,
}

impl Unit {
    pub fn hp_ratio(&self) -> f32 {
        if self.max_hp > 0.0 {
            self.hp / self.max_hp
        } else {
            0.0
        }
    }
}

pub struct World {
    pub units: Vec<Unit>,
    pub terrains: Vec<Terrain>,
    pub projectiles: Vec<Projectile>,
    pub grid: Vec<Vec<usize>>,
    pub grid_cell: f32,
    pub w: f32,
    pub h: f32,
    pub rng: Rng,
    pub tick: u64,
    pub time: f32,
    pub samples: Vec<(f32, u32, u32)>,
    pub sample_timer: f32,
    pub left_strength: f32,
    pub right_strength: f32,
    pub sounds: crate::audio::Events,
}

impl World {
    pub fn new(w: f32, h: f32, seed: u64) -> Self {
        Self {
            units: Vec::new(),
            terrains: Vec::new(),
            projectiles: Vec::new(),
            grid: Vec::new(),
            grid_cell: 64.0,
            w,
            h,
            rng: Rng::new(seed),
            tick: 0,
            time: 0.0,
            samples: Vec::new(),
            sample_timer: 0.0,
            left_strength: 0.0,
            right_strength: 0.0,
            sounds: crate::audio::Events::new(),
        }
    }

    pub fn rebuild_grid(&mut self) {
        let cols = (self.w / self.grid_cell).ceil() as usize + 1;
        let rows = (self.h / self.grid_cell).ceil() as usize + 1;
        let n = cols * rows;
        if self.grid.len() != n {
            self.grid = vec![Vec::new(); n];
        }
        for b in &mut self.grid {
            b.clear();
        }
        for (i, u) in self.units.iter().enumerate() {
            if !u.alive {
                continue;
            }
            let cx = (u.pos.x / self.grid_cell) as usize;
            let cy = (u.pos.y / self.grid_cell) as usize;
            let idx = cy.min(rows - 1) * cols + cx.min(cols - 1);
            self.grid[idx].push(i);
        }
    }

    pub fn team_centroid(&self, team: u8) -> Option<Vec2> {
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut n = 0u32;
        for u in &self.units {
            if u.alive && u.team == team {
                sx += u.pos.x;
                sy += u.pos.y;
                n += 1;
            }
        }
        if n == 0 {
            None
        } else {
            Some(Vec2 {
                x: sx / n as f32,
                y: sy / n as f32,
            })
        }
    }
}

/// Small constructor shared by sim internals and tests.
pub fn mk_unit(id: u32, team: u8, def: usize, pos: Vec2) -> Unit {
    let d = &super::defs::UNIT_DEFS[def];
    Unit {
        id,
        team,
        def,
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        facing: 0.0,
        hp: d.hp,
        max_hp: d.hp,
        alive: true,
        cooldown: 0.0,
        radius: d.radius,
        strength: d.strength.unwrap_or(1.0),
        water_pace: 1.0,
        state: super::state::IDLE,
        sub_state: 0,
        timer: 0.0,
        state_time: 0.0,
        morale: super::morale::for_unit(&d.name).baseline,
        flash: 1.0,
        hit_at: -1.0,
        stun: 0.0,
        infection: 0.0,
        infect_team: team,
        split: 0,
        colony: -1,
        colony_state: 0,
    }
}

/// A terrain entry, for tests and hazard wiring.
#[cfg(test)]
pub fn mk_terrain(kind: super::terrain::TerrainKind, pos: Vec2, radius: f32) -> Terrain {
    Terrain {
        kind,
        pos,
        radius,
        hp: super::terrain::max_hp(kind),
    }
}
