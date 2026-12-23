//! The Snake trail ring (`c3e6031.pretty.js:21140-21255`) through its
//! production methods. The registry and repulsion are in
//! `snake_registry_tests.rs`.

use super::super::snake_body::{CAPACITY, SnakeBody};

fn laid(length: f32, wave: f32) -> SnakeBody {
    let mut b = SnakeBody::default();
    b.lay_out(100.0, 100.0, 0.0, length, wave, 20.0);
    b
}

#[test]
fn lay_out_sets_length_and_pushes_the_tail_first() {
    let b = laid(30.0, 0.0);
    // ceil(30/3) + 2 = 12 points, head at 11.
    assert_eq!(b.length, 30.0);
    assert_eq!(b.count, 12);
    assert_eq!(b.head, 12);
    assert!((b.point_x(0) - 100.0).abs() < 1e-4, "head point");
    assert!(b.point_x(11) < b.point_x(0), "tail behind the head");
}

#[test]
fn track_pushes_one_point_per_three_px() {
    let mut b = laid(30.0, 0.0);
    let before = b.count;
    b.track(110.0, 100.0, 0.0);
    assert_eq!(b.count, before + 3, "10 px in 3 px segments");
    assert!((b.point_x(0) - 109.0).abs() < 1e-3);
}

#[test]
fn track_relays_on_a_jump_over_forty() {
    let mut b = laid(30.0, 0.0);
    b.track(300.0, 100.0, 1.0);
    assert_eq!(b.count, 12, "a re-lay, not 66 pushes");
    assert!((b.point_x(0) - 300.0).abs() < 1e-4);
}

#[test]
fn track_lays_out_an_empty_body() {
    let mut b = SnakeBody {
        length: 21.0,
        ..Default::default()
    };
    b.track(50.0, 50.0, 0.0);
    assert_eq!(b.count, 9);
    assert_eq!(b.length, 21.0);
}

#[test]
fn sample_walks_the_path_at_the_step() {
    let b = laid(60.0, 0.0);
    let mut ox = [0.0f32; 16];
    let mut oy = [0.0f32; 16];
    let mut od = [0.0f32; 16];
    let h = b.sample(100.0, 100.0, 10.0, &mut ox, &mut oy, &mut od);
    assert_eq!(h, 7, "start plus 10..60");
    assert!((od[1] - 10.0).abs() < 1e-4);
    assert!((od[6] - 60.0).abs() < 1e-4);
    assert!(ox[6] < ox[1], "sampled back along the trail");
}

#[test]
fn swallowed_fills_the_oldest_meal_slot() {
    let mut b = SnakeBody::default();
    for k in 0..5 {
        b.swallowed(k as f32, 0.1 * k as f32);
    }
    assert_eq!(b.meal_at, [4.0, 1.0, 2.0, 3.0], "slot 0 was oldest");
    assert_eq!(b.meal_size[0], 0.4);
}

#[test]
fn copy_from_takes_only_the_path_and_meals() {
    let mut src = laid(30.0, 0.0);
    src.meal_at[2] = 3.0;
    src.travelled = 9.0;
    src.weave = 0.3;
    src.sidle = -1.0;
    let mut dst = SnakeBody::default();
    dst.copy_from(&src);
    assert_eq!(dst.count, src.count);
    assert_eq!(dst.head, src.head);
    assert_eq!(dst.meal_at, src.meal_at);
    assert_eq!(dst.travelled, 0.0, "travelled is not copied");
    assert_eq!(dst.weave, 0.0, "weave is not copied");
    assert_eq!(dst.sidle, 1.0, "sidle is not copied");
}

#[test]
fn a_full_ring_wraps_without_growing() {
    let mut b = SnakeBody::default();
    for k in 0..CAPACITY + 10 {
        b.push(k as f32, 0.0);
    }
    assert_eq!(b.count, CAPACITY);
    assert_eq!(b.head, (CAPACITY + 10) % CAPACITY);
}
