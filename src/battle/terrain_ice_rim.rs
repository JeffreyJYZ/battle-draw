//! The ice sheet's rim: the bundle's inward smoothstep as four inset strokes.
//!
//! `ice.frag` (`c3:22224`) mixes to `vec3(0.5, 0.7, 0.84)` by
//! `0.75 * (1 - smoothstep(0, 1.6 * fw, d))` over the 1.6 px just inside the sheet edge.
//! Rune strokes take a flat colour and follow a supplied polyline, so the ramp is sampled at
//! the centres of four 0.4 px bands and each band strokes the contour pulled in by that centre
//! distance. The bands do not overlap, so each carries its own alpha directly instead of a
//! stacked composite.

use super::super::terrain_detail::{alpha, line};
use rune::Shape;

/// The shader's rim ink, `vec3(0.5, 0.7, 0.84)`.
const RIM: (f32, f32, f32) = (0.5, 0.7, 0.84);

/// Four 0.4 px bands tile the shader's 1.6 px rim. Each pair is the band centre's distance
/// inside the edge and `0.75 * (1 - smoothstep(0, 1.6, d))` sampled there.
pub const BANDS: [(f32, f32); 4] = [(0.2, 0.718), (0.6, 0.513), (1.0, 0.237), (1.4, 0.032)];
/// Band width, px: four of these span the shader's 1.6 px rim.
pub const BAND_W: f32 = 0.4;

/// Pull a closed contour inward by `d` px along each vertex's inner bisector. Rune has no
/// contour inset; the miter keeps neighbouring offset edges meeting at the same distance.
pub(super) fn inset(loop_: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let n = loop_.len();
    if n < 3 {
        return loop_.to_vec();
    }
    let mut twice_area = 0.0;
    for (a, b) in loop_
        .iter()
        .zip(loop_.iter().skip(1).chain(loop_.iter().take(1)))
    {
        twice_area += a[0] * b[1] - b[0] * a[1];
    }
    let sign = if twice_area >= 0.0 { 1.0 } else { -1.0 };
    let inward = |a: [f32; 2], b: [f32; 2]| {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy).max(1e-6);
        [sign * -dy / len, sign * dx / len]
    };
    (0..n)
        .map(|i| {
            let p = loop_[i];
            let n1 = inward(loop_[(i + n - 1) % n], p);
            let n2 = inward(p, loop_[(i + 1) % n]);
            let bx = n1[0] + n2[0];
            let by = n1[1] + n2[1];
            let bl = bx.hypot(by);
            if bl < 1e-6 {
                return p;
            }
            let m = [bx / bl, by / bl];
            let cos = (m[0] * n1[0] + m[1] * n1[1]).max(0.5);
            let k = (d / cos).min(d * 2.0);
            [p[0] + m[0] * k, p[1] + m[1] * k]
        })
        .collect()
}

/// The rim's four bands, drawn after the sheet's fill so none of them is covered.
pub fn draw(sh: &mut Shape, outer: &[[f32; 2]]) {
    for (d, a) in BANDS {
        let band = inset(outer, d);
        line(sh, &band, BAND_W, alpha(RIM, a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::terrain_detail::{inside, mask};
    use crate::sim::snapshot::SnapTerrain;
    use crate::sim::terrain_ice::IceSheet;
    use crate::types::{BrushId, Vec2};
    use rune::shape::Op;

    const BRUSH: BrushId = BrushId(24);
    const QUAD: f32 = 80.0;

    fn sheet() -> SnapTerrain {
        SnapTerrain {
            kind: 2,
            pos: Vec2 { x: 400.0, y: 400.0 },
            radius: 120.0,
            ice: Some(IceSheet {
                crack: 0.0,
                lake: false,
            }),
            ..SnapTerrain::default()
        }
    }

    fn draw_sheet(rim_on: bool) -> Shape {
        let mut sh = Shape::new();
        super::super::draw(&mut sh, BRUSH, &sheet(), QUAD, None, rim_on);
        sh
    }

    fn near(c: rune::Color, t: (f32, f32, f32)) -> bool {
        (c.r - t.0).abs() < 0.02 && (c.g - t.1).abs() < 0.02 && (c.b - t.2).abs() < 0.02
    }

    #[test]
    fn four_bands_pin_the_smoothstep_at_half_pixel_centres() {
        assert_eq!(BANDS.map(|(d, _)| d), [0.2, 0.6, 1.0, 1.4]);
        assert_eq!(BAND_W, 0.4);
        for (d, a) in BANDS {
            let t = (d / 1.6).clamp(0.0, 1.0);
            let expect = 0.75 * (1.0 - t * t * (3.0 - 2.0 * t));
            assert!(
                (a - expect).abs() <= 0.0005,
                "d={d}: alpha {a} is not the sampled smoothstep {expect}"
            );
        }
    }

    #[test]
    fn the_rim_is_four_inset_ops_at_the_pinned_alphas() {
        let on = draw_sheet(true);
        let off = draw_sheet(false);
        assert_eq!(on.ops.len() - off.ops.len(), 4, "the rim is not four ops");
        let strokes: Vec<(f32, rune::Color, Vec<[f32; 2]>)> = on
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Stroke {
                    width,
                    color,
                    points,
                    ..
                } if near(*color, RIM) => Some((*width, *color, points.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(strokes.len(), 4, "the sheet did not draw four rim bands");
        let outer = mask(BRUSH, sheet().pos, QUAD)
            .into_iter()
            .next()
            .expect("no ice sheet outline");
        for ((w, c, pts), (d, a)) in strokes.iter().zip(BANDS) {
            assert_eq!(*w, BAND_W, "a rim band is {w} px wide, not {BAND_W}");
            assert_eq!(c.a, a, "a band at {d} px has alpha {}, not {a}", c.a);
            assert_eq!(pts.len(), outer.len(), "a rim band changed the contour");
            for (p, q) in pts.iter().zip(&outer) {
                let dist = (p[0] - q[0]).hypot(p[1] - q[1]);
                assert!(
                    dist >= d - 0.01 && dist <= d * 2.0 + 0.01,
                    "a band at {d} px moved a vertex {dist:.3} px"
                );
                assert!(
                    inside(std::slice::from_ref(&outer), *p),
                    "a rim band sits outside the sheet"
                );
            }
        }
    }
}
