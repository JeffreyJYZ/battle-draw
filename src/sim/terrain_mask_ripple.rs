//! The water's ripple height field, ported from the bundle's `ripples.ts` and
//! its wave shader (`c3e6031.pretty.js:24775-24853`, GLSL at `:22236`).
//!
//! It is a 3 px height field stepped at a fixed 40 Hz. Each step is a damped
//! wave equation over the four neighbours (`h = (sum * 0.5 - prev) * 0.979`,
//! nudged 4% toward the neighbours' mean), splatted by events (a body entering
//! the water, a splash) as gaussian bumps, and held flat on dry ground. The
//! water shader then lights it by its slope, so a crest is a bright line and
//! its back a shade (`:22220` `u_ripple` block).

use super::super::terrain_consts::{
    RIPPLE_CELL, RIPPLE_CLAMP, RIPPLE_DAMP, RIPPLE_RATE, RIPPLE_SMOOTH,
};
use super::WaterField;
use crate::sim::fmath::Det;
use crate::types::Vec2;

#[path = "terrain_mask_view.rs"]
mod view;
pub use view::RippleView;
use view::bilinear;

/// One gaussian bump queued for the next step: centre, radius and strength
/// (`splat(x, y, max(1, n), o)`, `:24797-24804`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splat {
    pub pos: Vec2,
    pub radius: f32,
    pub strength: f32,
}

/// The ripple height field over the battle map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RippleField {
    cols: usize,
    rows: usize,
    /// The current height.
    cur: Vec<f32>,
    /// The height one step back, the wave equation's velocity term.
    old: Vec<f32>,
    next: Vec<f32>,
    next_old: Vec<f32>,
    splats: Vec<Splat>,
    /// Fractional steps owed, so a frame clock below 40 Hz still lands whole ones.
    owed: f32,
    /// Whether anything was ever splatted: a field that never was is still,
    /// and a still surface is the wave equation's fixed point.
    live: bool,
}

impl RippleField {
    pub fn over(w: f32, h: f32) -> Self {
        let cols = ((w / RIPPLE_CELL).ceil() as usize).max(1);
        let rows = ((h / RIPPLE_CELL).ceil() as usize).max(1);
        let n = cols * rows;
        Self {
            cols,
            rows,
            cur: vec![0.0; n],
            old: vec![0.0; n],
            next: vec![0.0; n],
            next_old: vec![0.0; n],
            splats: Vec::new(),
            owed: 0.0,
            live: false,
        }
    }

    /// Queue a bump; it lands on the next step.
    pub fn splat(&mut self, pos: Vec2, radius: f32, strength: f32) {
        self.live = true;
        if self.splats.len() < 32 {
            self.splats.push(Splat {
                pos,
                radius: radius.max(1.0),
                strength,
            });
        }
    }

    /// Advance by `dt` seconds of battle clock, stepping whole 40 Hz frames.
    /// `mask` holds the field flat off the water, as the shader's `u_mask` does.
    pub fn step(&mut self, dt: f32, mask: Option<&WaterField>) {
        // A surface that was never splatted is still, and a still surface is
        // the wave equation's fixed point: skipping it is exact and keeps a
        // dry battle free.
        if !self.live {
            return;
        }
        self.owed = (self.owed + dt.max(0.0)).min(0.1);
        let mut steps = (RIPPLE_RATE * self.owed).floor() as u32;
        if steps == 0 && !self.splats.is_empty() {
            steps = 1;
        }
        if steps == 0 {
            return;
        }
        self.owed -= steps as f32 / RIPPLE_RATE;
        for k in 0..steps {
            let splats = if k == 0 {
                self.splats.clone()
            } else {
                Vec::new()
            };
            self.step_once(mask, &splats);
        }
        self.splats.clear();
    }

    /// One pass of the wave shader: read `(cur, old)`, write `(next, cur)`.
    fn step_once(&mut self, mask: Option<&WaterField>, splats: &[Splat]) {
        let (cols, rows) = (self.cols, self.rows);
        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;
                let left = if c > 0 { self.cur[i - 1] } else { self.cur[i] };
                let right = if c + 1 < cols {
                    self.cur[i + 1]
                } else {
                    self.cur[i]
                };
                let up = if r > 0 {
                    self.cur[i - cols]
                } else {
                    self.cur[i]
                };
                let down = if r + 1 < rows {
                    self.cur[i + cols]
                } else {
                    self.cur[i]
                };
                let n = left + right + up + down;
                let mut h = (n * 0.5 - self.old[i]) * RIPPLE_DAMP;
                h = h * (1.0 - RIPPLE_SMOOTH) + n * 0.25 * RIPPLE_SMOOTH;
                let p = Vec2 {
                    x: (c as f32 + 0.5) * RIPPLE_CELL,
                    y: (r as f32 + 0.5) * RIPPLE_CELL,
                };
                for s in splats {
                    let dx = p.x - s.pos.x;
                    let dy = p.y - s.pos.y;
                    h += s.strength * (-(dx * dx + dy * dy) / (s.radius * s.radius)).det_exp();
                }
                if let Some(m) = mask
                    && m.wet_at(p) < 0.5
                {
                    h = 0.0;
                }
                self.next[i] = h.clamp(-RIPPLE_CLAMP, RIPPLE_CLAMP);
                self.next_old[i] = self.cur[i];
            }
        }
        std::mem::swap(&mut self.cur, &mut self.next);
        std::mem::swap(&mut self.old, &mut self.next_old);
    }

    /// The height at a world point, bilinear like the shader's linear sampler.
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        bilinear(&self.cur, self.cols, self.rows, x, y, RIPPLE_CELL)
    }

    /// The highest height anywhere: a ripple's amplitude for tests and meters.
    pub fn peak(&self) -> f32 {
        self.cur.iter().fold(0.0f32, |m, &v| m.max(v.abs()))
    }

    /// The bumps queued for the next step, oldest first: what the sources
    /// asked for, before the wave equation spreads them.
    pub fn queued(&self) -> &[Splat] {
        &self.splats
    }

    /// A window of the field for one footprint, carried on its [`WaterCells`]
    /// so the renderer samples the real height field.
    ///
    /// [`WaterCells`]: super::WaterCells
    pub fn view(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> RippleView {
        let c0 = ((x0 / RIPPLE_CELL).floor() as i64).clamp(0, self.cols as i64) as usize;
        let r0 = ((y0 / RIPPLE_CELL).floor() as i64).clamp(0, self.rows as i64) as usize;
        let c1 = ((x1 / RIPPLE_CELL).ceil() as i64).clamp(0, self.cols as i64) as usize;
        let r1 = ((y1 / RIPPLE_CELL).ceil() as i64).clamp(0, self.rows as i64) as usize;
        let (cols, rows) = (c1.saturating_sub(c0), r1.saturating_sub(r0));
        let mut height = Vec::with_capacity(cols * rows);
        for r in r0..r0 + rows {
            for c in c0..c0 + cols {
                height.push(self.cur[r * self.cols + c]);
            }
        }
        RippleView {
            x0: c0 as f32 * RIPPLE_CELL,
            y0: r0 as f32 * RIPPLE_CELL,
            cols,
            rows,
            cell: RIPPLE_CELL,
            height,
        }
    }

    /// The window over one footprint's bounding box.
    pub fn view_of(&self, t: &crate::sim::terrain::Terrain) -> RippleView {
        self.view(
            t.pos.x - t.radius,
            t.pos.y - t.radius,
            t.pos.x + t.radius,
            t.pos.y + t.radius,
        )
    }
}

#[cfg(test)]
#[path = "terrain_mask_ripple_tests.rs"]
mod tests;
