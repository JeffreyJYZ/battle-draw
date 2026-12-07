//! Footstep cadence: a moving unit footfalls at its stride cadence, a still one
//! never, and a brush without a step buffer stays silent.

use crate::sim::defs::index_of;
use crate::sim::world::{self, World};
use crate::sim::{step_sound, sway};
use crate::types::Vec2;

fn world_with(name: &str) -> World {
    let mut w = World::new(200.0, 200.0, 7);
    let u = world::mk_unit(0, 0, index_of(name), Vec2 { x: 50.0, y: 50.0 });
    w.units.push(u);
    w
}

/// Hold `speed` for `ticks` and count the step events the ring gained.
fn run(w: &mut World, speed: f32, ticks: usize) -> u64 {
    let start = w.sounds.written();
    for _ in 0..ticks {
        w.units[0].vel.x = speed;
        sway::step(&mut w.units[0], 1.0 / 60.0);
        step_sound::tick(w, 1.0 / 60.0);
    }
    w.sounds.written() - start
}

/// 10 s at 120 px/s over a stride of 3 radii (8.63): 1200 / 25.89 ~= 46 footfalls.
#[test]
fn a_moving_unit_emits_steps_at_the_stride_cadence() {
    let mut w = world_with("Soldier");
    let n = run(&mut w, 120.0, 600);
    assert!((43..=49).contains(&n), "{n} steps in 10 s");
}

#[test]
fn a_still_unit_emits_no_steps() {
    let mut w = world_with("Soldier");
    assert_eq!(run(&mut w, 0.0, 600), 0);
}

/// The bundle gives a plain Zombie no step buffer (`:8402-8414`).
#[test]
fn a_zombie_walks_without_footsteps() {
    let mut w = world_with("Zombie");
    assert_eq!(run(&mut w, 120.0, 600), 0);
}

/// The ring events a run queued since `start`, by name.
fn names(w: &World, start: u64) -> Vec<String> {
    (start..w.sounds.written())
        .filter_map(|s| w.sounds.kind_name(s))
        .collect()
}

fn run_named(w: &mut World, speed: f32, ticks: usize) -> Vec<String> {
    let start = w.sounds.written();
    for _ in 0..ticks {
        w.units[0].vel.x = speed;
        sway::step(&mut w.units[0], 1.0 / 60.0);
        step_sound::tick(w, 1.0 / 60.0);
    }
    names(w, start)
}

/// A slime's locomotion cycle queues Hop; a still slime never reaches it.
#[test]
fn a_hopping_slime_emits_hop_and_a_still_one_does_not() {
    let mut w = world_with("Slime");
    let moving = run_named(&mut w, 120.0, 600);
    assert!(!moving.is_empty(), "a moving slime never hopped");
    assert!(
        moving.iter().all(|n| n == "Hop"),
        "a slime emitted {moving:?}"
    );
    let mut still = world_with("Slime");
    assert!(
        run_named(&mut still, 0.0, 600).is_empty(),
        "a still slime hopped"
    );
}

/// Only the Slime names `slime-hop` (`:7491-7494`); a Soldier still steps.
#[test]
fn non_slime_never_emits_hop() {
    let mut w = world_with("Soldier");
    let all = run_named(&mut w, 120.0, 600);
    assert!(all.iter().any(|n| n == "Step"), "soldier should still step");
    assert!(all.iter().all(|n| n != "Hop"), "a soldier hopped");
}
