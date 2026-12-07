//! The painted field: background, terrain, effect debris, projectiles, then units.
//!
//! Split from `view` so the layout and the painting stay two readable files. A shake
//! offsets every point by the same `(dx, dy)`, so it moves the camera and never deforms a
//! unit. Every effect state this needs is taken under one `effects::frame` borrow per pass,
//! never one per unit.

use crate::battle::effects;
use crate::sim::snapshot::Snapshot;
use crate::types::{BrushId, Vec2};
use crate::ui::theme as t;
use crate::visuals;
use rune::{Color, Shape};

pub fn shape(snap: &Snapshot, order: &[usize], w: f32, h: f32, shake: (f32, f32)) -> Shape {
    let p = t::palette();
    let (dx, dy) = shake;
    let mut sh = Shape::new().view_box(w, h).rect([0.0, 0.0, w, h], p.canvas);

    for terrain in &snap.terrains {
        let brush = BrushId((22 + terrain.kind) as u32);
        let pos = Vec2 {
            x: terrain.pos.x + dx,
            y: terrain.pos.y + dy,
        };
        visuals::draw_terrain(&mut sh, brush, pos, terrain.radius * 2.0);
    }
    // Trails, marks, particles and death pops sit over the ground and under the living.
    effects::frame(|e| effects::draw::behind_units(&mut sh, e));
    for proj in &snap.projectiles {
        let col = match proj.kind {
            0 => Color {
                r: 0.95,
                g: 0.55,
                b: 0.15,
                a: 1.0,
            },
            _ => Color {
                r: 0.75,
                g: 0.2,
                b: 0.8,
                a: 1.0,
            },
        };
        sh = sh.clone().rect(
            [proj.pos.x + dx - 2.0, proj.pos.y + dy - 2.0, 4.0, 4.0],
            col,
        );
    }
    // One borrow for the whole unit pass: a flash lookup is an array read, not a lock.
    effects::frame(|e| {
        for &i in order {
            let u = &snap.units[i];
            if !u.alive {
                continue;
            }
            let base = if u.team == 0 {
                t::TEAM_RED
            } else {
                t::TEAM_BLUE
            };
            let tint = effects::draw::flashed_tint(base, e.flash_of(i));
            // Wounded units shrink with their remaining health, never below a readable third.
            let scale = 16.0 * u.hp_ratio.max(0.3);
            let pos = Vec2 {
                x: u.pos.x + dx,
                y: u.pos.y + dy,
            };
            visuals::draw_unit(&mut sh, u.brush, pos, u.facing, scale, tint);
        }
    });
    sh
}
