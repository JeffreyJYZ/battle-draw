//! Flying hat draw writer: bundle `writeHats` (`c3e6031.pretty.js:27135-27197`).

use super::Effects;
use rune::{Color, Shape};

pub fn before(sh: &mut Shape, e: &Effects) {
    write(sh, e, false);
}

pub fn after(sh: &mut Shape, e: &Effects) {
    write(sh, e, true);
}

fn write(sh: &mut Shape, e: &Effects, pass_air: bool) {
    let g: f32 = 900.0;
    for h in e.hats.iter() {
        let age = e.now - h.time;
        if age < 0.0 || age > 2.0 {
            continue;
        }
        let c = h.size;
        let l = 0.35 * c;
        let vz = h.vz;
        let spin = h.spin;
        let f = (h.z - l).max(0.0);
        let m = (vz + (vz * vz + 2.0 * g * f).sqrt()) / g;
        let v = 0.3 * (g * m - vz);
        let yb = (2.0 * v) / g;
        let (w, xh, k) = if age < m {
            (age, h.z + vz * age - 450.0 * age * age, spin * age)
        } else if age < m + yb {
            let b = age - m;
            (m + 0.4 * b, l + v * b - 450.0 * b * b, spin * (m + 0.4 * b))
        } else {
            let wv = m + 0.4 * yb;
            let that = (spin * wv / std::f32::consts::PI).round() * std::f32::consts::PI;
            let k = that + (spin * wv - that) * (1.0 - ((age - m - yb) / 0.12).max(0.0)).max(0.0);
            (wv, l, k)
        };
        let above = xh > l + 0.5;
        let in_air_pass = above;
        if pass_air != in_air_pass && pass_air {
            continue;
        }
        let s = h.x + h.vx * w;
        let mm = h.y + h.vy * w;
        let yh = mm - xh;
        let fade = 1.0f32.min((2.0 - age) / 0.6);
        if !pass_air {
            let shadow_size = 0.7 * c * 2.2 * (1.0 - 0.5f32.min(xh / (8.0 * c)));
            if shadow_size > 0.0 && fade > 0.0 {
                let mut pts = [[0.0f32; 2]; 12];
                for (i, p) in pts.iter_mut().enumerate() {
                    let a = std::f32::consts::TAU * i as f32 / 12.0;
                    *p = [s + shadow_size * a.cos(), mm + shadow_size * a.sin()];
                }
                let path = rune::shape::Path::new().polygon(pts);
                let col = Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.25 * fade,
                };
                *sh = std::mem::take(sh).fill_path_with(&path, rune::shape::FillRule::NonZero, col);
            }
            if above {
                continue;
            }
        } else if !above {
            continue;
        }
        let size = 1.8 * c;
        let (r, g, b) = h.color;
        let col = Color { r, g, b, a: fade };
        let cos = k.cos();
        let sin = k.sin();
        let hs = size * 0.5;
        let pts = [
            [
                s + (-hs) * cos - (-hs) * sin,
                yh + (-hs) * sin + (-hs) * cos,
            ],
            [s + hs * cos - (-hs) * sin, yh + hs * sin + (-hs) * cos],
            [s + hs * cos - hs * sin, yh + hs * sin + hs * cos],
            [s + (-hs) * cos - hs * sin, yh + (-hs) * sin + hs * cos],
        ];
        let path = rune::shape::Path::new().polygon(pts);
        *sh = std::mem::take(sh).fill_path_with(&path, rune::shape::FillRule::NonZero, col);
    }
}
