//! Test helpers for the terrain chip tests: rasterise a chip shape at pixel centres and
//! measure its fills, so assertions read the painted shape, not a flag.

use super::super::tint::linear_to_srgb;
use super::Pt;
use rune::Shape;
use rune::shape::Op;

pub(crate) const TILE: (f32, f32) = (crate::ui::theme::CHIP_W, crate::ui::theme::CHIP_H);
pub(crate) type Rgb = (f32, f32, f32);

pub(crate) fn srgb(c: rune::Color) -> Rgb {
    (
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
    )
}

pub(crate) fn inside(pts: &[Pt], p: Pt) -> bool {
    let mut odd = false;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            odd = !odd;
        }
    }
    odd
}

pub(crate) fn seg_dist(p: Pt, a: Pt, b: Pt) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 <= 0.0 {
        0.0
    } else {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    };
    let (qx, qy) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    (qx * qx + qy * qy).sqrt()
}

/// Rasterise `sh` at pixel centres, skipping its first op when `field` (the chip tile).
pub(crate) fn raster(sh: &Shape, w: usize, h: usize, field: bool) -> Vec<Option<Rgb>> {
    let mut grid = vec![None; w * h];
    for (idx, op) in sh.ops.iter().enumerate() {
        if field && idx == 0 {
            continue;
        }
        let mut paint = |p: Pt, c: Rgb| {
            let (x, y) = (p[0] as i32, p[1] as i32);
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                grid[y as usize * w + x as usize] = Some(c);
            }
        };
        match op {
            Op::Fill { points, color, .. } => {
                for y in 0..h {
                    for x in 0..w {
                        if inside(points, [x as f32 + 0.5, y as f32 + 0.5]) {
                            paint([x as f32, y as f32], srgb(*color));
                        }
                    }
                }
            }
            Op::FillCompound {
                contours, color, ..
            } => {
                for y in 0..h {
                    for x in 0..w {
                        let p = [x as f32 + 0.5, y as f32 + 0.5];
                        if contours.iter().filter(|c| inside(c, p)).count() % 2 == 1 {
                            paint([x as f32, y as f32], srgb(*color));
                        }
                    }
                }
            }
            Op::Stroke {
                points,
                closed,
                width,
                color,
                ..
            } => {
                let reach = width * 0.5;
                let n = if *closed {
                    points.len()
                } else {
                    points.len().saturating_sub(1)
                };
                for y in 0..h {
                    for x in 0..w {
                        let p = [x as f32 + 0.5, y as f32 + 0.5];
                        if (0..n).any(|i| {
                            seg_dist(p, points[i], points[(i + 1) % points.len()]) <= reach
                        }) {
                            paint([x as f32, y as f32], srgb(*color));
                        }
                    }
                }
            }
            Op::Rect { rect, color, .. } => {
                for y in rect[1] as usize..(rect[1] + rect[3]) as usize {
                    for x in rect[0] as usize..(rect[0] + rect[2]) as usize {
                        paint([x as f32, y as f32], srgb(*color));
                    }
                }
            }
            _ => {}
        }
    }
    grid
}

pub(crate) fn bbox(grid: &[Option<Rgb>], w: usize, _h: usize) -> (f32, f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (i, c) in grid.iter().enumerate() {
        if c.is_some() {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    assert!(x0 <= x1, "nothing painted");
    (x0, y0, x1 - x0 + 1.0, y1 - y0 + 1.0)
}

pub(crate) fn area_centroid(pts: &[Pt]) -> (f32, Pt) {
    let mut a = 0.0;
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        let cross = p[0] * q[1] - q[0] * p[1];
        a += cross;
        cx += (p[0] + q[0]) * cross;
        cy += (p[1] + q[1]) * cross;
    }
    let a = a * 0.5;
    if a.abs() < 1e-6 {
        return (0.0, [0.0, 0.0]);
    }
    (a.abs(), [cx / (6.0 * a), cy / (6.0 * a)])
}

/// `(area, srgb, centroid)` per fill op, largest first; `skip` drops the chip field op.
pub(crate) fn fills(sh: &Shape) -> Vec<(f32, Rgb, Pt)> {
    fills_from(sh, true)
}

pub(crate) fn fills_from(sh: &Shape, skip: bool) -> Vec<(f32, Rgb, Pt)> {
    let mut v = Vec::new();
    for (idx, op) in sh.ops.iter().enumerate() {
        if skip && idx == 0 {
            continue;
        }
        match op {
            Op::Fill { points, color, .. } => {
                let (a, c) = area_centroid(points);
                v.push((a, srgb(*color), c));
            }
            Op::FillCompound {
                contours, color, ..
            } => {
                let (mut a, mut c) = (0.0, [0.0, 0.0]);
                for ct in contours {
                    let (aa, cc) = area_centroid(ct);
                    a += aa;
                    c[0] += cc[0] * aa;
                    c[1] += cc[1] * aa;
                }
                if a > 0.0 {
                    c = [c[0] / a, c[1] / a];
                }
                v.push((a, srgb(*color), c));
            }
            Op::Rect { rect, color, .. } => v.push((
                rect[2] * rect[3],
                srgb(*color),
                [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5],
            )),
            _ => {}
        }
    }
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    v
}
