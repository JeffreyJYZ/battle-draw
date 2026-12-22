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
use crate::sim::{pose, state};
use crate::ui::theme as t;
use crate::visuals;
use rune::{Color, Shape};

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
    for proj in &snap.projectiles {
        // A shot reads as a streak along its velocity, not a stray pixel. Size and
        // colour come from the projectile's own fields (blast/damage/plasma/trail);
        // a zero-velocity shot falls back to a circle so it still shows direction.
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
            (proj.trail.min(30.0).max(14.0), 3.0)
        } else {
            (12.0, 3.0)
        };
        let vx = proj.vel.x;
        let vy = proj.vel.y;
        let speed = (vx * vx + vy * vy).sqrt();
        if speed < 1e-3 {
            // Circle fallback: approximate with a polygon.
            let r = wid.max(3.0);
            let mut pts: Vec<[f32; 2]> = Vec::with_capacity(12);
            for k in 0..12 {
                let a = std::f32::consts::TAU * (k as f32) / 12.0;
                pts.push([proj.pos.x + a.cos() * r, proj.pos.y + a.sin() * r]);
            }
            sh = sh.fill(pts, col);
            continue;
        }
        let dx = vx / speed;
        let dy = vy / speed;
        let px = -dy;
        let py = dx;
        let half_l = len * 0.5;
        let half_w = wid * 0.5;
        // Streak body: a rotated rectangle from tail to head.
        let tail_x = proj.pos.x - dx * half_l;
        let tail_y = proj.pos.y - dy * half_l;
        let head_x = proj.pos.x + dx * half_l;
        let head_y = proj.pos.y + dy * half_l;
        let poly = vec![
            [tail_x + px * half_w, tail_y + py * half_w],
            [head_x + px * half_w, head_y + py * half_w],
            [head_x - px * half_w, head_y - py * half_w],
            [tail_x - px * half_w, tail_y - py * half_w],
        ];
        sh = sh.fill(poly, col);
        // Rounded tip at the head.
        let r = half_w;
        let mut cap: Vec<[f32; 2]> = Vec::with_capacity(8);
        for k in 0..8 {
            let a = std::f32::consts::PI * (k as f32) / 7.0 - std::f32::consts::FRAC_PI_2;
            // semicircle pointing along velocity
            let ca = a.cos();
            let sa = a.sin();
            // rotate: local x along dir, y across
            let lx = ca * r;
            let ly = sa * r;
            let wx = head_x + dx * (lx.max(0.0)) + px * ly;
            let wy = head_y + dy * (lx.max(0.0)) + py * ly;
            cap.push([wx, wy]);
        }
        if cap.len() >= 3 {
            sh = sh.fill(cap, col);
        }
    }
    // One borrow for the whole unit pass: a flash lookup is an array read, not a lock.
    effects::frame(|e| {
        for &i in order {
            let u = &snap.units[i];
            if !u.alive {
                continue;
            }
            let tint = effects::draw::flashed_tint(u.color, e.flash_of(i));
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
            let motion = visuals::Motion {
                sway: m.sway,
                // The same `v_walk.x` the motion row carries, read from the unit row so the gait
                // still steps when no motion row was built.
                walk_phase: u.phase,
                // `walk.y` (stride size) is not published: the gait's weight is the unit's own
                // motion signal, the walk pose or a state that moves it.
                stride: if u.pose == pose::POSE_WALK
                    || matches!(u.state, state::ADVANCE | state::CHARGE | state::FLEE)
                {
                    1.0
                } else {
                    0.0
                },
                angry: m.angry,
                eating: m.eating,
                eat: m.eat,
                undead: m.undead,
                // The hatless bit (`v_shape & 64`, `:22209`): the blast knock-off is
                // published by `SnapMotion::hatless`; `naked` stays the separate fur bit.
                naked: false,
                hatless: m.hatless,
                // The skeleton bit (`v_shape & 262144`, `:22213`): a body raised by a
                // Necromancer draws its rib cage instead of a solid body.
                skeletal: m.skeleton,
                time: m.time,
                dart_seed: m.dart_seed,
                // The Slime's leap height (`:24300-24305`): the body is drawn this far up.
                hop_lift: m.hop_lift,
                // Its whole-body squash from the hop (`:24102-24108`, applied at `:26205-26227`).
                squash: e.squash_of(i),
                // The Giant's club bit and its hoist/throw progress (`v_more.w`, `v_more.z`).
                tree: m.giant_tree,
                lift: m.giant_lift,
                // The Giant's two pose channels: `w` raises the club through the last 0.6 s
                // of cooldown, `y` brings it down through the 0.6 s strike.
                giant_windup: m.giant_windup,
                giant_attack: m.giant_attack,
                // The body tint the shader passes as `base`: the club's front arm fills with it.
                skin: tint,
                // The Dragon's leap pose, the five `at()` channels (`:2035-2070`): wings out and
                // beating, jaws, tail sweep and head turn. Zero for every other brush.
                dragon: visuals::DragonPose {
                    wings: m.dragon_wings,
                    flap: m.dragon_flap,
                    jaws: m.dragon_jaws,
                    tail: m.dragon_tail,
                    head: m.dragon_head,
                },
                duck,
            };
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

#[cfg(test)]
#[path = "field_held_tests.rs"]
mod held_tests;

#[cfg(test)]
#[path = "field_projectile_tests.rs"]
mod projectile_tests;
