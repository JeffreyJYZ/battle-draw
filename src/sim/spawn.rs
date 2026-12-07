//! Stroke area → stamps, for units and for terrain.
//!
//! Extracted spawn rule (`c3e6031.pretty.js:4710-4734`, `REPORT.md:33`): a
//! stroke's area is `PI*d*d` for its first point plus `2*d*length` per segment
//! (`assets/data/battle-constants.json`; same as `src/budget.rs`), and a unit
//! occupies `brushSpacing^2 * sqrt(3)/2` of it. Stamps land every
//! `brushSpacing` along the stroke, starting half a spacing in, and stop when
//! either the area budget or the stroke's length runs out.
//!
//! Terrain uses the same walk with the brush's own painted size, so a wall, a
//! pool of water or a mine field is drawn exactly the way a line of soldiers
//! is: same `PI*d*d + 2*d*len` area, same half-spacing first stamp.

use crate::types::{Drawing, Stroke, Vec2};

use super::defs::UNIT_DEFS;
use super::terrain::{self, Terrain};
use super::world::Unit;

/// Area of the triangle packing one unit's cell (`battle-constants.json`
/// `drawUnitAreaFactor`, `0.8660254` = sqrt(3)/2).
const UNIT_AREA_FACTOR: f32 = 0.866_025_4;

/// The area the sim measures for one stroke: a disc at the first point plus a
/// band per segment. Shared by unit and terrain stamping.
pub fn stroke_area(stroke: &Stroke) -> f32 {
    let mut area = 0.0f32;
    if !stroke.points.is_empty() {
        area += std::f32::consts::PI * stroke.width * stroke.width;
    }
    for w in stroke.points.windows(2) {
        let dx = w[1].x - w[0].x;
        let dy = w[1].y - w[0].y;
        area += 2.0 * stroke.width * (dx * dx + dy * dy).sqrt();
    }
    area
}

/// Points to stamp along `stroke`: one every `spacing`, starting at
/// `spacing/2`, at most `budget` of them, never past the stroke's own length.
/// Empty when the stroke is a single point and the budget is zero.
pub fn stamp_points(stroke: &Stroke, spacing: f32, budget: usize) -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    if stroke.points.is_empty() || budget == 0 || spacing <= 0.0 {
        return out;
    }
    let total_len = crate::types::stroke_length(stroke);
    if total_len <= 0.0 {
        // A dot still stamps once when its area covered a cell.
        out.push((stroke.points[0], 0.0));
        return out;
    }
    let mut dacc = spacing * 0.5;
    while dacc < total_len && out.len() < budget {
        out.push((point_at(stroke, dacc), dir_at(stroke, dacc)));
        dacc += spacing;
    }
    out
}

fn point_at(stroke: &Stroke, at: f32) -> Vec2 {
    let mut acc = 0.0f32;
    for w in stroke.points.windows(2) {
        let seg = ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt();
        if acc + seg >= at {
            let t = (at - acc) / seg.max(1e-6);
            return Vec2 {
                x: w[0].x + (w[1].x - w[0].x) * t,
                y: w[0].y + (w[1].y - w[0].y) * t,
            };
        }
        acc += seg;
    }
    *stroke.points.last().unwrap()
}

fn dir_at(stroke: &Stroke, at: f32) -> f32 {
    let mut acc = 0.0f32;
    for w in stroke.points.windows(2) {
        let seg = ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt();
        if acc + seg >= at {
            return (w[1].y - w[0].y).atan2(w[1].x - w[0].x);
        }
        acc += seg;
    }
    0.0
}

pub fn spawn_units(drawing: &Drawing, team: u8) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut id = 0u32;
    for stroke in &drawing.strokes {
        // Brushes 22..28 are terrain, not units. The unit table happens to have
        // rows at those indices (the appended SoldierAnt sits at 22), so a
        // wall stroke would otherwise stamp ants.
        if terrain::kind_for_brush(stroke.brush).is_some() {
            continue;
        }
        let Some(def) = UNIT_DEFS.get(stroke.brush as usize) else {
            continue;
        };
        let spacing = def.brush_spacing;
        let unit_area = spacing * spacing * UNIT_AREA_FACTOR;
        let count = (stroke_area(stroke) / unit_area).floor() as usize;
        for (pt, dir) in stamp_points(stroke, spacing, count) {
            push_unit(&mut out, &mut id, team, stroke.brush as usize, pt, dir);
        }
    }
    out
}

/// Terrain from every terrain-brush stroke: the same `PI*d*d + 2*d*len` area,
/// the same `spacing^2 * sqrt(3)/2` cell, and the same half-spacing first
/// stamp as units. `spacing` is the kind's own painted footprint (twice its
/// radius), so density does not depend on how wide the stroke was drawn; the
/// stroke's `width` widens each painted stamp instead.
pub fn spawn_terrain(drawing: &Drawing) -> Vec<Terrain> {
    let mut out = Vec::new();
    for stroke in &drawing.strokes {
        let Some(kind) = terrain::kind_for_brush(stroke.brush) else {
            continue;
        };
        let spacing = (terrain::terrain_radius(kind) * 2.0).max(6.0);
        let cell = spacing * spacing * UNIT_AREA_FACTOR;
        let count = (stroke_area(stroke) / cell).floor() as usize;
        // The painted body is the drawn brush's own radius, never smaller than
        // the kind's silhouette.
        let radius = stroke.width.max(terrain::terrain_radius(kind) * 0.5);
        for (pt, _) in stamp_points(stroke, spacing, count) {
            out.push(Terrain {
                kind,
                pos: pt,
                radius,
                hp: terrain::max_hp(kind),
                shape: terrain::shape_for(kind, radius),
            });
        }
    }
    out
}

fn push_unit(out: &mut Vec<Unit>, id: &mut u32, team: u8, brush: usize, pos: Vec2, facing: f32) {
    let def = &UNIT_DEFS[brush];
    out.push(Unit {
        id: *id,
        team,
        def: brush,
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        z: 0.0,
        vz: 0.0,
        facing,
        hp: def.hp,
        max_hp: def.hp,
        alive: true,
        cooldown: 0.0,
        radius: def.radius,
        strength: def.strength.unwrap_or(1.0),
        water_pace: 1.0,
        state: super::state::IDLE,
        sub_state: 0,
        timer: 0.0,
        state_time: 0.0,
        morale: super::morale::for_unit(&def.name).baseline,
        fear: 0.0,
        flash: 1.0,
        hit_at: -1.0,
        stun: 0.0,
        infection: 0.0,
        infect_team: team,
        split: 0,
        colony: -1,
        colony_state: 0,
        aim: pos,
        forage_timer: 0.0,
        cohort: -1,
        kind: super::world::kind_of(&def.name),
        death_dropped: false,
        bravery: 1.0,
        plague: 0.0,
        plague_at: 0.0,
        plague_free: false,
        react: 0.0,
        burning: 0.0,
        react_target: None,
        next_think: 0,
        last_think: 0,
        target: None,
        stance: super::stance::Stance::default(),
    });
    *id += 1;
}

#[cfg(test)]
#[path = "spawn_tests.rs"]
mod tests;
