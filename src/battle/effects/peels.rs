//! Peel draw writer: visible peel sprites at extrapolated position/angle.

use super::Effects;
use rune::{Color, Shape};

pub fn draw(sh: &mut Shape, e: &Effects) {
    for i in 0..e.peels.high {
        if e.peels.alive[i] == 0 {
            continue;
        }
        let ang = ((e.peels.angle[i] % (2.0 * std::f32::consts::PI)) + 2.0 * std::f32::consts::PI)
            % (2.0 * std::f32::consts::PI)
            + if e.peels.afloat[i] == 1 { 20.0 } else { 0.0 };
        let s = e.peels.x[i];
        let m = e.peels.y[i];
        let half = 8.0;
        let cos = ang.cos();
        let sin = ang.sin();
        let pts = [
            [
                s + (-half) * cos - (-half) * sin,
                m + (-half) * sin + (-half) * cos,
            ],
            [
                s + half * cos - (-half) * sin,
                m + half * sin + (-half) * cos,
            ],
            [s + half * cos - half * sin, m + half * sin + half * cos],
            [
                s + (-half) * cos - half * sin,
                m + (-half) * sin + half * cos,
            ],
        ];
        let path = rune::shape::Path::new().polygon(pts);
        let col = Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        };
        *sh = std::mem::take(sh).fill_path_with(&path, rune::shape::FillRule::NonZero, col);
    }
}
