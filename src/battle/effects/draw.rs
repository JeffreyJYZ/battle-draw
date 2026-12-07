//! Painting the effect pools into the field's [`Shape`], and the hit-flash / ghost maths.
//!
//! Flash lifts a fill toward white by `clamp(flash * 1.6, 0, 1)` and only where the fill's
//! luminance clears `0.28`, exactly as the reference shader does (`c3e6031.pretty.js:22213`).

use super::{Effects, POP_FADE, Puff, ghost, puffs};
use crate::ui::theme as t;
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

/// A death's body fade at `age`/`ttl`.
///
/// Extracted: the body holds full until `0.75 s` and fades over the next `0.35 s`
/// (`:27634-27636`: `1 - max(0, (h - 0.75) / 0.35)`). It does not grow: the bundle draws the
/// corpse at its own size and only its alpha falls, so the scale is constant.
pub fn pop_shape(age: f32, _ttl: f32) -> (f32, f32) {
    let fade = POP_FADE.max(1e-4);
    let hold = super::POP_FADE_FROM.max(0.0);
    let alpha = (1.0 - ((age - hold) / fade).max(0.0)).clamp(0.0, 1.0);
    (1.0, alpha)
}

/// Paint puffs and death ghosts onto the field, over the terrain and under the living.
pub fn behind_units(sh: &mut Shape, e: &Effects) {
    let mut quads = [puffs::Quad::default(); puffs::TRAIL_MAX];
    for p in e.particles.iter() {
        let (r, g, b, a0) = p.kind.rgba();
        let n = match p.kind {
            Puff::Dust => puffs::dust(p.x, p.y, p.size, p.age, &mut quads[..puffs::DUST_QUADS]),
            Puff::Splash | Puff::Steam => puffs::spray(
                p.x,
                p.y,
                p.angle,
                p.size,
                p.age,
                p.ttl,
                p.seed,
                &mut quads[..puffs::SPRAY_QUADS],
            ),
            Puff::Trail => puffs::trail(p.x, p.y, p.angle, p.size, p.age, &mut quads),
        };
        for q in &quads[..n] {
            let c = Color {
                r,
                g,
                b,
                a: a0 * q.alpha,
            };
            let s = q.size;
            *sh = take(sh).rect([q.x - s, q.y - s, s * 2.0, s * 2.0], c);
        }
    }
    for pop in e.pops.iter() {
        let (_, fade) = pop_shape(pop.age, pop.ttl);
        // `scale` is the dead unit's quad (six body radii, as `draw_unit` reads it), and the
        // bundle's ghost is a four-radii quad (`GHOST_EXTENT`), so one body radius is `scale/6`.
        let Some(p) = ghost::pose(pop.age, pop.x, pop.y, pop.scale / 6.0, pop.phase) else {
            continue;
        };
        let tint = if pop.team == 0 {
            t::TEAM_RED
        } else {
            t::TEAM_BLUE
        };
        let facing = if pop.facing.cos() >= 0.0 { 1.0 } else { -1.0 };
        ghost::draw(sh, &p, tint, facing, e.now, fade);
    }
}

fn take(sh: &mut Shape) -> Shape {
    std::mem::take(sh)
}
