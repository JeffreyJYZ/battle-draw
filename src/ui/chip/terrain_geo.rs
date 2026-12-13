//! Shared geometry for the terrain chip painters: normalised points in the art box mapped
//! to tile points, fills and inked strokes in fixed reference colours.

use super::super::tint::srgb_to_linear;
use super::{Pt, Srgb};
use rune::shape::LineCap;
use rune::{Color, Shape};

pub(super) const INK: Srgb = (29.0 / 255.0, 26.0 / 255.0, 34.0 / 255.0);

fn col(c: Srgb) -> Color {
    Color {
        r: srgb_to_linear(c.0),
        g: srgb_to_linear(c.1),
        b: srgb_to_linear(c.2),
        a: 1.0,
    }
}

fn pt(b: (f32, f32, f32), u: f32, v: f32) -> Pt {
    [b.0 + u * b.2, b.1 + v * b.2]
}

fn map(b: (f32, f32, f32), pts: &[Pt]) -> Vec<Pt> {
    pts.iter().map(|&p| pt(b, p[0], p[1])).collect()
}

pub(super) fn fill(sh: &mut Shape, b: (f32, f32, f32), pts: &[Pt], c: Srgb) {
    *sh = std::mem::take(sh).fill(map(b, pts), col(c));
}

pub(super) fn stroke(
    sh: &mut Shape,
    b: (f32, f32, f32),
    pts: &[Pt],
    closed: bool,
    w: f32,
    c: Srgb,
) {
    let mut v = map(b, pts);
    if closed {
        if let Some(f) = v.first().copied() {
            v.push(f);
        }
    }
    *sh = std::mem::take(sh).stroke_with(v, closed, w, LineCap::Round, col(c));
}

pub(super) fn ink_w(b: (f32, f32, f32)) -> f32 {
    (b.2 * 0.045).clamp(0.8, 2.0)
}

pub(super) fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, n: usize) -> Vec<Pt> {
    (0..n)
        .map(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / n as f32;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

pub(super) fn rounded_rect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Vec<Pt> {
    let corners = [
        (x1 - r, y0 + r, -90.0),
        (x1 - r, y1 - r, 0.0),
        (x0 + r, y1 - r, 90.0),
        (x0 + r, y0 + r, 180.0),
    ];
    let mut pts = Vec::new();
    for &(cx, cy, start) in &corners {
        for i in 0..=4 {
            let a = (start + i as f32 * 90.0 / 4.0).to_radians();
            pts.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    pts
}

pub(super) fn curve(p0: Pt, p1: Pt, p2: Pt, n: usize) -> Vec<Pt> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            [
                u * u * p0[0] + 2.0 * u * t * p1[0] + t * t * p2[0],
                u * u * p0[1] + 2.0 * u * t * p1[1] + t * t * p2[1],
            ]
        })
        .collect()
}
