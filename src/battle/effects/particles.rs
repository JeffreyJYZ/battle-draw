//! The particle pool: entries that only age, because the bundle stores no velocity.

use super::Puff;
use super::kinds::Particle;
use super::pool::{PARTICLES, Pool};

/// Live puffs.
///
/// Extracted: one 1024-slot ring holds every kind (`c3e6031.pretty.js:11649`, `:11764-11785`),
/// and an entry carries an anchor, an angle and a size rather than a velocity
/// (`:11787-11800`); the draw pass recomputes every position from age (`:27010-27026`).
pub struct Particles {
    pool: Pool<Particle, PARTICLES>,
    seed: u32,
}

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}

impl Particles {
    pub fn new() -> Self {
        Self {
            pool: Pool::new(),
            seed: 0,
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.pool.len
    }

    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.pool.iter()
    }

    /// Age every entry; nothing moves, because the bundle derives position from age.
    pub fn step(&mut self, dt: f32) {
        self.pool.step(dt, |p, dt| p.age += dt, |p| p.age >= p.ttl);
    }

    /// Add one entry: an anchor, the direction its sub-puffs fan along, and its size.
    pub fn spawn(&mut self, x: f32, y: f32, angle: f32, size: f32, kind: Puff) {
        let seed = self.seed;
        self.seed = self.seed.wrapping_add(1);
        let _ = self.pool.push(Particle {
            x,
            y,
            angle,
            size,
            age: 0.0,
            ttl: kind.life(),
            kind,
            seed,
        });
    }
}
