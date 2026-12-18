//! Peel pool (`c3e6031.pretty.js:1076`).
use crate::audio::Sfx;
use crate::sim::terrain_consts::PEEL_SPLASH_SIZE;
use crate::sim::terrain_mask::DEEP_LEVEL;
use crate::sim::water_fx::splash_puff;
use crate::types::Vec2;
include!("peel_pool_entry.rs");
include!("peel_pool_runtime.rs");

#[cfg(test)]
#[path = "peel_pool_integration_tests.rs"]
mod integration_tests;
#[cfg(test)]
#[path = "peel_pool_tests.rs"]
mod peel_pool_tests;
use std::f32::consts::FRAC_PI_2;
#[derive(Clone)]
pub struct PeelPool {
    pub x: [f32; CAPACITY],
    pub y: [f32; CAPACITY],
    pub vx: [f32; CAPACITY],
    pub vy: [f32; CAPACITY],
    pub angle: [f32; CAPACITY],
    pub cool: [f32; CAPACITY],
    pub afloat: [u8; CAPACITY],
    pub alive: [u8; CAPACITY],
    pub high: usize,
    pub free: Vec<usize>,
    pub count: usize,
    pub dropped: usize,
}
impl Default for PeelPool {
    fn default() -> Self {
        Self::new()
    }
}
impl PeelPool {
    pub fn new() -> Self {
        Self {
            x: [0.0; CAPACITY],
            y: [0.0; CAPACITY],
            vx: [0.0; CAPACITY],
            vy: [0.0; CAPACITY],
            angle: [0.0; CAPACITY],
            cool: [0.0; CAPACITY],
            afloat: [0; CAPACITY],
            alive: [0; CAPACITY],
            high: 0,
            free: Vec::new(),
            count: 0,
            dropped: 0,
        }
    }
    fn alloc(&mut self) -> i32 {
        if let Some(i) = self.free.pop() {
            i as i32
        } else if self.high < CAPACITY {
            let i = self.high;
            self.high += 1;
            i as i32
        } else {
            self.dropped += 1;
            -1
        }
    }
    fn d(v: usize, k: i32, n: i32) -> f32 {
        let o = 43758.5453 * (127.1 * v as f32 + 311.7 * k as f32 + 74.7 * n as f32).sin();
        o - o.floor()
    }
    fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        let l = bx - ax;
        let h = by - ay;
        let dd = l * l + h * h;
        let mut f = if dd > 0.0 {
            ((px - ax) * l + (py - ay) * h) / dd
        } else {
            0.0
        };
        f = f.clamp(0.0, 1.0);
        ((px - ax - l * f).hypot(py - ay - h * f))
    }
    pub fn crowded(&self, x: f32, y: f32) -> bool {
        for n in 0..self.high {
            if self.alive[n] == 1 && (self.x[n] - x).powi(2) + (self.y[n] - y).powi(2) < CROWDED {
                return true;
            }
        }
        false
    }
    pub fn paint(
        &mut self,
        last: Vec2,
        dest: Vec2,
        radius: f32,
        pred: impl Fn(f32, f32) -> bool,
    ) -> usize {
        let mut h = 0usize;
        if radius < 20.0 {
            if !self.crowded(dest.x, dest.y) && pred(dest.x, dest.y) {
                let n = self.alloc();
                if n >= 0 {
                    let n = n as usize;
                    self.x[n] = dest.x;
                    self.y[n] = dest.y;
                    self.vx[n] = 0.0;
                    self.vy[n] = 0.0;
                    self.cool[n] = 0.0;
                    self.afloat[n] = 0;
                    self.angle[n] = (0.618034 * self.dropped as f32 % 1.0) * std::f32::consts::TAU;
                    self.dropped += 1;
                    self.alive[n] = 1;
                    self.count += 1;
                    h += 1;
                }
            }
            return h;
        }
        let m = ROW;
        let v0 = ((last.y.min(dest.y) - radius) / m).floor() as i32;
        let v1 = ((last.y.max(dest.y) + radius) / m).ceil() as i32;
        let w0 = ((last.x.min(dest.x) - radius) / COL).floor() as i32 - 1;
        let w1 = ((last.x.max(dest.x) + radius) / COL).ceil() as i32 + 1;
        for k in v0..=v1 {
            for v in w0..=w1 {
                let x = (v as f32
                    + 0.5 * ((k & 1) as f32)
                    + 0.3 * (2.0 * Self::d(v as usize, k, 1) - 1.0))
                    * COL;
                let y = (k as f32 + 0.3 * (2.0 * Self::d(v as usize, k, 2) - 1.0)) * m;
                if Self::seg_dist(x, y, last.x, last.y, dest.x, dest.y) > radius {
                    continue;
                }
                if self.crowded(x, y) {
                    continue;
                }
                if !pred(x, y) {
                    continue;
                }
                let n = self.alloc();
                if n < 0 {
                    continue;
                }
                let n = n as usize;
                self.x[n] = x;
                self.y[n] = y;
                self.vx[n] = 0.0;
                self.vy[n] = 0.0;
                self.cool[n] = 0.0;
                self.afloat[n] = 0;
                self.angle[n] = (0.618034 * self.dropped as f32 % 1.0) * std::f32::consts::TAU;
                self.dropped += 1;
                self.alive[n] = 1;
                self.count += 1;
                h += 1;
            }
        }
        h
    }
    pub fn erase(&mut self, a: Vec2, b: Vec2, radius: f32) -> usize {
        if self.count == 0 {
            return 0;
        }
        let mut c = 0usize;
        for l in 0..self.high {
            if self.alive[l] == 0 {
                continue;
            }
            if Self::seg_dist(self.x[l], self.y[l], a.x, a.y, b.x, b.y) > radius {
                continue;
            }
            self.alive[l] = 0;
            self.count = self.count.saturating_sub(1);
            self.free.push(l);
            c += 1;
        }
        c
    }
    pub fn clear(&mut self) {
        for i in 0..self.high {
            self.alive[i] = 0;
        }
        self.free.clear();
        self.high = 0;
        self.count = 0;
        // dropped persists
    }
    pub fn kick(&mut self, idx: usize, dx: f32, dy: f32, cool: f32, r: f32) {
        let ang = (-dy).atan2(-dx) + r;
        self.vx[idx] = 170.0 * ang.cos();
        self.vy[idx] = 170.0 * ang.sin();
        self.cool[idx] = cool;
    }
    pub fn fling(&mut self, idx: usize, dx: f32, dy: f32, mag: f32) {
        self.vx[idx] += dx * mag;
        self.vy[idx] += dy * mag;
    }
}
