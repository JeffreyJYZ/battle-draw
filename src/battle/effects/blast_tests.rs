//! Blast rings: a kind-3 blast draws the reference's Shockwave, expanding and fading.

use super::*;
use crate::sim::world::World;
use rune::shape::Op;

/// Every stroke the effects pass paints, in paint order.
fn strokes(e: &Effects) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    let mut sh = rune::Shape::new();
    draw::behind_units(&mut sh, e);
    sh.ops
        .iter()
        .filter_map(|op| match op {
            Op::Stroke { points, color, .. } => Some((*color, points.clone())),
            _ => None,
        })
        .collect()
}

/// A ring's mean distance from its blast centre.
fn mean_radius(pts: &[[f32; 2]], at: [f32; 2]) -> f32 {
    let n = pts.len() as f32;
    pts.iter()
        .map(|p| (p[0] - at[0]).hypot(p[1] - at[1]))
        .sum::<f32>()
        / n
}

#[test]
fn a_kind_3_blast_draws_a_ring_that_expands_over_two_times_and_vanishes() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    // Prime on an empty fight, as the app's first frame does.
    e.update(&w, &sounds);
    w.time = 1.0;
    w.blasts.add(100.0, 100.0, 40.0, 1.0, 3);
    e.update(&w, &sounds);
    let a = strokes(&e);
    assert_eq!(a.len(), 1, "a kind-3 blast drew {} rings", a.len());
    w.time = 1.2;
    e.update(&w, &sounds);
    let b = strokes(&e);
    assert_eq!(b.len(), 1, "the ring did not survive one frame");
    let (ra, rb) = (
        mean_radius(&a[0].1, [100.0, 100.0]),
        mean_radius(&b[0].1, [100.0, 100.0]),
    );
    assert!(rb > ra, "the ring did not expand: {ra} then {rb}");
    assert!(b[0].0.a < a[0].0.a, "the ring did not fade");
    w.time = 1.4;
    e.update(&w, &sounds);
    assert!(strokes(&e).is_empty(), "the ring outlived its 0.4 s");
}

#[test]
fn other_blast_kinds_draw_no_shockwave() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds);
    w.time = 1.0;
    w.blasts.add(100.0, 100.0, 40.0, 1.0, 5);
    e.update(&w, &sounds);
    assert!(strokes(&e).is_empty(), "a barrel blast drew a Shockwave");
}

#[test]
fn a_ring_already_in_the_history_is_not_replayed() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    w.time = 1.0;
    w.blasts.add(100.0, 100.0, 40.0, 1.0, 3);
    e.update(&w, &sounds);
    assert!(
        strokes(&e).is_empty(),
        "the first frame replayed an old blast"
    );
}
