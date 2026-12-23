//! The Snake body registry, dead FIFO and repulsion
//! (`c3e6031.pretty.js:21256-21309`, `:21065-21091`) through their production
//! methods.

use super::super::snake_bodies::{SnakeBodies, repel};
use super::super::world::{World, mk_unit};
use crate::sim::defs::index_of;
use crate::sim::snake_body::MAX_DEAD;
use crate::types::Vec2;

fn snake_world(n: usize) -> World {
    let mut w = World::new(800.0, 800.0, 3);
    for k in 0..n {
        let u = mk_unit(
            k as u32,
            0,
            index_of("Snake"),
            Vec2 {
                x: 100.0 + k as f32,
                y: 100.0,
            },
        );
        w.units.push(u);
    }
    w
}

#[test]
fn of_resets_on_a_new_generation_and_keeps_it_otherwise() {
    let mut r = SnakeBodies::default();
    {
        let b = r.of(0, 0);
        b.lay_out(10.0, 10.0, 0.0, 30.0, 0.0, 20.0);
        b.travelled = 5.0;
        b.swallowed(1.0, 0.2);
    }
    assert_eq!(r.of(0, 0).count, 12, "same generation keeps the ring");
    let b = r.of(1, 0);
    assert_eq!(b.count, 0);
    assert_eq!(b.length, 0.0);
    assert_eq!(b.travelled, 0.0);
    assert_eq!(b.meal_at, [-1.0; 4]);
    assert_eq!(b.sidle, 1.0);
}

#[test]
fn peek_needs_a_current_nonempty_body() {
    let mut r = SnakeBodies::default();
    assert!(r.peek(0, 0).is_none());
    r.of(0, 0).lay_out(0.0, 0.0, 0.0, 30.0, 0.0, 20.0);
    assert!(r.peek(0, 0).is_some());
    assert!(r.peek(1, 0).is_none(), "another generation is not current");
    r.of(0, 1);
    assert!(r.peek(0, 1).is_none(), "an empty body is not peeked");
}

#[test]
fn living_lists_only_live_current_bodies() {
    let mut w = snake_world(2);
    w.snakes.of(0, 0).lay_out(0.0, 0.0, 0.0, 30.0, 0.0, 20.0);
    w.snakes.of(0, 1).lay_out(0.0, 0.0, 0.0, 30.0, 0.0, 20.0);
    w.units[1].alive = false;
    let mut out = [0usize; 4];
    assert_eq!(w.snakes.living(&w.units, &mut out), 1);
    assert_eq!(out[0], 0);
    w.units[0].hp = 0.0;
    assert_eq!(w.snakes.living(&w.units, &mut out), 0);
}

#[test]
fn died_snapshots_and_keeps_the_last_32() {
    let mut w = snake_world(1);
    w.snakes.of(0, 0).lay_out(4.0, 5.0, 0.0, 30.0, 0.0, 20.0);
    for k in 0..40 {
        w.snakes.died(0, 0, (k as f32, 2.0, 5.5, 0), k as f32);
    }
    assert_eq!(w.snakes.dead().len(), MAX_DEAD);
    assert_eq!(w.snakes.dead()[0].time, 8.0, "oldest eight dropped");
    assert_eq!(w.snakes.dead()[31].time, 39.0);
    assert_eq!(w.snakes.dead()[31].body.count, 12);
}

#[test]
fn died_ignores_an_unknown_body() {
    let mut w = snake_world(1);
    w.snakes.died(0, 0, (0.0, 0.0, 5.5, 0), 1.0);
    assert!(w.snakes.dead().is_empty());
}

#[test]
fn clear_empties_bodies_and_dead() {
    let mut w = snake_world(1);
    w.snakes.of(0, 0).lay_out(0.0, 0.0, 0.0, 30.0, 0.0, 20.0);
    w.snakes.died(0, 0, (0.0, 0.0, 5.5, 0), 1.0);
    w.snakes.clear();
    assert!(w.snakes.peek(0, 0).is_none());
    assert!(w.snakes.dead().is_empty());
}

#[test]
fn repel_sums_toward_the_nearest_segment() {
    let mut w = snake_world(1);
    w.snakes
        .of(0, 0)
        .lay_out(100.0, 100.0, 0.0, 30.0, 0.0, 20.0);
    let mut out = [0.0f32; 2];
    let hits = repel(&w, 100.0, 96.0, 10.0, &mut out);
    assert_eq!(hits, 1);
    assert!(out[1] < 0.0, "pushed away from the body at 100,100");
}
