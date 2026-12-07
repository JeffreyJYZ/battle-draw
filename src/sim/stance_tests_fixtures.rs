//! Shared fixtures for the stance tests: a duel pair, a tree, and a tick loop.

use crate::sim::state;
use crate::sim::terrain::TerrainKind;
use crate::sim::unit::mk_unit;
use crate::sim::world::World;
use crate::types::Vec2;

pub const AT: Vec2 = Vec2 { x: 200.0, y: 200.0 };

pub fn index(name: &str) -> usize {
    crate::sim::defs::index_of(name)
}

/// A world with `me` at [`AT`] and an enemy `far` px away, both live, `me` engaging.
pub fn duel(brush: usize, far: f32) -> (World, usize, usize) {
    let mut w = World::new(800.0, 800.0, 7);
    let mut a = mk_unit(0, 0, brush, AT);
    a.state = state::ENGAGE;
    a.vel = Vec2 { x: 0.0, y: 0.0 };
    let mut b = mk_unit(
        1,
        1,
        index("Soldier"),
        Vec2 {
            x: AT.x + far,
            y: AT.y,
        },
    );
    b.hp = b.max_hp;
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

pub fn tree(w: &mut World, at: Vec2) -> usize {
    w.terrains
        .push(crate::sim::world::mk_terrain(TerrainKind::Tree, at, 5.5));
    w.terrains.len() - 1
}

/// Run `n` ticks of the stance pass with `dt`. `moving` re-applies the step's goal velocity every
/// tick, the way [`crate::sim::step_move`] does: the prone pass zeroes it (`:20722`), so a single
/// assignment before the loop would vanish after one tick.
pub fn run(w: &mut World, i: usize, target: Option<usize>, n: usize, dt: f32, moving: bool) {
    for _ in 0..n {
        w.tick += 1;
        w.units[i].vel = if moving {
            Vec2 { x: 40.0, y: 0.0 }
        } else {
            Vec2 { x: 0.0, y: 0.0 }
        };
        crate::sim::stance::tick(w, i, target, dt);
    }
}

/// A unit of `brush` in a bare world, for the mapping-only assertions.
pub fn lone(brush: usize) -> (World, usize) {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(0, 0, brush, AT));
    (w, 0)
}

/// A live [`crate::sim::battle::Battle`] with `per_side` of `def` on each side, in two ranks, plus
/// whatever terrain the caller adds through [`live_tree`]. Uses the real constructor, so the rng,
/// cohorts, courage stamps and the tick order are the shipped ones.
pub fn live_battle(def: usize, per_side: usize, seed: u64) -> crate::sim::battle::Battle {
    use crate::types::{Drawing, Stroke};
    // One vertical stroke on each side of the midpoint: a broad brush lays the units out in ranks
    // along it, which is exactly the drawn-field shape a real match starts from.
    let side = |x: f32| Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x, y: 120.0 }, Vec2 { x, y: 600.0 }],
            width: 14.0,
            brush: 0,
        }],
    };
    let mut b = crate::sim::battle::Battle::new_normal(&side(200.0), &side(1080.0), seed);
    // The stroke stamp lays a density of the drawn brush; rebuild to the requested count so the
    // test states its own army size rather than depending on the brush's spacing.
    b.world.units.clear();
    for k in 0..per_side {
        for (team, x) in [(0u8, 220.0f32), (1, 1060.0)] {
            let y = 140.0 + (k as f32) * (440.0 / per_side.max(1) as f32);
            let mut u = mk_unit(k as u32 * 2 + team as u32, team, def, Vec2 { x, y });
            u.id = b.world.units.len() as u32;
            b.world.units.push(u);
        }
    }
    b
}

/// A live Tree in a test battle's world.
pub fn live_tree(b: &mut crate::sim::battle::Battle, at: Vec2) {
    b.world
        .terrains
        .push(crate::sim::world::mk_terrain(TerrainKind::Tree, at, 5.5));
}
