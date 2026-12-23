//! Battle setup: turn two drawings into a world with units, terrain, cohorts
//! and colonies.
//!
//! Split from `battle.rs` so constructing a round stays separate from running
//! one.

use super::battle::{Battle, Mode};
use super::colony_seed;
use super::world::World;
use crate::types::{Drawing, Vec2};

impl Battle {
    pub fn new_normal(left: &Drawing, right: &Drawing, seed: u64) -> Self {
        let mut w = World::new(1280.0, 720.0, seed);
        // Terrain first: the spawner's placement search rejects a stamp inside
        // a drawn wall (`c3e6031.pretty.js:8830-8845`), so the walls must exist
        // before a unit looks for room. Terrain placement never reads the units,
        // so this order is otherwise the same field.
        w.terrains.extend(super::spawn::spawn_terrain(left));
        w.terrains.extend(super::spawn::spawn_terrain(right));
        // Teams keep their drawn positions; no midpoint shove. One placer spans
        // both sides, so the second army also keeps clear of the first, and a
        // stamp inside a wall is moved beside it rather than dropped in it.
        let mut place = super::spawn_place::FieldPlacement::new(w.w, w.h, &w.terrains);
        w.units
            .extend(super::spawn::spawn_units_placed(left, 0, &mut place));
        w.units
            .extend(super::spawn::spawn_units_placed(right, 1, &mut place));
        for (i, u) in w.units.iter_mut().enumerate() {
            u.id = i as u32;
        }
        // Extracted `u.bravery[i] = rng.range(0.85, 1.15)` (`c3e6031:6934`),
        // drawn once per unit at creation and never resampled. Stamped here, in
        // spawn order, so the draw is deterministic and independent of drawing
        // order between the two sides.
        for i in 0..w.units.len() {
            w.units[i].bravery = super::morale::bravery(&mut w.rng);
            // Extracted `u.reactTime[i] = l.reactionTime * h.range(0.4, 2)`
            // (`c3e6031.pretty.js:6935`): one jittered delay per unit at spawn,
            // drawn after its bravery in the same deterministic order. A Soldier
            // opens anywhere in 0.14-0.70 s instead of a fixed 0.35.
            let base = super::defs::UNIT_DEFS[w.units[i].def].reaction_time;
            w.units[i].react_time = base * w.rng.range(0.4, 2.0);
        }
        // Extracted `Archer.init` (`c3e6031.pretty.js:22305-22307`):
        // `cooldown = 0.5 * rng.next()`. `spawnUnit` calls `init` after
        // bravery/reactTime/speedMul per body (`:6934-6939`); this port has no
        // speedMul and appends the draw as its own pass, so every other
        // brush's existing draws stay byte-identical.
        for i in 0..w.units.len() {
            if super::defs::UNIT_DEFS[w.units[i].def].name == "Archer" {
                w.units[i].cooldown = 0.5 * w.rng.next_f32();
            }
        }
        // Extracted `Ninja.init` (`c3e6031.pretty.js:22835-22842`), appended
        // after every existing brush's draws so no other stream moves. Per
        // Ninja in spawn order: cooldown, then the two aim clocks.
        for i in 0..w.units.len() {
            super::ninja::init(&mut w, i);
        }
        flame_init(&mut w);
        // Extracted `Boar.init` (`c3e6031.pretty.js:22538-22547`), appended after
        // every existing brush's draws so no other stream moves. Per Boar in spawn
        // order: subState, timer, wander, role.
        for i in 0..w.units.len() {
            super::boar::init(&mut w, i);
        }
        // Extracted `Alligator.init` (`c3e6031.pretty.js:2167-2169`), appended
        // after every existing brush's draws so no other stream moves. One
        // uniform angle per Alligator in spawn order.
        for i in 0..w.units.len() {
            super::alligator::init(&mut w, i);
        }
        // Extracted `Piranha.init` (`c3e6031.pretty.js:5251-5254`), appended
        // after every existing brush's draws so no other stream moves. Per
        // Piranha in spawn order: one wander angle, then `lastVictim = -1`.
        for i in 0..w.units.len() {
            super::piranha::init(&mut w, i);
        }
        // Extracted `Ape.init` (`c3e6031.pretty.js:17310-17312`), appended after
        // every existing brush's draws so no other stream moves.
        for i in 0..w.units.len() {
            super::ape::init(&mut w, i);
        }
        // Extracted `Rat.init` (`c3e6031.pretty.js:13900-13904`), appended after
        // every existing brush's draws so no other stream moves: per Rat in
        // spawn order, `cooldown = 0.5*rng.next()` then `wander = rng.signed()`.
        for i in 0..w.units.len() {
            super::rat::init(&mut w, i);
        }
        // Extracted `Snake.init` (`c3e6031.pretty.js:20845-20851`) then
        // `faceStroke` (`:20852-20855`), appended after every existing brush's
        // draws so no other stream moves: link -1, role 0, one cooldown draw,
        // then the 70-long wave-7 trail laid along the final heading.
        for i in 0..w.units.len() {
            super::snake::init(&mut w, i);
        }
        for i in 0..w.units.len() {
            super::snake::face_stroke(&mut w, i);
        }
        // The water and ice fields are the union of that paint: build them once
        // it has landed, before any tick reads them.
        w.rebuild_water();
        // Peel pool population from Banana strokes (paint-time). Bundle paintPeels
        // runs after the stroke lands; water is now built so afloat can be set.
        for drawing in [left, right] {
            for stroke in &drawing.strokes {
                let Some(kind) = super::terrain::kind_for_brush(stroke.brush) else {
                    continue;
                };
                if kind != super::terrain::TerrainKind::Banana {
                    continue;
                }
                let radius = stroke.width.max(super::terrain::terrain_radius(kind) * 0.5);
                if let (Some(first), Some(last)) = (stroke.points.first(), stroke.points.last()) {
                    let f = Vec2 {
                        x: first.x,
                        y: first.y,
                    };
                    let l = Vec2 {
                        x: last.x,
                        y: last.y,
                    };
                    w.peels.paint(f, l, radius, |x, y| {
                        x >= 0.0 && x <= w.w && y >= 0.0 && y <= w.h
                    });
                }
            }
        }
        super::peel_pool::update_afloat_quiet(&mut w);
        // The battle's water surface runs a ripple from the start, so a wake or
        // a splash has somewhere to land; every later rebuild keeps it.
        w.attach_ripple();
        // One cohort per team (`c3e6031.pretty.js:6876`, `createGroup`): the
        // reference signals each drawn army as a group, and a group's casualty
        // ratio lowers its living members' morale (`2867`, `6107`).
        for (team, cohort) in [(0u8, 0i32), (1u8, 1i32)] {
            w.join_cohort(cohort, team);
            for u in w.units.iter_mut().filter(|u| u.team == team) {
                u.cohort = cohort;
            }
            // The group was created empty; enroll every member.
            let n = w.units.iter().filter(|u| u.team == team).count() as u32;
            if let Some(c) = w.cohorts.get_mut(cohort as usize) {
                c.joined = n;
                c.size = n;
            }
            // Drilled cohort initial layout (`c3:6892-6893`).
            let drilled = w
                .units
                .iter()
                .filter(|u| u.team == team)
                .any(|u| super::defs::UNIT_DEFS[u.def].drilled);
            if drilled {
                super::formation::layout_cohort(&mut w, cohort as usize, true);
            }
        }
        super::formation::formation_sync::update_cohort_centroids(&mut w);
        // Colonies come from the drawing, never from a team centroid: the
        // extracted `Ant.init` creates one for a drawn ant and for nothing else
        // (`module527.txt:127-153`), so a battle with no ant drawn has none.
        let colonies = colony_seed::seed_world(&mut w);
        let start_counts = [w.alive_of(0), w.alive_of(1)];
        Self {
            world: w,
            mode: Mode::Normal,
            done: false,
            winner: None,
            duration: 0.0,
            colonies,
            // Extracted `holding` (`c3e6031.pretty.js:10419`): a fresh battle is
            // held until Start.
            started: false,
            over_since: None,
            fielded: [false; 2],
            start_counts,
        }
    }

    pub fn new_team(a: &Drawing, b: &Drawing, seed: u64) -> Self {
        let mut s = Self::new_normal(a, b, seed);
        s.mode = Mode::Team;
        s
    }
}

/// Extracted `Flamethrower.init` (`c3e6031.pretty.js:4808-4811`): `ammo = 90`
/// (already the block's magazine at spawn) and `cooldown = 0.3 * rng.next()`.
/// Appended after every existing brush's draws, in spawn order, so no other
/// brush's stream moves.
pub(super) fn flame_init(w: &mut World) {
    for i in 0..w.units.len() {
        if super::defs::UNIT_DEFS[w.units[i].def].name == "Flamethrower" {
            w.units[i].cooldown = 0.3 * w.rng.next_f32();
        }
    }
}

#[cfg(test)]
#[path = "flame_init_tests.rs"]
mod flame_init_tests;
