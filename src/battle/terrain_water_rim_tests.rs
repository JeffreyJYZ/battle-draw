//! The water rim: smoothstep arithmetic, band geometry and the op delta.

use super::*;
use crate::battle::terrain_cells::{Lattice, outline};
use crate::battle::terrain_contour::iso_lines;
use crate::battle::terrain_detail::smoothstep;
use crate::battle::terrain_water_union::WaterUnion;
use crate::sim::terrain_mask::WaterCells;
use crate::types::Vec2;
use rune::shape::Op;

/// A 9x9 radial field: wet coverage falls off, the depth channel crosses 0.5 at d=2.
fn cells() -> WaterCells {
    let n = 9u16;
    let (mut level, mut wet, mut deep) = (Vec::new(), Vec::new(), Vec::new());
    for r in 0..n {
        for c in 0..n {
            let d = ((c as f32 - 4.0).powi(2) + (r as f32 - 4.0).powi(2)).sqrt();
            level.push((1.0 - d / 5.0).clamp(0.0, 1.0));
            wet.push((1.5 - d * 0.3).clamp(0.0, 1.0));
            deep.push((0.9 - d * 0.2).clamp(0.0, 1.0));
        }
    }
    WaterCells {
        cols: n,
        rows: n,
        cell: 8.0,
        level,
        wet,
        deep,
        taint: Vec::new(),
        ripple: None,
    }
}

fn union() -> WaterUnion {
    let f = cells();
    WaterUnion {
        lat: Lattice::of(&f, Vec2 { x: 400.0, y: 400.0 }, 40.0),
        cells: f,
    }
}

fn strokes(sh: &Shape) -> Vec<(f32, rune::Color, Vec<[f32; 2]>)> {
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke {
                width,
                color,
                points,
                ..
            } => Some((*width, *color, points.clone())),
            _ => None,
        })
        .collect()
}

fn near(c: rune::Color, t: (f32, f32, f32)) -> bool {
    (c.r - t.0).abs() < 0.02 && (c.g - t.1).abs() < 0.02 && (c.b - t.2).abs() < 0.02
}

const DROP_INK: (f32, f32, f32) = (WATER_DEEP.0 * 0.8, WATER_DEEP.1 * 0.8, WATER_DEEP.2 * 0.8);

#[test]
fn four_bands_sample_the_1_4px_smoothstep() {
    assert_eq!(RAMP, 1.4);
    assert_eq!(BAND_W, 0.35);
    let centres = [0.175, 0.525, 0.875, 1.225];
    assert_eq!(SHORE_BANDS.map(|(d, _)| d), centres);
    assert_eq!(DROP_BANDS.map(|(d, _)| d), centres);
    let check = |bands: [(f32, f32); 4], peak: f32| {
        for (d, a) in bands {
            let want = peak * (1.0 - smoothstep(0.0, RAMP, d));
            assert!(
                (a - want).abs() <= 0.0005,
                "d={d}: alpha {a} is not the sampled smoothstep {want}"
            );
        }
    };
    check(SHORE_BANDS, 0.8);
    check(DROP_BANDS, 0.6);
}

#[test]
fn the_shore_is_four_wobbled_bands_at_the_pinned_alphas() {
    let u = union();
    let outer = outline(&u.cells, &u.lat);
    let mut sh = Shape::new();
    for l in &outer {
        shore(&mut sh, l);
    }
    let ss: Vec<_> = strokes(&sh)
        .into_iter()
        .filter(|(_, c, _)| near(*c, RIM))
        .collect();
    assert_eq!(ss.len(), 4, "the shore drew {} bands, not four", ss.len());
    let src = &outer[0];
    for ((w, c, pts), (d, a)) in ss.iter().zip(SHORE_BANDS) {
        assert_eq!(*w, BAND_W, "a shore band is {w} px, not {BAND_W}");
        assert_eq!(c.a, a, "a band at {d} px has alpha {}, not {a}", c.a);
        assert_eq!(pts.len(), 49, "a band changed the shore's sample count");
        for (i, p) in pts.iter().enumerate() {
            let k = i * src.len() / 48;
            let s = src[k.min(src.len() - 1)];
            let inset = wobble(s[0], s[1]) + d;
            let dist = (p[0] - s[0]).hypot(p[1] - s[1]);
            assert!(
                (dist - inset).abs() < 0.02,
                "a band at {d} px sits {dist:.3} px in, not {inset:.3}"
            );
        }
    }
}

#[test]
fn the_drop_is_eight_bands_at_both_sides_of_the_contour() {
    let u = union();
    let lines = iso_lines(&u.cells.deep, &u.lat, 0.5);
    let mut sh = Shape::new();
    for l in &lines {
        drop(&mut sh, l);
    }
    let ds: Vec<_> = strokes(&sh)
        .into_iter()
        .filter(|(_, c, _)| near(*c, DROP_INK))
        .collect();
    assert_eq!(ds.len(), 8, "the drop drew {} bands, not eight", ds.len());
    let expected: Vec<(f32, f32)> = DROP_BANDS
        .iter()
        .flat_map(|(d, a)| [(*d, *a), (*d, *a)])
        .collect();
    let contour = &lines[0];
    for ((w, c, pts), (d, a)) in ds.iter().zip(expected) {
        assert_eq!(*w, BAND_W, "a drop band is {w} px, not {BAND_W}");
        assert_eq!(c.a, a, "a drop band at {d} px has alpha {}, not {a}", c.a);
        let dist = (pts[0][0] - contour[0][0]).hypot(pts[0][1] - contour[0][1]);
        assert!(
            (dist - d).abs() < 0.02,
            "a drop band at {d} px sits {dist:.3} px from the contour"
        );
    }
}

#[test]
fn the_bands_add_ten_ops_to_a_one_ring_field() {
    let u = union();
    let rims = outline(&u.cells, &u.lat);
    let lines = iso_lines(&u.cells.deep, &u.lat, 0.5);
    let mut banded = Shape::new();
    for l in &rims {
        shore(&mut banded, l);
    }
    for l in &lines {
        drop(&mut banded, l);
    }
    // The old flat draw: one inset stroke per rim loop and one stroke per depth contour.
    let mut flat = Shape::new();
    for outer in &rims {
        let (mut mx, mut my) = (0.0, 0.0);
        for p in outer {
            mx += p[0];
            my += p[1];
        }
        let c = [mx / outer.len() as f32, my / outer.len() as f32];
        let mut rim = Vec::with_capacity(49);
        for i in 0..=48 {
            let s = outer[(i * outer.len() / 48).min(outer.len() - 1)];
            let (dx, dy) = (s[0] - c[0], s[1] - c[1]);
            let len = dx.hypot(dy).max(0.01);
            let k = (len - (1.0 + wobble(s[0], s[1]))).max(0.0) / len;
            rim.push([c[0] + dx * k, c[1] + dy * k]);
        }
        line(&mut flat, &rim, 1.0, lit(RIM, 1.0, 0.8));
    }
    for l in &lines {
        line(&mut flat, l, 1.0, lit(WATER_DEEP, 0.8, 1.0));
    }
    assert_eq!((rims.len(), lines.len()), (1, 1), "fixture changed shape");
    assert_eq!(
        banded.ops.len() - flat.ops.len(),
        3 * rims.len() + 7 * lines.len(),
        "the rim and drop did not add 3 and 7 ops"
    );
    assert_eq!(banded.ops.len() - flat.ops.len(), 10);
}
