//! The particle pool: the only one whose entries move as well as age.

use super::Puff;
use super::kinds::Particle;
use super::pool::{GRAVITY, PARTICLES, Pool};

/// Live particles under gravity; the reference's ring holds 1024 slots.
pub struct Particles(Pool<Particle, PARTICLES>);

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}

impl Particles {
    pub fn new() -> Self {
        Self(Pool::new())
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len
    }

    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.0.iter()
    }

    pub fn step(&mut self, dt: f32) {
        self.0.step(
            dt,
            |p, dt| {
                p.age += dt;
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.vy += GRAVITY * dt;
            },
            |p| p.age >= p.ttl,
        );
    }

    /// Add a particle; refused at the cap.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(&mut self, x: f32, y: f32, vx: f32, vy: f32, size: f32, ttl: f32, kind: Puff) {
        let _ = self.0.push(Particle {
            x,
            y,
            vx,
            vy,
            age: 0.0,
            ttl,
            size,
            kind,
        });
    }
}
