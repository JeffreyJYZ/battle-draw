//! The tests' own view of the geometry file: one brush's row, its layers, and a built `Shape` read
//! back as `(colour, points)` per fill.
//!
//! Shared by the layers test files so all of them read a draw the same way, which is what makes
//! "the eye is a separate fill" and "the phases differ" checkable against one another.

#![allow(dead_code)]

use crate::types::Vec2;
use crate::visuals::tests::data::{Row, rows};
use rune::shape::Op;

/// The reference's own colours (`c3e6031.pretty.js` `u_palette`, `:20201`-`:20211`).
pub const IVORY: (f32, f32, f32) = (0.984, 0.98, 0.965);
pub const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);

pub fn same(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02 && (a.2 - b.2).abs() < 0.02
}

/// A palette triple as the test's own tuple.
pub fn t3(a: [f32; 3]) -> (f32, f32, f32) {
    (a[0], a[1], a[2])
}

/// The brush's row as the generator wrote it.
pub fn row(name: &str) -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no brush {name}"))
}

/// A brush's layers with the given tag.
pub fn layers_of<'a>(row: &'a Row, tag: &str) -> Vec<&'a crate::visuals::tests::data::RowLayer> {
    row.layers.iter().filter(|l| l.tag == tag).collect()
}

/// Every flat fill in a built shape, in paint order, as `(colour, points)`.
///
/// A gradient fill is reported separately by [`gradients`]: the only one is `beanBody`'s shading
/// wash, which is an overlay *over* the body rather than the body's own colour.
pub fn fills(sh: &rune::Shape) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    let mut out = Vec::new();
    for op in sh.ops.iter().skip(1) {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            out.push((*color, contours.iter().flatten().copied().collect()));
        }
    }
    out
}

/// Every gradient fill in a built shape, as `(its stops, points)`: the body's shading wash.
type Gradient = (Vec<(f32, rune::Color)>, Vec<[f32; 2]>);

pub fn gradients(sh: &rune::Shape) -> Vec<Gradient> {
    let mut out = Vec::new();
    for op in sh.ops.iter() {
        if let Op::FillCompoundGradient {
            contours, gradient, ..
        } = op
        {
            out.push((
                sh.gradient(*gradient).stops().to_vec(),
                contours.iter().flatten().copied().collect(),
            ));
        }
    }
    out
}

/// Every op in a built shape, including the background rect.
pub fn ops_of(sh: &rune::Shape) -> Vec<&Op> {
    sh.ops.iter().collect()
}

/// A built shape's `(ops, fills, points)`: every stroke's points and every fill contour's.
pub fn counts(sh: &rune::Shape) -> (usize, usize, usize) {
    let (mut fills, mut points) = (0usize, 0usize);
    for op in &sh.ops {
        match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                fills += 1;
                points += contours.iter().map(Vec::len).sum::<usize>();
            }
            Op::Stroke { points: pts, .. } => points += pts.len(),
            _ => {}
        }
    }
    (sh.ops.len(), fills, points)
}

/// Draw one brush at a fixed spot, its feet on `feet`, so two draws differ only in what changes.
pub fn draw(brush: u32, feet: Vec2, step: crate::visuals::Step) -> rune::Shape {
    draw_at(brush, feet, 26.0, step)
}

/// The same draw at a chosen quad width, so the ink rim's radius scaling can be held.
pub fn draw_at(brush: u32, feet: Vec2, quad: f32, step: crate::visuals::Step) -> rune::Shape {
    draw_moved(brush, feet, quad, step, crate::visuals::Motion::REST)
}

/// The same draw with the sway and face channels set, so a test can hold one part's motion.
pub fn draw_moved(
    brush: u32,
    feet: Vec2,
    quad: f32,
    step: crate::visuals::Step,
    motion: crate::visuals::Motion,
) -> rune::Shape {
    let mut sh = rune::Shape::new();
    crate::visuals::draw_unit_pose(
        &mut sh,
        crate::types::BrushId(brush),
        crate::visuals::Pose::Rest,
        feet,
        0.0,
        quad,
        (0.5, 0.5, 0.5),
        step,
        motion,
    );
    sh
}

/// A bounding box as `(x0, y0, x1, y1)`.
pub fn bbox(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    (x0, y0, x1, y1)
}
