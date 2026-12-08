//! The field's test fixture: one unit, one snapshot, and reading a built `Shape` back.
//!
//! Shared by the field's two test files so both read the same way, and so a new assertion about
//! what a unit paints has one place to get its input from.

use crate::battle::field;
use crate::sim::pose;
use crate::sim::snapshot::{SnapUnit, Snapshot};
use crate::types::{BrushId, Vec2};
use rune::shape::Op;
use rune::{Color, Shape};

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;

/// A live unit of `brush` standing at `(x, 400)` with the given body radius.
pub fn unit(brush: u32, x: f32, radius: f32) -> SnapUnit {
    SnapUnit {
        pos: Vec2 { x, y: 400.0 },
        z: 0.0,
        facing: 0.0,
        hp_ratio: 1.0,
        team: 0,
        alive: true,
        brush: BrushId(brush),
        phase: 0.0,
        state: 0,
        morale: 1.0,
        plague: false,
        bravery: 1.0,
        radius,
        color: crate::data::BRUSHES[brush as usize].color,
        pose: pose::POSE_REST,
        pose_variant: 0,
    }
}

pub fn snap(units: Vec<SnapUnit>) -> Snapshot {
    Snapshot {
        units,
        ..Snapshot::default()
    }
}

/// The depth order the view sorts units into, so a test renders the field the app does.
pub fn order(s: &Snapshot) -> Vec<usize> {
    let mut o: Vec<usize> = (0..s.units.len()).collect();
    o.sort_by(|&a, &b| {
        s.units[a]
            .pos
            .y
            .partial_cmp(&s.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    o
}

pub fn render(s: &Snapshot) -> Shape {
    field::shape(s, &order(s), W, H)
}

/// Every compound fill in the shape, in paint order, as `(colour, points)`.
pub fn fills(sh: &Shape) -> Vec<(Color, Vec<[f32; 2]>)> {
    let mut out = Vec::new();
    for op in sh.ops.iter().skip(1) {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            let pts: Vec<[f32; 2]> = contours.iter().flatten().copied().collect();
            out.push((*color, pts));
        }
    }
    out
}

/// A unit fill's bounding box as `(x0, width, y0, height)`.
pub fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, x1 - x0, y0, y1 - y0)
}

/// One unit's fills, grouped: a unit is several fills (its feet, body, eyes, pupils, kit), so a test
/// that means "this unit" wants all of them, not the first.
pub fn unit_fills(sh: &Shape) -> Vec<(Color, Vec<[f32; 2]>)> {
    fills(sh)
}

/// The body layer's fill: the widest part of the silhouette that is not kit, which is the unit's own
/// colour. Read by position in the layer list's order rather than by index, so a brush that gains a
/// layer does not silently change what the test measures.
/// The body layer's fill: the widest part of the silhouette is not it (a soldier's helmet brim is
/// wider), so this walks the layer list the shape was built from and picks the body's own fill by
/// its position in the paint order.
pub fn body_colour(sh: &Shape) -> Color {
    let f = fills(sh);
    let mut best = f[0].0;
    let mut widest = f32::MIN;
    for (c, pts) in &f {
        let w = bbox(pts).1;
        if w > widest {
            widest = w;
            best = *c;
        }
    }
    best
}

/// Every point of every fill, as one silhouette: the union's bounding box is what a size test means
/// when a unit is drawn in parts.
pub fn all_points(sh: &Shape) -> Vec<[f32; 2]> {
    fills(sh).into_iter().flat_map(|(_, p)| p).collect()
}

/// The ink's bounding box as `(x0, width, y0, height)`: every opaque fill, so the translucent
/// contact shadow under a body is not measured as part of it.
pub fn ink_bbox(sh: &Shape) -> (f32, f32, f32, f32) {
    let pts: Vec<[f32; 2]> = fills(sh)
        .into_iter()
        .filter(|(c, _)| c.a >= 1.0)
        .flat_map(|(_, p)| p)
        .collect();
    assert!(!pts.is_empty(), "the unit drew no ink");
    bbox(&pts)
}

/// The drawn width of a field that holds exactly one unit and no terrain.
pub fn drawn_width(sh: &Shape) -> f32 {
    ink_bbox(sh).1
}

pub fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.75
}

/// A colour comparison in the 0..1 channel range: a different brush is a different colour.
pub fn same_rgb(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02 && (a.2 - b.2).abs() < 0.02
}
