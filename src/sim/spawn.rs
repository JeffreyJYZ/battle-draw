//! Stroke area → stamps, for units and for terrain.
//!
//! Units follow bundle `J.paint` (`c3e6031.pretty.js:8803-8858`): brush radius
//! `d = max(r, spacing/2)`, first call area `PI*d*d`, later segments `2*d*len`,
//! fractional `carry` floored per segment, stamps uniform-in-segment
//! `(r+rng)/m` plus a disc jitter of radius `d`, heading jitter `0.3*tri()`.
//! No spacing walk, no half-spacing offset.
//!
//! The field adds the bundle's six-try placement search on top of that walk
//! ([`super::spawn_place::FieldPlacement`], `:8830-8845`): each stamp starts
//! at its segment position, tries six jittered points, rejects a point inside
//! a wall and keeps the one with the most room. This module's plain walk is
//! what a caller with no grid gets — the editor preview and the counts — so it
//! still jitters once and places every stamp.
//! Terrain keeps the spacing walk below: bundle walls/water/ice are capsule
//! tile fields (`:12050-12087`) and mines/peels a jittered lattice (`:14398`),
//! neither of which this port reproduces; recorded as a divergence.

use crate::sim::fmath::Det;
use crate::types::{Drawing, Stroke, Vec2};

use super::defs::UNIT_DEFS;
use super::terrain::{self, Terrain};
use super::world::Unit;

/// Area of the triangle packing one unit's cell (`battle-constants.json`
/// `drawUnitAreaFactor`, `0.8660254` = sqrt(3)/2).
const UNIT_AREA_FACTOR: f32 = 0.866_025_4;

/// Stroke area with the bundle radius clamp (`:8810`): `d` is the stored
/// brush radius floored at half the spacing. Single home for the formula;
/// the editor preview and counts call this instead of reproducing it.
pub fn stroke_area_clamped(stroke: &Stroke, spacing: f32) -> f32 {
    if stroke.points.is_empty() {
        return 0.0;
    }
    let d = stroke.width.max(spacing * 0.5);
    let total_len = crate::types::stroke_length(stroke);
    if !total_len.is_finite() {
        return 0.0;
    }
    std::f32::consts::PI * d * d + 2.0 * d * total_len
}

/// Stamps one stroke may place at `spacing`: clamped area over the unit cell,
/// floored (`:8814-8815` carry). Zero for empty, non-finite or zero spacing.
pub fn stamp_budget(stroke: &Stroke, spacing: f32) -> usize {
    if spacing <= 0.0 {
        return 0;
    }
    let cell = spacing * spacing * UNIT_AREA_FACTOR;
    (stroke_area_clamped(stroke, spacing) / cell).floor() as usize
}

/// The most stamps one stroke may place. A real stroke is bounded by the
/// canvas: even a 4K canvas's densest stroke is under 500. This cap only bites
/// on a corrupt drawing whose points are millions of px apart, where an
/// unbounded walk would never return.
const MAX_STAMPS: usize = 8192;

/// Bundle unit placement (`:8803-8858`), deterministic per stroke: the bundle
/// draws from the live sim RNG as the mouse moves, which a saved drawing cannot
/// replay, so the seed is hashed from the stroke itself (recorded addition).
/// `budget` caps the total; callers pass `floor(area/unitArea)` computed with
/// the clamped `d`, which equals the carry total absent wall drops.
/// This is the walk for a caller with no field grid: the editor preview and
/// the counts. It jitters once per stamp and never drops one, so the field can
/// place fewer units than it shows.
/// Still omitted here: the painter heading (`:9682-9691`) and the snake
/// `faceStroke` relayout (`:8850-8853`).
pub fn stamp_points(stroke: &Stroke, spacing: f32, budget: usize) -> Vec<(Vec2, f32)> {
    stamp_walk(stroke, spacing, budget, 0, None)
}

/// [`stamp_points`] for a stroke at `index` in its `Drawing.strokes`: the index
/// joins the seed, so two identical strokes in one drawing draw different
/// stamps. Index 0 is the plain walk, unchanged.
pub fn stamp_points_at(
    stroke: &Stroke,
    spacing: f32,
    budget: usize,
    index: usize,
) -> Vec<(Vec2, f32)> {
    stamp_walk(stroke, spacing, budget, index, None)
}

/// The same walk with the field's placement search: every stamp is clamped
/// into `[radius, size-radius]`, moved off a wall and off its nearest neighbour
/// by [`super::spawn_place::FieldPlacement::place`], and skipped when all six
/// of its tries are inside a wall.
pub fn stamp_points_in(
    stroke: &Stroke,
    spacing: f32,
    budget: usize,
    place: &mut super::spawn_place::FieldPlacement<'_>,
) -> Vec<(Vec2, f32)> {
    stamp_walk(stroke, spacing, budget, 0, Some(place))
}

/// [`stamp_points_in`] with the stroke's index in `Drawing.strokes`, the same
/// identity [`stamp_points_at`] uses, so the field and the preview agree.
pub fn stamp_points_in_at(
    stroke: &Stroke,
    spacing: f32,
    budget: usize,
    index: usize,
    place: &mut super::spawn_place::FieldPlacement<'_>,
) -> Vec<(Vec2, f32)> {
    stamp_walk(stroke, spacing, budget, index, Some(place))
}

fn stamp_walk(
    stroke: &Stroke,
    spacing: f32,
    budget: usize,
    index: usize,
    mut place: Option<&mut super::spawn_place::FieldPlacement<'_>>,
) -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    if stroke.points.is_empty() || budget == 0 || spacing <= 0.0 {
        return out;
    }
    if stroke
        .points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return out;
    }
    let d = stroke.width.max(spacing * 0.5);
    // The clamp bounds and the wall test need the body's own radius.
    let radius = UNIT_DEFS
        .get(stroke.brush as usize)
        .map_or(0.0, |d| d.radius);
    let unit_area = spacing * spacing * UNIT_AREA_FACTOR;
    let budget = budget.min(MAX_STAMPS);
    let fallback = stroke
        .points
        .windows(2)
        .find_map(|w| {
            let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
            (dx * dx + dy * dy > 0.0).then(|| dy.det_atan2(dx))
        })
        .unwrap_or(0.0);
    let (mut carry, mut dirx, mut diry) = (0.0f32, 0.0f32, 0.0f32);
    let mut deferred: Vec<usize> = Vec::new();
    let mut segs: Vec<(Vec2, Vec2, f32)> = vec![(
        stroke.points[0],
        stroke.points[0],
        std::f32::consts::PI * d * d,
    )];
    segs.extend(stroke.points.windows(2).map(|w| {
        (
            w[0],
            w[1],
            2.0 * d * (w[1].x - w[0].x).det_hypot(w[1].y - w[0].y),
        )
    }));
    let nseg = segs.len();
    let zero_len = crate::types::stroke_length(stroke) <= 0.0;
    for (a, b, area) in segs {
        if zero_len && a == b && nseg > 1 {
            continue;
        }
        // One stream per segment: its seed names the stroke, its index in the
        // drawing and both endpoints, so appending a tail point leaves every
        // earlier segment's draws untouched, strokes that share a start diverge
        // from the first segment where they part, and two identical strokes in
        // one drawing never share a stream.
        // The bundle consumes one global RNG across strokes (`c3:8824`); a saved
        // drawing cannot replay that, so this reseed is the recorded replacement.
        let mut rng = super::rng::Rng::new(segment_seed(stroke, spacing, index, a, b));
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let mut facing = if dx == 0.0 && dy == 0.0 {
            None
        } else {
            dirx += dx;
            diry += dy;
            let mag = dirx.det_hypot(diry);
            if mag > 24.0 {
                dirx *= 24.0 / mag;
                diry *= 24.0 / mag;
            }
            (mag >= 6.0).then(|| diry.det_atan2(dirx))
        };
        if let Some(r) = facing {
            for i in deferred.drain(..) {
                out[i].1 = r + 0.3 * rng.tri();
            }
        }
        carry += area / unit_area;
        let m = carry.floor() as usize;
        if m == 0 {
            continue;
        }
        carry -= m as f32;
        for r in 0..m {
            if out.len() >= budget {
                return out;
            }
            let c = (r as f32 + rng.next_f32()) / m as f32;
            let anchor = Vec2 {
                x: a.x + dx * c,
                y: a.y + dy * c,
            };
            let pos = match place.as_deref_mut() {
                Some(fp) => match fp.place(anchor, &mut rng, d, spacing, radius) {
                    Some(p) => p,
                    None => continue,
                },
                None => {
                    let ang = rng.next_f32() * std::f32::consts::TAU;
                    let rad = d * rng.next_f32().sqrt();
                    Vec2 {
                        x: anchor.x + ang.det_cos() * rad,
                        y: anchor.y + ang.det_sin() * rad,
                    }
                }
            };
            let base = facing.unwrap_or(fallback);
            if facing.is_none() {
                deferred.push(out.len());
            }
            out.push((pos, base + 0.3 * rng.tri()));
        }
        let _ = &mut facing;
    }
    out
}

/// FNV-1a mix of one value into a running seed.
fn mix_seed(h: &mut u64, v: u64) {
    *h ^= v;
    *h = h.wrapping_mul(0x0000_0100_0000_01b3);
}

/// Stroke-wide part of a stream seed: the invariants shared by every segment.
/// Only the first point is mixed, so appending a tail point never moves it.
/// The stroke's drawing index is mixed too, and index 0 mixes nothing, so the
/// first stroke keeps the pre-index stream and a golden recorded before it
/// still describes that stroke.
fn stroke_seed(stroke: &Stroke, spacing: f32, index: usize) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    mix_seed(&mut h, stroke.width.to_bits() as u64);
    mix_seed(&mut h, spacing.to_bits() as u64);
    mix_seed(&mut h, stroke.brush as u64);
    if let Some(p) = stroke.points.first() {
        mix_seed(&mut h, p.x.to_bits() as u64);
        mix_seed(&mut h, p.y.to_bits() as u64);
    }
    if index != 0 {
        mix_seed(&mut h, index as u64);
    }
    h
}

/// One segment's stream seed: the stroke seed plus both endpoints. Two strokes that
/// share a prefix and an index draw the same stamps over that prefix and differ from
/// the first segment where they part; a stroke's own earlier segments are unchanged
/// when its tail grows, and a duplicated point (a zero-length segment) does not
/// perturb the stream of the segment that follows it.
fn segment_seed(stroke: &Stroke, spacing: f32, index: usize, a: Vec2, b: Vec2) -> u64 {
    let mut h = stroke_seed(stroke, spacing, index);
    mix_seed(&mut h, a.x.to_bits() as u64);
    mix_seed(&mut h, a.y.to_bits() as u64);
    mix_seed(&mut h, b.x.to_bits() as u64);
    mix_seed(&mut h, b.y.to_bits() as u64);
    h
}

/// Terrain walk: one stamp every `spacing`, starting at `spacing/2`, at most
/// `budget`, never past the stroke's length. See module doc for why terrain
/// does not use the unit walk.
pub fn spacing_stamp_points(stroke: &Stroke, spacing: f32, budget: usize) -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    if stroke.points.is_empty() || budget == 0 || spacing <= 0.0 {
        return out;
    }
    // A non-finite point would put a unit at NaN/Inf and poison every later
    // sample; there is no meaningful stamp for it.
    if stroke
        .points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return out;
    }
    let total_len = crate::types::stroke_length(stroke);
    // Squared distances can overflow f32 to infinity even between finite
    // points; walking that length would never return.
    if !total_len.is_finite() {
        return out;
    }
    let budget = budget.min(MAX_STAMPS);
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
        let seg = ((w[1].x - w[0].x).det_powi(2) + (w[1].y - w[0].y).det_powi(2)).sqrt();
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
        let seg = ((w[1].x - w[0].x).det_powi(2) + (w[1].y - w[0].y).det_powi(2)).sqrt();
        if acc + seg >= at {
            return (w[1].y - w[0].y).det_atan2(w[1].x - w[0].x);
        }
        acc += seg;
    }
    0.0
}

/// Team-battle placement (`:8901-8910` groupAt, `:6884-6886` teamAt): no
/// mirroring, positions and draw order unchanged; each stamp's team is by its
/// own x (`x < width/2` left). Normal mode keeps the caller's team wholesale.
pub fn spawn_units_team_split(drawing: &Drawing, width: f32) -> Vec<Unit> {
    spawn_units_impl(drawing, 0, Some(width), None)
}

pub fn spawn_units(drawing: &Drawing, team: u8) -> Vec<Unit> {
    spawn_units_impl(drawing, team, None, None)
}

/// One side's units with the field's placement search: what a battle uses, so
/// a stamp lands beside a wall instead of inside it and keeps clear of the
/// bodies already placed. One `place` shared across both sides means the second
/// army also avoids the first.
pub fn spawn_units_placed(
    drawing: &Drawing,
    team: u8,
    place: &mut super::spawn_place::FieldPlacement<'_>,
) -> Vec<Unit> {
    spawn_units_impl(drawing, team, None, Some(place))
}

fn spawn_units_impl(
    drawing: &Drawing,
    team: u8,
    split_width: Option<f32>,
    mut place: Option<&mut super::spawn_place::FieldPlacement<'_>>,
) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut id = 0u32;
    // The index is the stroke's position in the whole drawing, terrain strokes
    // included, so it matches what the editor preview passes for the same stroke.
    for (index, stroke) in drawing.strokes.iter().enumerate() {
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
        let count = stamp_budget(stroke, spacing);
        let stamps = match place.as_deref_mut() {
            Some(fp) => stamp_points_in_at(stroke, spacing, count, index, fp),
            None => stamp_points_at(stroke, spacing, count, index),
        };
        for (pt, dir) in stamps {
            let t = split_width.map_or(team, |w| u8::from(pt.x >= w * 0.5));
            super::spawn_unit::push_unit(&mut out, &mut id, t, stroke.brush as usize, pt, dir);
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
        let spacing = terrain::stamp_spacing(kind);
        let count = stamp_budget(stroke, spacing);
        // The painted body is the drawn brush's own radius, never smaller than
        // the kind's silhouette.
        let radius = stroke.width.max(terrain::terrain_radius(kind) * 0.5);
        for (pt, _) in spacing_stamp_points(stroke, spacing, count) {
            out.push(Terrain {
                kind,
                pos: pt,
                radius,
                hp: terrain::max_hp(kind),
                shape: terrain::shape_for(kind, radius),

                afloat: false,
            });
        }
    }
    out
}

#[cfg(test)]
#[path = "spawn_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "spawn_prefix_tests.rs"]
mod prefix_tests;
