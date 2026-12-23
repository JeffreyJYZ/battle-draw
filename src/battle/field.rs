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
use crate::battle::ground;
use crate::battle::terrain_layer;
use crate::sim::snapshot::Snapshot;
use crate::ui::theme as t;
use crate::visuals;
use rune::Shape;

pub fn shape(snap: &Snapshot, order: &[usize], w: f32, h: f32) -> Shape {
    let p = t::palette();
    let mut sh = Shape::new().view_box(w, h).rect([0.0, 0.0, w, h], p.canvas);

    // The battle clock rides on the motion rows: every row carries the same world time, so the
    // first is the frame's clock, and a snapshot with no units draws the water still.
    let time = snap.motion.first().map_or(0.0, |m| m.time);
    terrain_layer::draw(&mut sh, snap, time);
    // Hills are scenery under everyone: a mound the ants stand on and walk past, drawn from the
    // snapshot's own hill list (`Snapshot::hills`), before any unit can cover it.
    for (k, h) in snap.hills.iter().enumerate() {
        if !h.alive {
            continue;
        }
        // Growth rides beside the hill (`Snapshot::hill_growth`), index for index: its real size
        // (`more.x`) and entrance count (`more.y`). A snapshot without it (a bench, an old
        // fixture) falls back to remaining life and the shader's one entrance, so a hill is never
        // drawn as a bare lump.
        let growth = snap.hill_growth.get(k).copied();
        visuals::draw_hill(
            &mut sh,
            h.pos,
            h.radius,
            visuals::HillLook {
                size: growth.map_or(h.hp_ratio.clamp(0.0, 1.0), |g| g.size.clamp(0.0, 1.0)),
                entrances: growth.map_or(1, |g| g.entrances),
                wander: growth.map_or(0.0, |g| g.wander),
                burning: h.burning,
            },
        );
    }
    // Puffs and death ghosts sit over the ground and under the living.
    effects::frame(|e| effects::draw::behind_units(&mut sh, e));
    // Projectile streaks, lifted by the bundle's arc height (`:28113-28145`).
    projectiles::draw(&mut sh, snap);
    // One borrow for the whole unit pass: a flash lookup is an array read, not a lock.
    effects::frame(|e| {
        for &i in order {
            let u = &snap.units[i];
            if !u.alive {
                continue;
            }
            // Effects are keyed by world index while `i` is a snapshot row: a prop
            // dropped from the snapshot would otherwise shift every later unit's
            // flash and squash onto its neighbour.
            let wi = snap.world_index(i);
            let tint = effects::draw::flashed_tint(u.color, e.flash_of(wi));
            // The pose and the walk state come from the snapshot together: the unit's real stride
            // phase picks which foot leads.
            let (unit_pose, step) = visuals::pose_and_step(u.pose, u.pose_variant, u.phase);
            // The sway and face channels ride beside the unit (`Snapshot::motion`), index for
            // index; a snapshot without them draws a unit at rest.
            let m = snap.motion.get(i).copied().unwrap_or_default();
            let melee = crate::sim::UNIT_DEFS
                .get(u.brush.0 as usize)
                .map(|d| d.attack_range.is_none())
                .unwrap_or(false);
            let duck = crate::sim::bullet_near_miss::duck(m.flinch_at, m.time, melee);
            // The motion row mapped beside `Motion` itself (`motion_from.rs`), with the three
            // values only the field computes: the Slime's hop squash, the near-miss duck and
            // the body tint.
            let motion = visuals::Motion::from_snap(&m, u.phase, e.squash_of(wi), duck, tint);
            // Extracted: a unit's quad spans ±3 body radii across (`UNIT_EXTENT = vec2(3.0, 2.0)`,
            // `c3e6031.pretty.js:22209`), so its drawn width is `6 * radius`. The bundle's
            // `d[$ + 3] = 3 * y * M * D` (`:27693`) is the quad's HALF-width, not its width.
            let quad = 6.0 * u.radius;
            // A thrown or held body rides on its published height (`SnapUnit::z`, the bundle's
            // `u.z`, drawn as `y - lift` at `:26248`), so a hurled victim sits in the Giant's
            // fist instead of on the ground under it.
            let feet = crate::types::Vec2 {
                x: u.pos.x,
                y: u.pos.y - u.z,
            };
            // The ground mark first: the reference has no horizon band, so the floor under a
            // body is its soft contact shadow, drawn before the body itself.
            ground::unit_shadow(&mut sh, u.pos, quad);
            visuals::draw_unit_pose(
                &mut sh, u.brush, unit_pose, feet, u.facing, quad, tint, step, motion,
            );
            crate::visuals::overlay(&mut sh, feet, u.facing, quad, tint, u.plague);
        }
    });
    // The Shockwave rings paint over the living, as the bundle writes its blasts after its
    // units (`c3e6031.pretty.js:25488` then `:25494`).
    effects::frame(|e| effects::draw::in_front(&mut sh, e));
    // The canopy's front pass: the leaves a unit behind a tree is under, cut where a perched or
    // hanging unit sits among them.
    canopy_front::draw(&mut sh, snap, order);
    sh
}

#[cfg(test)]
#[path = "field_hop_tests.rs"]
mod hop_tests;

#[path = "field_projectiles.rs"]
mod projectiles;

#[cfg(test)]
#[path = "field_held_tests.rs"]
mod held_tests;

#[cfg(test)]
#[path = "field_projectile_tests.rs"]
mod projectile_tests;
