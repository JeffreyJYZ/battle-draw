//! The per-window effect state: pools and previous-frame spots.

use super::{FLASH_TTL, TERRAIN_SLOTS, UNIT_SLOTS, particles::Particles, pool::Pops, spawn};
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
    pub pops: Pops,
    pub(crate) prev_terrain: [Spot; TERRAIN_SLOTS],
    /// Per-unit alive flag, for the death ghost.
    pub(crate) was_alive: [bool; UNIT_SLOTS],
    /// Per-unit last health ratio, so a drop is the hit and the ring's magnitude its size.
    pub(crate) was_hp: [f32; UNIT_SLOTS],
    /// Ring cursor: how many events this module has already seen.
    pub(crate) seen_written: u64,
    /// The sim's dust ring cursor, kept the same way.
    pub(crate) seen_dust: u64,
    /// Kind-3 blast requests copied out of the sim's ring, the bundle's `t.blasts`.
    pub(crate) rings: crate::sim::blast_ring::Blasts,
    pub hats: crate::sim::hat_pool::HatPool,
    pub peels: crate::sim::peel_pool::PeelPool,
    /// The blast ring cursor, kept like the event ring's.
    pub(crate) seen_blasts: u64,
    /// Per-unit flash, `0..1`, decaying over [`super::FLASH_TTL`].
    pub(crate) flash: [f32; UNIT_SLOTS],
    /// Per-unit whole-body squash from the Slime's hop, `gt` (`:24102-24108`): 1 at rest.
    pub(crate) squash: [f32; UNIT_SLOTS],
    /// Last world time, so `dt` is real seconds rather than a frame count.
    last_time: Option<f32>,
    /// World time this frame, for the ghost hem's phase (`u_time` in the shader, `:22209`).
    pub(crate) now: f32,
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
            pops: Pops::new(),
            prev_terrain: [Spot::DEAD; TERRAIN_SLOTS],
            was_alive: [false; UNIT_SLOTS],
            was_hp: [1.0; UNIT_SLOTS],
            seen_written: 0,
            seen_dust: 0,
            rings: crate::sim::blast_ring::Blasts::new(),
            hats: crate::sim::hat_pool::HatPool::new(),
            peels: crate::sim::peel_pool::PeelPool::new(),
            seen_blasts: 0,
            flash: [0.0; UNIT_SLOTS],
            squash: [1.0; UNIT_SLOTS],
            last_time: None,
            now: 0.0,
            primed: false,
        }
    }

    /// The flash a unit draws at, `0` when it was not just hit.
    pub fn flash_of(&self, i: usize) -> f32 {
        self.flash.get(i).copied().unwrap_or(0.0)
    }

    /// The whole-body squash a unit draws at, `1` at rest.
    pub fn squash_of(&self, i: usize) -> f32 {
        self.squash.get(i).copied().unwrap_or(1.0)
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
        self.now = now;

        self.particles.step(dt);
        self.pops.step(dt);
        for f in &mut self.flash {
            *f = (*f - dt / FLASH_TTL).max(0.0);
        }

        spawn::track_projectiles(self, world, dt);
        spawn::track_terrain(self, world);
        // Baselines are recorded every frame; only an already-primed frame emits, so the
        // first frame after a reset never pops a unit or flashes one that was already hurt.
        let emit = self.primed;
        spawn::terrain_puffs(self, world, emit);
        spawn::deaths(self, world, emit);
        // A corpse's meat falls as haulers feed; the falling body paints with the current
        // fraction (`c3e6031.pretty.js:27633-27636`), not the one it died with.
        for pop in self.pops.iter_mut() {
            if let Some(i) = pop.corpse
                && let Some(u) = world.units.get(i)
            {
                pop.meat = u.corpse.meat_fraction();
            }
        }
        spawn::hits(self, world, sounds, emit);
        super::dust::from_sim(self, world, emit);
        spawn::blasts(self, world, emit);
        super::squash::update(self, world);
        self.seen_written = sounds.written();
        self.hats = world.hats.clone();
        self.peels = world.peels.clone();
        self.primed = true;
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
