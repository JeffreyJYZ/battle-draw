//! Projectile streaks with the bundle's arc height (`c3e6031.pretty.js:28113-28145`).
//!
//! The port draws a simplified streak instead of the bundle's sprite quads, so
//! only the height/arc/lifetime channel is ported: a grenade's body lifts by the
//! bundle's own law and keeps its ground shadow, and an arrow's streak follows
//! the arc and its pitch. The exact grenade/arrow art shapes stay a recorded
//! simplification (PARITY).

use crate::sim::snapshot::{SnapProjectile, Snapshot};
use crate::types::Vec2;
use rune::{Color, Shape};

/// `SnapProjectile::kind` of an Archer arrow (`c3:28122-28145`).
const ARROW: u8 = 1;

/// The bundle's `On` (`c3:28205`) without its interpolation term `(1-e)*h.a`:
/// flight progress `r = 1 - min(maxLife, life) / maxLife`.
pub fn progress(life: f32, max_life: f32) -> f32 {
    if max_life <= 0.0 {
        return 1.0;
    }
    (1.0 - life.min(max_life) / max_life).clamp(0.0, 1.0)
}

/// Grenade height (`c3:28114-28116`): `4*apex*t*(1-t) + c*(1-t)`, where a spent
/// trail (`trail < 0`) contributes nothing and a live one contributes 8.
pub fn grenade_lift(apex: f32, life: f32, max_life: f32, trail: f32) -> f32 {
    let t = progress(life, max_life);
    let c = if trail < 0.0 { 0.0 } else { 8.0 };
    4.0 * apex * t * (1.0 - t) + c * (1.0 - t)
}

/// Arrow height (`c3:28124`): `4*apex*c*(1-c) + 8*(1-c)`.
pub fn arrow_lift(apex: f32, life: f32, max_life: f32) -> f32 {
    let c = progress(life, max_life);
    4.0 * apex * c * (1.0 - c) + 8.0 * (1.0 - c)
}

/// The arc's own descent (`c3:28125`): `h = (4*apex*(1-2c) - 8) / maxLife`,
/// subtracted from the arrow's `vy` for its drawn pitch (`:28128`).
pub fn arrow_pitch(apex: f32, life: f32, max_life: f32) -> f32 {
    if max_life <= 0.0 {
        return 0.0;
    }
    let c = progress(life, max_life);
    (4.0 * apex * (1.0 - 2.0 * c) - 8.0) / max_life
}

/// The bundle's grenade arm (`c3:28113`): a blast shot that is not a plasma bolt.
pub fn is_grenade(p: &SnapProjectile) -> bool {
    p.blast > 0.0 && !p.plasma
}

pub fn is_arrow(p: &SnapProjectile) -> bool {
    p.kind == ARROW
}

/// How far above the ground this shot's body is drawn right now.
pub fn lift(p: &SnapProjectile) -> f32 {
    if is_grenade(p) {
        grenade_lift(p.apex, p.life, p.max_life, p.trail)
    } else if is_arrow(p) {
        arrow_lift(p.apex, p.life, p.max_life)
    } else {
        0.0
    }
}

/// The velocity the streak is drawn along: an arrow loses the arc's descent from
/// its `vy`, every other shot keeps its own.
pub fn drawn_vel(p: &SnapProjectile) -> Vec2 {
    if is_arrow(p) {
        Vec2 {
            x: p.vel.x,
            y: p.vel.y - arrow_pitch(p.apex, p.life, p.max_life),
        }
    } else {
        p.vel
    }
}

/// A grenade's soft contact shadow stays on the ground while its body lifts
/// (`c3:28117` pushes the shadow at `o, r` before the body at `r - l`).
fn shadow(sh: &mut Shape, at: Vec2) {
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(10);
    for k in 0..10 {
        let a = std::f32::consts::TAU * (k as f32) / 10.0;
        pts.push([at.x + a.cos() * 7.0, at.y + a.sin() * 2.5]);
    }
    let col = Color {
        r: 0.05,
        g: 0.05,
        b: 0.08,
        a: 0.35,
    };
    *sh = std::mem::take(sh).fill(pts, col);
}

pub fn draw(sh: &mut Shape, snap: &Snapshot) {
    for proj in &snap.projectiles {
        if is_grenade(proj) {
            shadow(sh, proj.pos);
        }
        // The body rides the arc; only the shadow stays at ground level.
        let pos = Vec2 {
            x: proj.pos.x,
            y: proj.pos.y - lift(proj),
        };
        let col = if proj.plasma || proj.blast > 0.0 {
            Color {
                r: 0.75,
                g: 0.2,
                b: 0.8,
                a: 1.0,
            }
        } else {
            Color {
                r: 0.95,
                g: 0.55,
                b: 0.15,
                a: 1.0,
            }
        };
        let (len, wid): (f32, f32) = if proj.plasma {
            (18.0, 8.0)
        } else if proj.blast > 0.0 {
            (16.0, 12.0)
        } else if proj.trail > 0.0 {
            (proj.trail.clamp(14.0, 30.0), 3.0)
        } else {
            (12.0, 3.0)
        };
        let vel = drawn_vel(proj);
        let speed = (vel.x * vel.x + vel.y * vel.y).sqrt();
        if speed < 1e-3 {
            let r = wid.max(3.0);
            let mut pts: Vec<[f32; 2]> = Vec::with_capacity(12);
            for k in 0..12 {
                let a = std::f32::consts::TAU * (k as f32) / 12.0;
                pts.push([pos.x + a.cos() * r, pos.y + a.sin() * r]);
            }
            *sh = std::mem::take(sh).fill(pts, col);
            continue;
        }
        let dx = vel.x / speed;
        let dy = vel.y / speed;
        let px = -dy;
        let py = dx;
        let half_l = len * 0.5;
        let half_w = wid * 0.5;
        let tail_x = pos.x - dx * half_l;
        let tail_y = pos.y - dy * half_l;
        let head_x = pos.x + dx * half_l;
        let head_y = pos.y + dy * half_l;
        let poly = vec![
            [tail_x + px * half_w, tail_y + py * half_w],
            [head_x + px * half_w, head_y + py * half_w],
            [head_x - px * half_w, head_y - py * half_w],
            [tail_x - px * half_w, tail_y - py * half_w],
        ];
        *sh = std::mem::take(sh).fill(poly, col);
        let r = half_w;
        let mut cap: Vec<[f32; 2]> = Vec::with_capacity(8);
        for k in 0..8 {
            let a = std::f32::consts::PI * (k as f32) / 7.0 - std::f32::consts::FRAC_PI_2;
            let ca = a.cos();
            let sa = a.sin();
            let lx = ca * r;
            let ly = sa * r;
            let wx = head_x + dx * (lx.max(0.0)) + px * ly;
            let wy = head_y + dy * (lx.max(0.0)) + py * ly;
            cap.push([wx, wy]);
        }
        if cap.len() >= 3 {
            *sh = std::mem::take(sh).fill(cap, col);
        }
    }
}

#[cfg(test)]
#[path = "field_projectile_height_tests.rs"]
mod height_tests;
