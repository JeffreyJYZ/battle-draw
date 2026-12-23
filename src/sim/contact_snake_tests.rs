//! The Snake's `m` call-site memory and speed (`c3e6031.pretty.js:20895`).
//! The weave `O` and the whole brain now live in `snake.rs`, tested there.

use super::{goal, memory};
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn snake(seed: u64) -> (World, usize) {
    let mut w = World::new(4000.0, 4000.0, seed);
    let mut u = mk_unit(0, 0, index_of("Snake"), Vec2 { x: 100.0, y: 100.0 });
    u.facing = 0.5;
    u.cohort = -1;
    w.units.push(u);
    (w, 0)
}

#[test]
fn snake_contact_memory_is_five() {
    assert_eq!(memory("Snake"), Some(5.0));
}

#[test]
fn snake_contact_goal_uses_run_speed() {
    let (mut w, i) = snake(29);
    w.join_cohort(0, 0);
    w.units[i].cohort = 0;
    w.units[i].state = crate::sim::state::IDLE;
    w.units[i].react_time = 0.5;
    w.cohorts[0].cx = 100.0;
    w.cohorts[0].cy = 100.0;
    w.cohorts[0].contact_x = 300.0;
    w.cohorts[0].contact_y = 100.0;
    w.cohorts[0].contact_age = 1.0;
    w.cohorts[0].contact_since = 0.0;
    w.time = 2.0;
    let g = goal(&w, i).expect("fresh contact goal");
    assert!(
        (g.x.det_hypot(g.y) - 158.0).abs() < 1e-4,
        "Snake uses runSpeed"
    );
}
