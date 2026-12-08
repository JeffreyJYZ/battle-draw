//! Ripple lighting: the shader's slope term and the two-band mix it drives.

use super::*;
use crate::battle::terrain_cells::Lattice;
use crate::sim::terrain_mask::{RippleView, WaterCells};
use rune::Shape;
use rune::shape::Op;

fn view(f: impl Fn(f32, f32) -> f32) -> RippleView {
    let (cols, rows, cell) = (32usize, 32usize, 3.0f32);
    let mut height = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            height.push(f((c as f32 + 0.5) * cell, (r as f32 + 0.5) * cell));
        }
    }
    RippleView {
        x0: 0.0,
        y0: 0.0,
        cols,
        rows,
        cell,
        height,
    }
}

fn wet_lattice() -> (Lattice, WaterCells) {
    let n = 32usize;
    (
        Lattice {
            x0: 0.0,
            y0: 0.0,
            cell: 3.0,
            cols: n,
            rows: n,
        },
        WaterCells {
            cols: n as u16,
            rows: n as u16,
            cell: 3.0,
            level: vec![1.0; n * n],
            wet: vec![1.0; n * n],
            deep: vec![0.0; n * n],
            taint: Vec::new(),
            ripple: None,
        },
    )
}

/// Every filled cell's centre and colour.
fn fills(sh: &Shape) -> Vec<([f32; 2], rune::Color)> {
    let mut out = Vec::new();
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            for c in contours {
                let n = c.len() as f32;
                let x = c.iter().map(|p| p[0]).sum::<f32>() / n;
                let y = c.iter().map(|p| p[1]).sum::<f32>() / n;
                out.push(([x, y], *color));
            }
        }
    }
    out
}

/// The centres of the crest cells (the white fill).
fn crests(sh: &Shape) -> Vec<[f32; 2]> {
    fills(sh)
        .into_iter()
        .filter(|(_, c)| c.r > 0.9 && c.a > 0.0)
        .map(|(p, _)| p)
        .collect()
}

fn drawn(v: &RippleView) -> Shape {
    let (lat, cells) = wet_lattice();
    let mut sh = Shape::new();
    bands(&mut sh, &lat, &cells, v);
    sh
}

#[test]
fn ripple_light_is_the_slopes_dot_with_the_light_direction() {
    // Rising along +x: hr > hl, hu == hd, so light = (hr - hl) * -0.6 / 1.5 < 0.
    assert!(ripple_light(&view(|x, _| x), 48.0, 48.0) < 0.0);
    // Rising along +y lights the other term the same way.
    assert!(ripple_light(&view(|_, y| y), 48.0, 48.0) < 0.0);
    // Falling along +x flips the sign: the crest faces the light.
    assert!(ripple_light(&view(|x, _| -x), 48.0, 48.0) > 0.0);
    // Flat is zero.
    assert_eq!(ripple_light(&view(|_, _| 1.0), 48.0, 48.0), 0.0);
}

fn bump(cx: f32, cy: f32) -> RippleView {
    view(move |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        6.0 * (-(dx * dx + dy * dy) / 50.0).exp()
    })
}

#[test]
fn the_crest_follows_the_height_field() {
    // Every drawn cell sits where its own light is in a drawn band, never on a fixed arc.
    let sh = drawn(&bump(48.0, 48.0));
    let f = fills(&sh);
    assert!(!f.is_empty(), "a bump drew no crest or shade");
    for (p, _) in &f {
        let l = ripple_light(&bump(48.0, 48.0), p[0], p[1]);
        assert!(
            crest_mix(l) > 0.02 || shade_mix(l) > 0.02,
            "a fill at light {l:.3} is in no band"
        );
    }
    // Moving the bump moves the crest with it.
    let mean = |v: Vec<[f32; 2]>| v.iter().map(|p| p[0]).sum::<f32>() / v.len().max(1) as f32;
    let (a, b) = (crests(&sh), crests(&drawn(&bump(72.0, 48.0))));
    assert!(!a.is_empty() && !b.is_empty(), "no crest at one position");
    assert!(
        (mean(a) - 48.0).abs() < 16.0 && (mean(b) - 72.0).abs() < 16.0,
        "the crest did not follow the bump"
    );
}

#[test]
fn a_flat_field_draws_no_ripple_bands() {
    assert!(
        fills(&drawn(&view(|_, _| 0.0))).is_empty(),
        "a flat field drew bands"
    );
}
