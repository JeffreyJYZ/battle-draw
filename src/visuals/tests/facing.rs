//! A unit facing left is the right-facing unit mirrored, never rotated a half turn.
//! `Frame` once turned a layer by its heading (PI: helmet under the face; PI/2: on
//! its side). The reference mirrors by the heading's sign (`size.x *= facing`, an
//! Int8, `c3e6031.pretty.js:27693`) and turns only by the fall angle. These tests
//! rasterise one brush at both facings on a grid symmetric about the feet and
//! compare ink: vertical extent and mass unchanged, column profile reversed.

use crate::types::Vec2;
use rune::shape::Op;

const FEET: Vec2 = Vec2 { x: 400.0, y: 400.0 };
const QUAD: f32 = 120.0;
/// Boar: snout at one end, tail at the other, so a mirror is measurable.
const BRUSH_BOAR: u32 = 8;

fn draw(facing: f32) -> rune::Shape {
    let mut sh = rune::Shape::new();
    crate::visuals::draw_unit_pose(
        &mut sh,
        crate::types::BrushId(BRUSH_BOAR),
        crate::visuals::Pose::Rest,
        FEET,
        facing,
        QUAD,
        (0.5, 0.5, 0.5),
        crate::visuals::Step::Left,
        crate::visuals::Motion::REST,
    );
    sh
}

/// Every fill's contours in one shape, strokes left out: the ink the fills lay down.
fn fill_contours(sh: &rune::Shape) -> Vec<Vec<Vec<[f32; 2]>>> {
    let mut out = Vec::new();
    for op in &sh.ops {
        match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                out.push(contours.clone())
            }
            _ => {}
        }
    }
    out
}

fn inside(contours: &[Vec<[f32; 2]>], x: f32, y: f32) -> bool {
    // Even-odd over every contour of the fill, the rule the fill itself paints by.
    let mut hit = false;
    for c in contours {
        // Every edge, the closing one included: a ray cast that skips it counts the
        // two facings differently, mirror or not.
        for i in 0..c.len() {
            let a = c[i];
            let b = c[(i + 1) % c.len()];
            let (x1, y1, x2, y2) = (a[0], a[1], b[0], b[1]);
            if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
                hit = !hit;
            }
        }
    }
    hit
}

/// A grid of cells `step` points across, symmetric about the feet in x so cell `c`
/// mirrors exactly to cell `cols - 1 - c`, plus the ink mask of `fills` in it.
struct Grid {
    cols: usize,
    rows: usize,
    x0: f32,
    y0: f32,
}

impl Grid {
    fn mask(&self, fills: &[Vec<Vec<[f32; 2]>>]) -> Vec<bool> {
        let mut mask = vec![false; self.cols * self.rows];
        for r in 0..self.rows {
            let y = self.y0 + r as f32 + 0.5;
            for c in 0..self.cols {
                let x = self.x0 + c as f32 + 0.5;
                mask[r * self.cols + c] = fills.iter().any(|f| inside(f, x, y));
            }
        }
        mask
    }
    /// Vertical extent, mean ink row (where the mass sits), and ink per column.
    fn stats(&self, mask: &[bool]) -> ((usize, usize), f64, Vec<usize>) {
        let (mut top, mut bottom) = (self.rows, 0);
        let (mut cols, mut sum, mut n) = (vec![0usize; self.cols], 0.0f64, 0.0f64);
        for (i, &ink) in mask.iter().enumerate() {
            if ink {
                let (r, c) = (i / self.cols, i % self.cols);
                top = top.min(r);
                bottom = bottom.max(r);
                cols[c] += 1;
                sum += r as f64;
                n += 1.0;
            }
        }
        ((top, bottom), sum / n.max(1.0), cols)
    }
}

fn grid_for(a: &rune::Shape, b: &rune::Shape) -> Grid {
    let (mut half, mut top, mut bottom) = (0.0f32, f32::MAX, f32::MIN);
    for sh in [a, b] {
        for f in fill_contours(sh) {
            for c in f {
                for p in c {
                    half = half.max((p[0] - FEET.x).abs());
                    top = top.min(p[1]);
                    bottom = bottom.max(p[1]);
                }
            }
        }
    }
    let half = half.ceil() + 2.0;
    Grid {
        cols: (2.0 * half) as usize,
        rows: ((bottom - top).ceil() + 4.0) as usize,
        x0: FEET.x - half,
        y0: top - 2.0,
    }
}

#[test]
fn facing_left_is_facing_right_mirrored_not_rotated() {
    let right = draw(0.0);
    let left = draw(std::f32::consts::PI);
    let g = grid_for(&right, &left);
    let rm = g.mask(&fill_contours(&right));
    let lm = g.mask(&fill_contours(&left));
    assert!(rm.iter().any(|&i| i), "the right-facing boar drew no ink");

    // Vertical order preserved: same ink rows, same centre of mass.
    let (er, dr, cr) = g.stats(&rm);
    let (el, dl, cl) = g.stats(&lm);
    assert_eq!(
        er, el,
        "facing left moved the vertical extent: the helmet left the top"
    );
    assert!(
        (dr - dl).abs() < 1.0,
        "facing left moved the mass: right {dr:.1}, left {dl:.1}"
    );

    // Horizontal profile reversed: each column's ink matches its mirror column.
    let reversed_diff: usize = (0..g.cols)
        .map(|c| cr[c].abs_diff(cl[g.cols - 1 - c]))
        .sum();
    let same_diff: usize = (0..g.cols).map(|c| cr[c].abs_diff(cl[c])).sum();
    let ink: usize = cr.iter().sum();
    assert!(
        reversed_diff * 100 <= ink * 2,
        "left columns are not the right columns reversed: {reversed_diff} cells off of {ink}"
    );
    // The reversal is real, not a symmetric brush passing either way.
    assert!(
        same_diff * 10 > ink,
        "columns match unmirrored too ({same_diff} of {ink})"
    );
    assert!(
        reversed_diff < same_diff,
        "mirrored profile must beat the direct one"
    );
}

#[test]
fn a_vertical_heading_stays_upright() {
    // Heading straight up or down once lay the unit on its side. Now any heading is
    // upright, mirrored only by its sign: the extent and ink count stay the right's.
    let right = draw(0.0);
    let up = draw(std::f32::consts::FRAC_PI_2);
    let g = grid_for(&right, &up);
    let rm = g.mask(&fill_contours(&right));
    let um = g.mask(&fill_contours(&up));
    let (er, _, _) = g.stats(&rm);
    let (eu, _, _) = g.stats(&um);
    assert_eq!(er, eu, "a vertical heading changed the vertical extent");
    let (nr, nu) = (
        rm.iter().filter(|&&i| i).count(),
        um.iter().filter(|&&i| i).count(),
    );
    assert!(
        nr.abs_diff(nu) * 100 <= nr * 2,
        "a vertical heading changed the ink: {nr} vs {nu}"
    );
}
