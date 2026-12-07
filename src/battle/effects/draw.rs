//! Painting the effect pools into the field's [`Shape`], and the hit-flash / pop maths.
//!
//! Flash lifts a fill toward white by `clamp(flash * 1.6, 0, 1)` and only where the fill's
//! luminance clears `0.28`, exactly as the reference shader does (`c3e6031.pretty.js:22213`).

use super::{Effects, Puff};
use crate::types::{BrushId, Vec2};
use crate::ui::theme as t;
use crate::visuals;
use rune::{Color, Shape};

/// Extracted: the shader's white mix is `clamp(v_extra * 1.6, 0, 1)` (`:22213`).
pub fn flash_mix(flash: f32) -> f32 {
    (flash * 1.6).clamp(0.0, 1.0)
}

/// Extracted: only fills brighter than this flash, so outlines and helmets keep their
/// silhouette (`smoothstep(0.1, 0.28, lum)`, `:22213`).
pub fn flash_allows(lum: f32) -> bool {
    lum >= 0.28
}

fn lum((r, g, b): (f32, f32, f32)) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}

/// A tint lifted toward white by a unit's hit flash.
pub fn flashed_tint(tint: (f32, f32, f32), flash: f32) -> (f32, f32, f32) {
    let f = flash_mix(flash);
    if f <= 0.0 || !flash_allows(lum(tint)) {
        return tint;
    }
    let up = |c: f32| c + (1.0 - c) * f;
    (up(tint.0), up(tint.1), up(tint.2))
}

/// A pop's scale and alpha at `age`/`ttl`: quick overshoot, then shrink and fade.
pub fn pop_shape(age: f32, ttl: f32) -> (f32, f32) {
    let u = (age / ttl.max(1e-4)).clamp(0.0, 1.0);
    let grow = if u < 0.25 {
        1.0 + 0.12 * (u / 0.25)
    } else {
        1.12 - 0.42 * ((u - 0.25) / 0.75)
    };
    (grow, 1.0 - u * u)
}

/// Paint trails, marks, particles and pops onto the field, over the terrain and under the
/// living units.
pub fn behind_units(sh: &mut Shape, e: &Effects) {
    for tr in e.trails.iter() {
        let fade = 1.0 - (tr.age / tr.ttl.max(1e-4)).clamp(0.0, 1.0);
        let (r, g, b) = if tr.kind == 0 {
            (0.95, 0.55, 0.15)
        } else {
            (0.75, 0.2, 0.8)
        };
        let c = Color {
            r,
            g,
            b,
            a: 0.55 * fade,
        };
        *sh = take(sh).rect([tr.x - 1.2, tr.y - 1.2, 2.4, 2.4], c);
    }
    for m in e.marks.iter() {
        let fade = 1.0 - (m.age / m.ttl.max(1e-4)).clamp(0.0, 1.0);
        // An arrow leaves a wooden chip, a bullet a darker scorch.
        let (r, g, b) = if m.kind == 0 {
            (0.36, 0.26, 0.16)
        } else {
            (0.22, 0.20, 0.20)
        };
        let c = Color {
            r,
            g,
            b,
            a: 0.55 * fade,
        };
        *sh = take(sh).rect([m.x - 1.6, m.y - 1.6, 3.2, 3.2], c);
    }
    for p in e.particles.iter() {
        let fade = 1.0 - (p.age / p.ttl.max(1e-4)).clamp(0.0, 1.0);
        let c = particle_color(p.kind, fade);
        let s = p.size * (0.6 + 0.4 * fade);
        *sh = take(sh).rect([p.x - s, p.y - s, s * 2.0, s * 2.0], c);
    }
    for pop in e.pops.iter() {
        let (scale, alpha) = pop_shape(pop.age, pop.ttl);
        let tint = if pop.team == 0 {
            t::TEAM_RED
        } else {
            t::TEAM_BLUE
        };
        let c = Color {
            r: tint.0,
            g: tint.1,
            b: tint.2,
            a: alpha,
        };
        draw_unit_colored(
            sh,
            pop.brush,
            Vec2 { x: pop.x, y: pop.y },
            pop.facing,
            pop.scale * scale,
            c,
        );
    }
}

fn particle_color(kind: Puff, fade: f32) -> Color {
    match kind {
        Puff::Dust => Color {
            r: 0.78,
            g: 0.74,
            b: 0.66,
            a: 0.40 * fade,
        },
        Puff::Splash => Color {
            r: 0.38,
            g: 0.62,
            b: 0.90,
            a: 0.60 * fade,
        },
        Puff::Frost => Color {
            r: 0.86,
            g: 0.95,
            b: 1.00,
            a: 0.50 * fade,
        },
        Puff::Smoke => Color {
            r: 0.32,
            g: 0.30,
            b: 0.30,
            a: 0.45 * fade,
        },
    }
}

/// A unit silhouette in an explicit colour, for a pop that must fade.
fn draw_unit_colored(sh: &mut Shape, brush: u32, pos: Vec2, facing: f32, scale: f32, color: Color) {
    let sil = visuals::silhouette(BrushId(brush));
    let (cf, sf) = (facing.cos(), facing.sin());
    for st in sil {
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(st.points.len());
        for p in &st.points {
            let x = (p.x - 0.5) * scale;
            let y = (p.y - 0.5) * scale;
            pts.push([pos.x + x * cf - y * sf, pos.y + x * sf + y * cf]);
        }
        *sh = take(sh).stroke(pts, (st.width * scale).max(0.5), color);
    }
}

fn take(sh: &mut Shape) -> Shape {
    std::mem::take(sh)
}
