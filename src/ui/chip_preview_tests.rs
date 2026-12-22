//! An ASCII preview of the layered chip, printed when `DUMP_CHIPS=1`.
//!
//! A lane that cannot see images reads the unit's own fills and rims here: one character per
//! pixel of the tile, with a legend mapping each character to its linear colour and sRGB hex.
//! The classes are coarse on purpose (blue, green, warm, neutral, white, dark), which is enough
//! to tell a helmeted figure with eyes from a blob.

use crate::data::BRUSHES;
use crate::ui::chip::chip_shape;
use crate::ui::theme::{CHIP_H, CHIP_W};
use rune::Color;
use rune::shape::Op;

fn srgb(v: f32) -> f32 {
    super::super::tint::linear_to_srgb(v).clamp(0.0, 1.0)
}

fn hex(c: Color) -> String {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (srgb(v) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn same(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 1e-3 && (a.g - b.g).abs() < 1e-3 && (a.b - b.b).abs() < 1e-3
}

/// The coarse colour class a fill paints in.
fn class(c: Color) -> char {
    let s = [c.r, c.g, c.b].map(srgb);
    let max = s.iter().cloned().fold(0.0, f32::max);
    let min = s.iter().cloned().fold(1.0, f32::min);
    if max < 0.5 && max - min < 0.12 {
        '#'
    } else if max - min < 0.10 {
        if max > 0.85 { 'w' } else { 'n' }
    } else if s[0] >= s[1] && s[0] >= s[2] {
        if s[1] > s[2] { 'o' } else { 'm' }
    } else if s[1] >= s[0] && s[1] >= s[2] {
        'g'
    } else {
        'b'
    }
}

/// Even-odd containment across every contour of one compound fill.
fn inside(contours: &[Vec<[f32; 2]>], p: [f32; 2]) -> bool {
    let mut odd = false;
    for c in contours {
        for i in 0..c.len() {
            let (a, b) = (c[i], c[(i + 1) % c.len()]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                odd = !odd;
            }
        }
    }
    odd
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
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

fn fill(grid: &mut [Vec<char>], contours: &[Vec<[f32; 2]>], ch: char) {
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            if inside(contours, [x as f32 + 0.5, y as f32 + 0.5]) {
                *cell = ch;
            }
        }
    }
}

fn stroke(grid: &mut [Vec<char>], pts: &[[f32; 2]], width: f32, closed: bool, ch: char) {
    let reach = width * 0.5 + 0.5;
    let n = pts.len();
    let segs = if closed { n } else { n.saturating_sub(1) };
    for i in 0..segs {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                if seg_dist([x as f32 + 0.5, y as f32 + 0.5], a, b) <= reach {
                    *cell = ch;
                }
            }
        }
    }
}

#[test]
fn chip_previews_are_ascii_on_demand() {
    if std::env::var("DUMP_CHIPS").as_deref() != Ok("1") {
        return;
    }
    let (w, h) = (CHIP_W as usize, CHIP_H as usize);
    for b in BRUSHES.iter().take(8) {
        let sh = chip_shape(b, (CHIP_W, CHIP_H));
        let mut grid = vec![vec![' '; w]; h];
        let mut legend: Vec<(char, Color)> = Vec::new();
        let mut note = |ch: char, c: Color| {
            if !legend.iter().any(|&(_, l)| same(l, c)) {
                legend.push((ch, c));
            }
        };
        for op in &sh.ops {
            match op {
                Op::Rect { rect, color, .. } => {
                    let ch = if same(*color, crate::ui::theme::palette().chip) {
                        '.'
                    } else {
                        let ch = class(*color);
                        note(ch, *color);
                        ch
                    };
                    for (y, row) in grid
                        .iter_mut()
                        .enumerate()
                        .take((rect[1] + rect[3]) as usize)
                        .skip(rect[1] as usize)
                    {
                        for (x, cell) in row
                            .iter_mut()
                            .enumerate()
                            .take((rect[0] + rect[2]) as usize)
                            .skip(rect[0] as usize)
                        {
                            if y < h && x < w {
                                *cell = ch;
                            }
                        }
                    }
                }
                Op::Fill { points, color, .. } => {
                    let ch = class(*color);
                    note(ch, *color);
                    fill(&mut grid, std::slice::from_ref(points), ch);
                }
                Op::FillCompound {
                    contours, color, ..
                } => {
                    let ch = class(*color);
                    note(ch, *color);
                    fill(&mut grid, contours, ch);
                }
                Op::Stroke {
                    points,
                    closed,
                    width,
                    ..
                } => stroke(&mut grid, points, *width, *closed, '#'),
                _ => {}
            }
        }
        eprintln!("{}", b.name);
        for row in &grid {
            eprintln!("{}", row.iter().collect::<String>());
        }
        for (ch, c) in &legend {
            eprintln!(
                "  {ch} linear({:.3},{:.3},{:.3}) {}",
                c.r,
                c.g,
                c.b,
                hex(*c)
            );
        }
    }
}
