//! The per-window effect state: pools, previous-frame spots and the shake phase.

use super::{
    FLASH_TTL, PROJ_SLOTS, SHAKE_DECAY, SHAKE_EPSILON, SHAKE_RATE, TERRAIN_SLOTS, UNIT_SLOTS,
    particles::Particles, pool, pool::Pops, pool::Trails, spawn,
};
use crate::audio::Events;
use crate::sim::world::World;

/// A previous frame's spot, to find an edge.
#[derive(Clone, Copy)]
pub(crate) struct Spot {
    pub alive: bool,
    pub x: f32,
    pub y: f32,
    pub kind: u8,
}

impl Spot {
    pub(crate) const DEAD: Spot = Spot {
        alive: false,
        x: 0.0,
        y: 0.0,
        kind: 0,
    };
}

/// The presentation-side state one window owns.
pub struct Effects {
    pub particles: Particles,
    pub trails: Trails,
    pub marks: pool::Marks,
    pub pops: Pops,
    pub(crate) prev_proj: [Spot; PROJ_SLOTS],
    pub(crate) prev_terrain: [Spot; TERRAIN_SLOTS],
    pub(crate) seen_units: usize,
    /// Per-unit alive flag, for the death pop.
    pub(crate) was_alive: [bool; UNIT_SLOTS],
    /// Per-unit last health ratio, so a drop is the hit and the ring's magnitude its size.
    pub(crate) was_hp: [f32; UNIT_SLOTS],
    /// Ring cursor: how many events this module has already seen.
    pub(crate) seen_written: u64,
    /// Per-unit flash, `0..1`, decaying over [`super::FLASH_TTL`].
    pub(crate) flash: [f32; UNIT_SLOTS],
    /// Current shake amplitude in px, and its oscillation phase.
    pub shake: f32,
    shake_phase: f32,
    /// Last world time, so `dt` is real seconds rather than a frame count.
    last_time: Option<f32>,
    /// False until the first update has seeded the previous frame's spots.
    pub(crate) primed: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self::new()
    }
}

impl Effects {
    pub fn new() -> Self {
        Self {
            particles: Particles::new(),
            trails: Trails::new(),
            marks: pool::Marks::new(),
            pops: Pops::new(),
            prev_proj: [Spot::DEAD; PROJ_SLOTS],
            prev_terrain: [Spot::DEAD; TERRAIN_SLOTS],
            seen_units: 0,
            was_alive: [false; UNIT_SLOTS],
            was_hp: [1.0; UNIT_SLOTS],
            seen_written: 0,
            flash: [0.0; UNIT_SLOTS],
            shake: 0.0,
            shake_phase: 0.0,
            last_time: None,
            primed: false,
        }
    }

    /// The shake offset this frame draws the field at. Exactly `(0, 0)` at rest.
    pub fn shake_offset(&self) -> (f32, f32) {
        if self.shake <= SHAKE_EPSILON {
            return (0.0, 0.0);
        }
        let a = self.shake;
        (
            a * (self.shake_phase * 1.7).sin(),
            a * (self.shake_phase * 2.3).cos(),
        )
    }

    /// The flash a unit draws at, `0` when it was not just hit.
    pub fn flash_of(&self, i: usize) -> f32 {
        self.flash.get(i).copied().unwrap_or(0.0)
    }

    /// One frame, reading the world and its event ring directly: no intermediate vectors,
    /// so a frame allocates nothing.
    pub fn update(&mut self, world: &World, sounds: &Events) {
        let now = world.time;
        let dt = match self.last_time {
            Some(t) if now >= t => (now - t).min(0.25),
            _ => 0.0,
        };
        self.last_time = Some(now);

        self.particles.step(dt);
        self.trails.step(dt);
        self.marks.step(dt);
        self.pops.step(dt);
        self.shake_phase += SHAKE_RATE * dt;
        self.shake *= (-SHAKE_DECAY * dt).exp();
        if self.shake <= SHAKE_EPSILON {
            self.shake = 0.0;
        }
        for f in &mut self.flash {
            *f = (*f - dt / FLASH_TTL).max(0.0);
        }

        spawn::track_projectiles(self, world);
        spawn::track_terrain(self, world);
        // Baselines are recorded every frame; only an already-primed frame emits, so the
        // first frame after a reset never pops a unit or flashes one that was already hurt.
        let emit = self.primed;
        spawn::terrain_puffs(self, world, emit);
        spawn::deaths(self, world, emit);
        spawn::hits(self, world, sounds, emit);
        spawn::spawn_dust(self, world, emit);
        self.seen_written = sounds.written();
        self.primed = true;
    }

    /// Seed the previous frame's projectile spots.
    pub(crate) fn seed_proj(&mut self, world: &World) {
        for (i, s) in self.prev_proj.iter_mut().enumerate() {
            *s = match world.projectiles.iter().filter(|p| p.alive).nth(i) {
                Some(p) => Spot {
                    alive: true,
                    x: p.pos.x,
                    y: p.pos.y,
                    kind: if p.vel.x.abs() > p.vel.y.abs() { 0 } else { 1 },
                },
                None => Spot::DEAD,
            };
        }
    }

    /// Seed the previous frame's terrain spots.
    pub(crate) fn seed_terrain(&mut self, world: &World) {
        use crate::sim::terrain::TerrainKind;
        for (i, s) in self.prev_terrain.iter_mut().enumerate() {
            *s = match world.terrains.get(i) {
                Some(t) => Spot {
                    alive: true,
                    x: t.pos.x,
                    y: t.pos.y,
                    kind: match t.kind {
                        TerrainKind::Mines => 3,
                        TerrainKind::Barrel => 5,
                        TerrainKind::Water => 1,
                        TerrainKind::Ice => 2,
                        _ => 9,
                    },
                },
                None => Spot::DEAD,
            };
        }
    }
}
