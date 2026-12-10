//! The Giant's throw search helpers: which body to grab and whether the line
//! to the target is clear (`c3e6031.pretty.js:21643-21685`).

use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

use super::{CONTACT, QUERY};

/// The best grab candidate (`:21643-21685`): the nearest light enemy, scored as
/// the bundle does. With no Barrel or Frog unit in this port, the 2 and 1 scores
/// have no body to apply to, so every candidate is a light enemy at `-0.01 *
/// gap` and none may be farther than the 22 px contact (`:21680`).
pub fn best_candidate(w: &World, i: usize) -> Option<usize> {
    let (gx, gy, gr, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.radius, u.team)
    };
    let mut best = None;
    let mut best_score = f32::NEG_INFINITY;
    for (o, u) in w.units.iter().enumerate() {
        if o == i || !u.alive || u.hp <= 0.0 || u.hurled || u.team == team {
            continue;
        }
        if motion::motion_for(u.def).mass >= 2.5 {
            continue;
        }
        let gap = (u.pos.x - gx).det_hypot(u.pos.y - gy) - gr - u.radius;
        if gap > QUERY || gap > CONTACT {
            continue;
        }
        let score = -0.01 * gap;
        if score > best_score {
            best_score = score;
            best = Some(o);
        }
    }
    best
}

/// The extracted `los` wall test, sampled every 4 px: true when no wall lies on
/// the way. The bundle reads a per-unit `los`; this port has no such field, so
/// the ridge boxes are tested directly.
pub fn line_clear(w: &World, a: Vec2, b: Vec2) -> bool {
    let d = (b.x - a.x).det_hypot(b.y - a.y);
    let steps = (d / 4.0).ceil().max(1.0) as usize;
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        let p = Vec2 {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
        };
        if w.terrains
            .iter()
            .any(|tr| tr.kind == TerrainKind::Wall && tr.contains_inflated(p, 0.0))
        {
            return false;
        }
    }
    true
}
