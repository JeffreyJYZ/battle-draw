//! The threat vector the flee goal starts from, and the burn wander `It` mixes
//! into it (`c3e6031.pretty.js:4340-4386`, `11500-11536`).

use crate::sim::fmath::Det;
use crate::sim::step_move::flee_goal;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};
use crate::sim::{ai, defs, state, world};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

/// `zt` on a hand-computed ring: two enemies at known distances and one ally
/// beside the unit, so all three directional sums and `odds` are checked in one
/// pass. Weights are `strength * (1 - v / 110)`.
#[test]
fn threat_sums_match_a_hand_computed_ring() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    let mut push = |id, team, x, y| {
        w.units.push(mk_unit(id, team, soldier, Vec2 { x, y }));
        w.units[id as usize].strength = 1.0;
    };
    push(0, 0, 300.0, 300.0); // the unit
    push(1, 1, 350.0, 300.0); // enemy at 50 px
    push(2, 1, 300.0, 380.0); // enemy at 80 px
    push(3, 0, 250.0, 300.0); // ally at 50 px

    let t = ai::threat(&w, 0);
    let w1 = 1.0 - 50.0 / 110.0; // 0.545454…
    let w2 = 1.0 - 80.0 / 110.0; // 0.272727…
    assert!((t.x - w1).abs() < 1e-4, "threatX {}, want {w1}", t.x);
    assert!((t.y - w2).abs() < 1e-4, "threatY {}, want {w2}", t.y);
    assert!((t.total - (w1 + w2)).abs() < 1e-4, "threat {}", t.total);
    let own = 1.0 + w1; // own strength seeds the denominator, the ally adds
    assert!(
        (t.odds - (w1 + w2) / own).abs() < 1e-4,
        "odds {}, want {}",
        t.odds,
        (w1 + w2) / own
    );

    // `T = -(vx*dx + vy*dy) / v`: a body closing at 60 px/s is above the 20
    // gate and worth `R = j * (1 + min(T, 150) / 150)` (`:4376-4377`).
    w.units[1].vel = Vec2 { x: -60.0, y: 0.0 };
    let boosted = ai::threat(&w, 0);
    let r = w1 * 1.4;
    assert!(
        (boosted.x - r).abs() < 1e-4,
        "boosted threatX {}, want {r}",
        boosted.x
    );
    assert!((boosted.odds - t.odds).abs() < 1e-6, "odds must not move");
}

/// A routing unit between two enemies flees the weighted sum, not the one
/// target it was handed: the old single-position flee would run straight from
/// the closer, lighter body.
#[test]
fn a_routing_unit_flees_the_sum_not_the_target() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(mk_unit(0, 0, soldier, Vec2 { x: 300.0, y: 300.0 }));
    w.units[0].strength = 1.0;
    // Target: close, light, above. Away from it alone is straight down.
    w.units
        .push(mk_unit(1, 1, soldier, Vec2 { x: 300.0, y: 240.0 }));
    w.units[1].strength = 1.0;
    // Heavy body to the left, slightly further out.
    w.units
        .push(mk_unit(2, 1, soldier, Vec2 { x: 245.0, y: 300.0 }));
    w.units[2].strength = 30.0;

    let t = ai::threat(&w, 0);
    w.units[0].threat_x = t.x;
    w.units[0].threat_y = t.y;
    w.units[0].threat = t.total;
    let goal = flee_goal(&mut w, 0, Some(1), 100.0, DT);
    println!("sum flee goal: {goal:?}");
    assert!(
        goal.x > 80.0 && goal.y.abs() < 20.0,
        "must flee the mass (+x), not the target (down), got {goal:?}"
    );
}

/// A burning body staggers: its wander angle advances every step, while a
/// non-burning control's goal is bit-identical between calls.
#[test]
fn a_burning_unit_wanders() {
    let mut w = world::World::new(600.0, 600.0, 7);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(mk_unit(0, 0, soldier, Vec2 { x: 300.0, y: 300.0 }));
    w.units[0].state = state::FLEE;
    w.units[0].burning = 2.0;
    w.units[0].threat_x = -1.0; // flee +x, before the mix

    let a = flee_goal(&mut w, 0, None, 100.0, DT);
    let b = flee_goal(&mut w, 0, None, 100.0, DT);
    let da = a.y.det_atan2(a.x);
    let db = b.y.det_atan2(b.x);
    assert!(
        (da - db).abs() > 1e-3,
        "wander must move the heading: {da} vs {db}"
    );

    let mut calm = world::World::new(600.0, 600.0, 7);
    calm.units
        .push(mk_unit(0, 0, soldier, Vec2 { x: 300.0, y: 300.0 }));
    calm.units[0].state = state::FLEE;
    calm.units[0].threat_x = -1.0;
    let c = flee_goal(&mut calm, 0, None, 100.0, DT);
    let d = flee_goal(&mut calm, 0, None, 100.0, DT);
    assert_eq!(c, d, "a unit that is not burning flees the same way");
}

/// Water inside 220 px pulls a burning body toward it (`:11514-11522`).
#[test]
fn water_within_reach_pulls_a_burning_unit() {
    let mut w = world::World::new(600.0, 600.0, 3);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(mk_unit(0, 0, soldier, Vec2 { x: 300.0, y: 300.0 }));
    w.units[0].burning = 2.0;
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 300.0, y: 420.0 },
        60.0,
    ));
    w.rebuild_water();
    assert!(w.water.cells() > 0, "the pond must register as wet");
    let goal = flee_goal(&mut w, 0, None, 100.0, DT);
    println!("water-seeking goal: {goal:?}");
    let n = (goal.x * goal.x + goal.y * goal.y).sqrt();
    assert!(
        goal.y / n > 0.5,
        "must head for the pond below it, got {goal:?}"
    );
}
