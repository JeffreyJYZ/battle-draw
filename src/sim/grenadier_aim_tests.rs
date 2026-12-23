//! The Grenadier's cluster aim and lead (`c3e6031.pretty.js:4977-5013`) and its
//! smoothing gate (`:5014-5020`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world(seed: u64, shooter: Vec2, target: Vec2) -> (World, usize, usize) {
    let mut w = World::new(800.0, 800.0, seed);
    w.units.push(mk_unit(0, 0, index_of("Grenadier"), shooter));
    w.units.push(mk_unit(1, 1, index_of("Giant"), target));
    (w, 0, 1)
}

#[test]
fn cluster_aim_averages_position_and_velocity_then_leads() {
    let (mut w, i, t) = world(1, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    w.units[t].vel = Vec2 { x: 20.0, y: 0.0 };
    // A second hostile beside the target joins the same cluster.
    let mut ally = mk_unit(2, 1, index_of("Soldier"), Vec2 { x: 290.0, y: 110.0 });
    ally.vel = Vec2 { x: 0.0, y: 10.0 };
    w.units.push(ally);
    let aim = aim_point(&w, i, t);
    let centroid = Vec2 { x: 295.0, y: 105.0 };
    let lead = FLIGHT_INTERCEPT + (centroid.x - 100.0).det_hypot(centroid.y - 100.0) * FLIGHT_SLOPE;
    let want = Vec2 {
        x: centroid.x + 10.0 * lead,
        y: centroid.y + 5.0 * lead,
    };
    assert!((aim.x - want.x).abs() < 1e-4, "{} vs {}", aim.x, want.x);
    assert!((aim.y - want.y).abs() < 1e-4, "{} vs {}", aim.y, want.y);
}

#[test]
fn an_empty_cluster_falls_back_to_the_target_as_one_sample() {
    let (mut w, i, t) = world(2, Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 300.0, y: 100.0 });
    w.units[t].vel = Vec2 { x: 12.0, y: -6.0 };
    let aim = aim_point(&w, i, t);
    let lead = FLIGHT_INTERCEPT + 200.0f32.det_hypot(0.0) * FLIGHT_SLOPE;
    assert!((aim.x - (300.0 + 12.0 * lead)).abs() < 1e-4);
    assert!((aim.y - (100.0 - 6.0 * lead)).abs() < 1e-4);
}

#[test]
fn smoothing_lerps_only_from_a_previous_engage() {
    let old = Vec2 { x: 0.0, y: 0.0 };
    let aim = Vec2 { x: 10.0, y: 20.0 };
    let half = smooth_aim(old, aim, 0.175, true);
    assert!((half.x - 5.0).abs() < 1e-6 && (half.y - 10.0).abs() < 1e-6);
    let full = smooth_aim(old, aim, 1.0, true);
    assert!((full.x - 10.0).abs() < 1e-6 && (full.y - 20.0).abs() < 1e-6);
    let direct = smooth_aim(Vec2 { x: 7.0, y: 7.0 }, aim, 0.05, false);
    assert_eq!((direct.x, direct.y), (aim.x, aim.y));
}
