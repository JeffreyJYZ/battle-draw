//! The extracted fear field: a coarse per-faction grid plus a noise layer,
//! each decaying at its own half-life.
//!
//! The bundle keeps one scalar field per faction plus a noise layer
//! (`c3e6031.pretty.js:13039-13125`, class `f` in module 494). Its cell size is
//! the world constant 40 px (`new k.a(w.b)`, `w.b = 40` at `c3:10868`), it is
//! sampled bilinearly at a unit's feet into `u.fear[i]` and `u.noise[i]`
//! (`c3:6092-6093`), and the faction sample is read by the morale pass as
//! `-fear * fearWeight` (`c3:6113-6114`). The noise sample is read by the Boar
//! brain: over 0.5 it snaps the boar to Alert (`c3:22582`).
//!
//! It is raised by events:
//! - a death: `fields.splat(faction, x, y, morale.deathFear, 90)` (`c3:6613`);
//! - a morale break: `splat(faction, x, y, panicFear, 70)` (`c3:6133`);
//! - a shot: `splat(noise, x, y, 0.4, noiseRadius)` (`c3:11493`);
//! - an explosion: `splat(noise, x, y, 1.2, noiseRadius)` (`c3:11183`).
//!
//! It relaxes by decay: `value *= 0.5^(dt / halfLife)`, with a 4 s half-life for
//! every faction layer and 1.5 s for the noise layer
//! (`d = [...Array(o.b).fill(4), 1.5]`, `c3:13041`), values under `1e-4`
//! snapped to zero (`c3:13098-13105`).
//!
//! This port carries one faction layer per team, because a unit's `team` is the
//! only faction axis the port has: the bundle's 27 faction layers collapse to
//! two. The noise layer is faction-free in the bundle and maps exactly.

use crate::sim::fmath::Det;

/// Extracted field cell size, `w.b` (`c3e6031.pretty.js:10868`).
pub const CELL: f32 = 40.0;
/// Extracted fear half-life, the `4` in module 494's per-layer decay table.
pub const HALF_LIFE: f32 = 4.0;
/// Extracted noise half-life, the `1.5` closing that table (`c3:13041`).
pub const NOISE_HALF_LIFE: f32 = 1.5;
/// Extracted snap-to-zero floor (`c3:13101`, `n < 1e-4 ? 0 : n`), raised as a
/// balance knob: the extraction's tail lingered for ~46 s after a single death,
/// and cutting it short keeps the field from creeping between fights. The
/// half-life below is untouched, so the decay itself is still the extracted one.
pub const MIN_VALUE: f32 = 1e-3;
/// Balance scale on fear's strength: applied only to the faction-fear path,
/// `death_fear`, `panic_fear` and the per-unit `fear_weight`
/// (`morale_table.rs:74,84,85`). The shot (0.4) and blast (1.2) noise
/// amplitudes are unscaled and match the bundle exactly. The extracted numbers
/// stay verbatim in the morale table; this is the port's tuning, chosen so a
/// pile of bodies moves morale measurably without routing an army. `1.0`
/// reproduces the extraction.
pub const SCALE: f32 = 0.3;
/// Faction layers: one per team.
pub const TEAMS: usize = 2;
/// The noise layer sits after the faction layers (`h = o.b + 1`, `c3:13040`).
pub const NOISE: usize = TEAMS;
/// Every layer: the factions and the noise.
pub const LAYERS: usize = TEAMS + 1;
/// Per-layer half-lives, the extracted `d` (`c3:13041`).
pub const HALF_LIVES: [f32; LAYERS] = [HALF_LIFE, HALF_LIFE, NOISE_HALF_LIFE];
/// Extracted death splat radius (`c3:6613`).
pub const DEATH_RADIUS: f32 = 90.0;
/// Extracted panic splat radius (`c3:6133`).
pub const PANIC_RADIUS: f32 = 70.0;

/// One coarse grid per layer, row-major, with the bundle's splat/sample/decay.
#[derive(Clone, Debug)]
pub struct FearField {
    cols: usize,
    rows: usize,
    inv_cell: f32,
    /// `LAYERS` layers of `cols * rows` cells.
    data: Vec<f32>,
}

impl FearField {
    pub fn new(w: f32, h: f32) -> Self {
        let mut f = Self {
            cols: 1,
            rows: 1,
            inv_cell: 1.0 / CELL,
            data: Vec::new(),
        };
        f.resize(w, h);
        f
    }

    pub fn resize(&mut self, w: f32, h: f32) {
        let cols = ((w / CELL).ceil() as usize).max(1);
        let rows = ((h / CELL).ceil() as usize).max(1);
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            self.data = vec![0.0; LAYERS * cols * rows];
        }
    }

    pub fn clear(&mut self) {
        self.data.fill(0.0);
    }

    fn cells(&self) -> usize {
        self.cols * self.rows
    }

    /// A team's faction layer.
    pub fn splat(&mut self, team: u8, x: f32, y: f32, amount: f32, radius: f32) {
        self.splat_at((team as usize) % TEAMS, x, y, amount, radius);
    }

    /// The shared noise layer (`c.b` / `k.b` in the bundle).
    pub fn splat_noise(&mut self, x: f32, y: f32, amount: f32, radius: f32) {
        self.splat_at(NOISE, x, y, amount, radius);
    }

    /// Extracted `splat(layer, x, y, amount, radius)` (`c3:13060-13084`): every
    /// cell centre inside the radius gains `amount * (1 - distance / radius)`.
    fn splat_at(&mut self, layer: usize, x: f32, y: f32, amount: f32, radius: f32) {
        if radius <= 0.0 || amount == 0.0 {
            return;
        }
        let base = layer.min(LAYERS - 1) * self.cells();
        let cell = CELL;
        let inv_radius = 1.0 / radius;
        let c0 = ((x - radius) * self.inv_cell).floor().max(0.0) as usize;
        let c1 = (((x + radius) * self.inv_cell).floor() as usize).min(self.cols - 1);
        let r0 = ((y - radius) * self.inv_cell).floor().max(0.0) as usize;
        let r1 = (((y + radius) * self.inv_cell).floor() as usize).min(self.rows - 1);
        for row in r0..=r1 {
            let dy = (row as f32 + 0.5) * cell - y;
            for col in c0..=c1 {
                let dx = (col as f32 + 0.5) * cell - x;
                let falloff = 1.0 - (dx * dx + dy * dy).sqrt() * inv_radius;
                if falloff > 0.0 {
                    self.data[base + row * self.cols + col] += amount * falloff;
                }
            }
        }
    }

    /// Extracted bilinear `sample(layer, x, y)` (`c3:13078-13096`), clamped at
    /// the field's edges.
    pub fn sample(&self, team: u8, x: f32, y: f32) -> f32 {
        self.sample_at((team as usize) % TEAMS, x, y)
    }

    /// The noise layer at `(x, y)`.
    pub fn sample_noise(&self, x: f32, y: f32) -> f32 {
        self.sample_at(NOISE, x, y)
    }

    fn sample_at(&self, layer: usize, x: f32, y: f32) -> f32 {
        let base = layer.min(LAYERS - 1) * self.cells();
        let fx = (x * self.inv_cell - 0.5).clamp(0.0, self.cols as f32 - 1.0);
        let fy = (y * self.inv_cell - 0.5).clamp(0.0, self.rows as f32 - 1.0);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.cols - 1);
        let y1 = (y0 + 1).min(self.rows - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let at = |r: usize, c: usize| self.data[base + r * self.cols + c];
        let top = at(y0, x0) + (at(y0, x1) - at(y0, x0)) * tx;
        let bottom = at(y1, x0) + (at(y1, x1) - at(y1, x0)) * tx;
        top + (bottom - top) * ty
    }

    /// Extracted `decay(dt)` (`c3:13098-13106`): halve every value per layer
    /// half-life and zero what has faded below the floor.
    pub fn decay(&mut self, dt: f32) {
        let cells = self.cells();
        for (layer, half_life) in HALF_LIVES.iter().enumerate() {
            let factor = 0.5f32.det_powf(dt / half_life);
            for v in &mut self.data[layer * cells..(layer + 1) * cells] {
                let next = *v * factor;
                *v = if next < MIN_VALUE { 0.0 } else { next };
            }
        }
    }
}

#[cfg(test)]
#[path = "fear_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fear_order_tests.rs"]
mod order_tests;

#[cfg(test)]
#[path = "fear_splat_tests.rs"]
mod splat_tests;
