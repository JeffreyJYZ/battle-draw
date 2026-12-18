//! Flying hat pool: the bundle's `t.hats` (`c3e6031.pretty.js:2556-2609`).
//!
//! Capacity 256 ring (`head`/`count`/`slot`, oldest-first). Motion is analytic
//! in the draw pass; the pool stores only spawn records.

pub const CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub size: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub spin: f32,
    pub shape: u32,
    pub color: (f32, f32, f32),
    pub time: f32,
}

#[derive(Clone)]
pub struct HatPool {
    slots: [Hat; CAPACITY],
    pub head: usize,
    pub count: usize,
}

impl Default for HatPool {
    fn default() -> Self {
        Self::new()
    }
}

impl HatPool {
    pub fn new() -> Self {
        Self {
            slots: [Hat::default(); CAPACITY],
            head: 0,
            count: 0,
        }
    }

    pub fn add(&mut self, hat: Hat) {
        self.slots[self.head] = hat;
        self.head = (self.head + 1) % CAPACITY;
        if self.count < CAPACITY {
            self.count += 1;
        }
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.count = 0;
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Oldest-first slot index.
    pub fn slot(&self, i: usize) -> Option<usize> {
        if i >= self.count {
            return None;
        }
        Some((self.head + CAPACITY - self.count + i) % CAPACITY)
    }

    pub fn get(&self, i: usize) -> Option<&Hat> {
        self.slot(i).map(|s| &self.slots[s])
    }

    pub fn iter(&self) -> impl Iterator<Item = &Hat> {
        (0..self.count).filter_map(|i| self.get(i))
    }
}

use crate::sim::world::World;
use crate::types::Vec2;

pub fn spawn(w: &mut World, k: usize, pos: Vec2, dir: Vec2, fall: f32) {
    let u = &w.units[k];
    let radius = u.radius;
    let shape = u.def as u32;
    let color = crate::data::BRUSHES
        .get(shape as usize)
        .map(|b| b.color)
        .unwrap_or((0.5, 0.5, 0.5));
    let xy_speed = 110.0 * fall * w.rng.range(0.7, 1.3);
    let d = 0.5 * w.rng.signed();
    let m = (dir.x - dir.y * d) * xy_speed + 0.5 * w.units[k].vel.x;
    let yv = (dir.y + dir.x * d) * xy_speed + 0.5 * w.units[k].vel.y;
    let spin_sign = if dir.x.abs() > 0.2 {
        if dir.x >= 0.0 { 1.0 } else { -1.0 }
    } else if w.rng.next_f32() < 0.5 {
        -1.0
    } else {
        1.0
    };
    let vz = 300.0 * radius.sqrt() * w.rng.range(0.8, 1.2);
    let spin = spin_sign * 14.0 * w.rng.range(0.6, 1.0);
    w.hats.add(Hat {
        x: pos.x,
        y: pos.y,
        z: u.z + radius * 2.2,
        size: radius,
        vx: m,
        vy: yv,
        vz,
        spin,
        shape,
        color,
        time: w.time,
    });
}
