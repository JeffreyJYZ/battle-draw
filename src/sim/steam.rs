//! The steam field, the bundle's `Rt` class (`c3e6031.pretty.js:4119-4211`).
//!
//! A bounded ring of puffs: each entry is a disc at `(x, y)` with a radius, a
//! birth clock and a life. `add` merges a new puff into an existing one when it
//! lands inside `0.6 * existing_radius`, extending the merged life with the
//! bundle's thickness-aware formula; otherwise it appends, or overwrites the
//! oldest entry once the 48 slots are full. `step` expires and drifts the
//! entries, `at` samples the thickness-weighted coverage at a point, and
//! `blocks` tests a segment against the same field.
//!
//! Steam is concealment: a unit standing in it is hidden from anything farther
//! than 50 px ([`super::conceal`]). The bundle's renderer draws it
//! (`writeSteam`, `:27978-28008`); this port exposes the field for a renderer
//! but draws nothing itself.

use crate::sim::fmath::Det;

/// Extracted `Tt = 48` (`:4119`): the ring capacity.
pub const CAP: usize = 48;
/// Extracted `Lt = 0.15` (`:4210`): the thickness ramp's rise fraction.
pub const RISE: f32 = 0.15;
/// Extracted `Nt = 6` (`:4211`): upward drift, px/s.
pub const DRIFT: f32 = 6.0;
/// Extracted merge radius factor `0.6` (`:4131`).
pub const MERGE: f32 = 0.6;
/// Extracted radius cap `70` (`:4136`, `:4152`).
pub const MAX_RADIUS: f32 = 70.0;
/// Extracted `blocks` opacity threshold `0.35` (`:4200`).
pub const BLOCK_THRESHOLD: f32 = 0.35;

/// The bundle's parallel arrays plus `count`, held as one fixed-size table.
#[derive(Clone, Debug)]
pub struct SteamField {
    x: [f32; CAP],
    y: [f32; CAP],
    radius: [f32; CAP],
    born: [f32; CAP],
    life: [f32; CAP],
    count: usize,
}

impl Default for SteamField {
    fn default() -> Self {
        Self {
            x: [0.0; CAP],
            y: [0.0; CAP],
            radius: [0.0; CAP],
            born: [0.0; CAP],
            life: [0.0; CAP],
            count: 0,
        }
    }
}

impl SteamField {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn clear(&mut self) {
        self.count = 0;
    }

    /// Extracted `add(t, e, n, o, time)` (`:4129-4155`): merge into the first
    /// puff whose centre is within `0.6 * radius`, else append or recycle the
    /// oldest.
    pub fn add(&mut self, x: f32, y: f32, radius: f32, life: f32, time: f32) {
        for r in 0..self.count {
            if (self.x[r] - x).det_hypot(self.y[r] - y) > MERGE * self.radius[r] {
                continue;
            }
            let remaining = self.born[r] + self.life[r] - time;
            let l = remaining.max(life) / (1.0 - RISE);
            self.radius[r] = MAX_RADIUS.min(self.radius[r].max(radius) + 0.1 * radius);
            self.born[r] = time - l * RISE;
            self.life[r] = l;
            return;
        }
        let mut r = self.count;
        if r >= CAP {
            r = 0;
            for t in 1..self.count {
                if self.born[t] < self.born[r] {
                    r = t;
                }
            }
        } else {
            self.count += 1;
        }
        self.x[r] = x;
        self.y[r] = y;
        self.radius[r] = MAX_RADIUS.min(radius);
        self.born[r] = time;
        self.life[r] = life;
    }

    /// Extracted `step(dt, time)` (`:4156-4169`): drop expired puffs, compacting
    /// in place, and drift every survivor up by `Nt * dt`.
    pub fn step(&mut self, dt: f32, time: f32) {
        let mut t = 0;
        for e in 0..self.count {
            if time - self.born[e] >= self.life[e] {
                continue;
            }
            if t != e {
                self.x[t] = self.x[e];
                self.y[t] = self.y[e];
                self.radius[t] = self.radius[e];
                self.born[t] = self.born[e];
                self.life[t] = self.life[e];
            }
            self.y[t] -= DRIFT * dt;
            t += 1;
        }
        self.count = t;
    }

    /// Extracted `thickness(t, time)` (`:4170-4177`): a ramp up over the first
    /// `Lt` of the life, then down to zero at its end.
    pub fn thickness(&self, t: usize, time: f32) -> f32 {
        if t >= self.count {
            return 0.0;
        }
        let e = (time - self.born[t]) / self.life[t];
        if e < 0.0 || e >= 1.0 {
            0.0
        } else if e < RISE {
            e / RISE
        } else {
            1.0 - (e - RISE) / (1.0 - RISE)
        }
    }

    /// Extracted `at(t, e, time)` (`:4178-4189`): the strongest
    /// thickness-weighted coverage over every disc containing the point.
    pub fn at(&self, x: f32, y: f32, time: f32) -> f32 {
        let mut n = 0.0f32;
        for o in 0..self.count {
            let r = (self.x[o] - x).det_hypot(self.y[o] - y);
            if r >= self.radius[o] {
                continue;
            }
            let q = r / self.radius[o];
            n = n.max(self.thickness(o, time) * (1.0 - q * q));
        }
        n
    }

    /// Extracted `blocks(t, e, n, o, time)` (`:4190-4205`): true when any disc
    /// covers the segment densely enough, projected onto it and clamped.
    pub fn blocks(&self, x0: f32, y0: f32, x1: f32, y1: f32, time: f32) -> bool {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = dx * dx + dy * dy;
        let len = if len == 0.0 { 1.0 } else { len };
        for n in 0..self.count {
            let s = (((self.x[n] - x0) * dx + (self.y[n] - y0) * dy) / len).clamp(0.0, 1.0);
            let d = (x0 + dx * s - self.x[n]).det_hypot(y0 + dy * s - self.y[n]);
            if d >= self.radius[n] {
                continue;
            }
            let q = d / self.radius[n];
            if self.thickness(n, time) * (1.0 - q * q) > BLOCK_THRESHOLD {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
#[path = "steam_tests.rs"]
mod tests;
