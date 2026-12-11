//! The field's placement search, the half of the spawn rule the editor cannot
//! run (`c3e6031.pretty.js:8830-8845`).
//!
//! For one stamp the bundle tries six jittered points around the stroke
//! position, rejects a point inside a wall, scores the rest by
//! [`Self::clearance`] and keeps the best. A stamp survives as long as one try
//! is not solid; a shortage of room only *moves* it, it never drops it, because
//! the extracted `clearance` returns `min(w², nearest²)` (`:8914-8928`) and so
//! is never negative. Only a wall (`isSolidAt`, `:8835`) can reject every try,
//! which is what makes a stroke drawn through a wall place fewer units.
//!
//! The prop rule (`:8836-8840`, `props` must keep `spacing²` from their own
//! faction) cannot fire here: it is keyed on a unit definition's `prop` flag,
//! and the only prop body in this port is the AntHill, which a drawing never
//! stamps. No drawable stamp is a prop, so the rule is dormant in this port.

use super::fmath::Det;
use super::rng::Rng;
use super::terrain::{Terrain, TerrainKind};
use crate::types::Vec2;

/// The tries one stamp gets at a free cell, the extracted `t < 6`.
const TRIES: usize = 6;

/// One side's placement state over the field: the canvas, the drawn walls and
/// every body already stamped, bucketed so a clearance query stays local.
pub struct FieldPlacement<'a> {
    width: f32,
    height: f32,
    terrains: &'a [Terrain],
    cell: f32,
    cols: usize,
    rows: usize,
    bodies: Vec<Vec2>,
    buckets: Vec<Vec<usize>>,
    dropped: usize,
}

impl<'a> FieldPlacement<'a> {
    /// A placer over a `width` x `height` canvas whose solid cells are the
    /// drawn walls in `terrains`.
    pub fn new(width: f32, height: f32, terrains: &'a [Terrain]) -> Self {
        let cell = 64.0f32;
        let cols = (width / cell).ceil() as usize + 1;
        let rows = (height / cell).ceil() as usize + 1;
        Self {
            width,
            height,
            terrains,
            cell,
            cols,
            rows,
            bodies: Vec::new(),
            buckets: vec![Vec::new(); cols * rows],
            dropped: 0,
        }
    }

    /// Stamps that found no free try and were left out of the field.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Count a body that is already on the field, so the next stamp keeps clear
    /// of it. Placement itself calls this for every unit it places.
    pub fn occupy(&mut self, p: Vec2) {
        self.insert(p);
    }

    /// Place one stamp: try [`TRIES`] jittered points inside the canvas, keep
    /// the one with the most room, and return it. `None` means every try was
    /// inside a wall; that stamp is counted in [`Self::dropped`].
    pub fn place(
        &mut self,
        base: Vec2,
        rng: &mut Rng,
        jitter: f32,
        spacing: f32,
        radius: f32,
    ) -> Option<Vec2> {
        let need = 1.5 * spacing;
        let (lo_x, hi_x) = (radius, (self.width - radius).max(radius));
        let (lo_y, hi_y) = (radius, (self.height - radius).max(radius));
        let (mut best, mut pick) = (-1.0f32, None);
        for _ in 0..TRIES {
            let ang = rng.next_f32() * std::f32::consts::TAU;
            let rad = jitter * rng.next_f32().sqrt();
            let p = Vec2 {
                x: (base.x + ang.det_cos() * rad).clamp(lo_x, hi_x),
                y: (base.y + ang.det_sin() * rad).clamp(lo_y, hi_y),
            };
            let score = if self.solid(p) {
                -0.5
            } else {
                self.clearance(p, need)
            };
            if score > best {
                best = score;
                pick = Some(p);
                // Full room: no later try can beat it, so stop drawing.
                if score >= need * need {
                    break;
                }
            }
        }
        if best < 0.0 {
            self.dropped += 1;
            return None;
        }
        let p = pick.expect("a non-negative score always records its point");
        self.insert(p);
        Some(p)
    }

    /// True when `p` lies on a drawn wall.
    fn solid(&self, p: Vec2) -> bool {
        self.terrains
            .iter()
            .any(|t| t.kind == TerrainKind::Wall && t.contains(p))
    }

    /// Squared distance to the nearest placed body, capped at `max²`, the
    /// extracted `clearance` (`:8914-8928`).
    fn clearance(&self, p: Vec2, max: f32) -> f32 {
        let mut best = max * max;
        let reach = (max / self.cell).ceil() as isize;
        let cx = (p.x / self.cell) as isize;
        let cy = (p.y / self.cell) as isize;
        for gy in (cy - reach).max(0)..=(cy + reach) {
            if gy as usize >= self.rows {
                break;
            }
            for gx in (cx - reach).max(0)..=(cx + reach) {
                if gx as usize >= self.cols {
                    break;
                }
                for &i in &self.buckets[gy as usize * self.cols + gx as usize] {
                    let b = self.bodies[i];
                    let d2 = (b.x - p.x).det_powi(2) + (b.y - p.y).det_powi(2);
                    if d2 < best {
                        best = d2;
                    }
                }
            }
        }
        best
    }

    fn insert(&mut self, p: Vec2) {
        let cx = ((p.x / self.cell) as usize).min(self.cols - 1);
        let cy = ((p.y / self.cell) as usize).min(self.rows - 1);
        self.bodies.push(p);
        self.buckets[cy * self.cols + cx].push(self.bodies.len() - 1);
    }
}

#[cfg(test)]
#[path = "spawn_place_tests.rs"]
mod tests;
