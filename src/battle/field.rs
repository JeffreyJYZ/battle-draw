//! The painted field: background, terrain, effect debris, projectiles, then units.
//!
//! Split from `view` so the layout and the painting stay two readable files. Every effect
//! state this needs is taken under one `effects::frame` borrow per pass, never one per unit.
//! The reference has no camera shake, so nothing offsets the field here.
//!
//! A unit draws its own silhouette at its own radius in its own `look.color`, as the reference
//! does (`c3e6031.pretty.js:27693` packs the unit's quad and its colour per instance); the team
//! shows in the midline and the labels, never in the body. Nothing scales a unit by its health:
//! a wounded body is the same size and only its flash and its wear differ.

use crate::battle::canopy_front;
use crate::battle::effects;
use crate::battle::terrain_layer;
use crate::sim::snapshot::Snapshot;
use crate::ui::theme as t;
use crate::visuals;
use rune::{Color, Shape};

pub fn shape(snap: &Snapshot, order: &[usize], w: f32, h: f32) -> Shape {
    let p = t::palette();
    let mut sh = Shape::new().view_box(w, h).rect([0.0, 0.0, w, h], p.canvas);

    terrain_layer::draw(&mut sh, snap);
    // Hills are scenery under everyone: a mound the ants stand on and walk past, drawn from the
    // snapshot's own hill list (`Snapshot::hills`), before any unit can cover it.
    for h in &snap.hills {
        if !h.alive {
            continue;
        }
        // The snapshot carries no colony size (the extracted `more.x` is the hill unit's
        // `aim.x / 3`, and `SnapHill` publishes neither), so the mound is drawn at the hill's
        // remaining life: a full hill is the tall heap, a worn one lower.
        visuals::draw_hill(
            &mut sh,
            h.pos,
            h.radius,
            visuals::HillLook {
                size: h.hp_ratio.clamp(0.0, 1.0),
                burning: h.burning,
            },
        );
    }
    // Puffs and death ghosts sit over the ground and under the living.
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
        sh = sh
            .clone()
            .rect([proj.pos.x - 2.0, proj.pos.y - 2.0, 4.0, 4.0], col);
    }
    // One borrow for the whole unit pass: a flash lookup is an array read, not a lock.
    effects::frame(|e| {
        for &i in order {
            let u = &snap.units[i];
            if !u.alive {
                continue;
            }
            let tint = effects::draw::flashed_tint(u.color, e.flash_of(i));
            // The pose and the walk state come from the snapshot together: a moving unit's phase
            // picks which foot leads. This is the only change to the pass, which the brief allows.
            let (pose, step) = visuals::pose_and_step(u.pose, u.pose_variant, u.phase, u.facing);
            // Extracted: a unit's quad spans ±3 body radii, so its drawn width is `3 * radius`.
            let quad = 3.0 * u.radius;
            visuals::draw_unit_pose(&mut sh, u.brush, pose, u.pos, u.facing, quad, tint, step);
        }
    });
    // The canopy's front pass: the leaves a unit behind a tree is under, cut where a perched or
    // hanging unit sits among them.
    canopy_front::draw(&mut sh, snap, order);
    sh
}
