//! Footstep cadence: a moving unit footfalls at its stride cadence, a still one
//! never, and a brush without a step buffer stays silent.

use crate::sim::defs::index_of;
use crate::sim::world::{self, World};
use crate::sim::{slime, step_sound, sway};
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

/// A slime's Hop is its leap landing (`src/sim/slime.rs`), never its footfall:
/// 10 s of the step cadence emits none, and one forced leap landing emits exactly
/// one, so the two sources stay distinguishable.
#[test]
fn a_slime_hop_comes_from_the_leap_not_the_footfall() {
    let mut w = world_with("Slime");
    let step_start = w.sounds.written();
    for _ in 0..600 {
        w.units[0].vel.x = 120.0;
        sway::step(&mut w.units[0], 1.0 / 60.0);
        step_sound::tick(&mut w, 1.0 / 60.0);
    }
    let footfall_hops = (step_start..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some("Hop"))
        .count();
    assert_eq!(footfall_hops, 0, "the footfall cadence emitted Hop");
    // One forced leap: the landing is the only Hop after it.
    w.units[0].slime.next_hop = 0.0;
    let leap_start = w.sounds.written();
    for _ in 0..40 {
        w.time += 1.0 / 60.0;
        slime::tick(&mut w, 0, None);
    }
    let landing_hops = (leap_start..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some("Hop"))
        .count();
    assert_eq!(landing_hops, 1, "a leap landing must emit exactly one Hop");
}

/// Only the Slime names `slime-hop` (`:7491-7494`); a Soldier still steps.
#[test]
fn non_slime_never_emits_hop() {
    let mut w = world_with("Soldier");
    let all = run_named(&mut w, 120.0, 600);
    assert!(all.iter().any(|n| n == "Step"), "soldier should still step");
    assert!(all.iter().all(|n| n != "Hop"), "a soldier hopped");
}

/// `n` bodies of `brush` in cohort 0, with the cohort's march flags set.
fn marching_world(brush: &str, n: usize, charging: bool) -> World {
    let mut w = world_with(brush);
    w.cohorts.resize(1, Default::default());
    w.cohorts[0].marching = true;
    w.cohorts[0].charging = charging;
    w.units[0].cohort = 0;
    for i in 1..n {
        let mut u = world::mk_unit(i as u32, 0, index_of(brush), Vec2 { x: 50.0, y: 50.0 });
        u.cohort = 0;
        w.units.push(u);
    }
    w
}

/// The Roman footstep skip (`c3e6031.pretty.js:8417-8424`): four marching Romans
/// make the march heard, and every Roman step is dropped.
#[test]
fn a_marching_roman_cohort_is_skipped_while_march_heard() {
    let mut w = marching_world("Roman", 4, false);
    assert_eq!(run(&mut w, 120.0, 600), 0, "a skipped Roman still stepped");
}

#[test]
fn three_marching_romans_below_the_threshold_still_step() {
    let mut w = marching_world("Roman", 3, false);
    assert!(run(&mut w, 120.0, 600) > 0, "three Romans went silent");
}

#[test]
fn a_charging_roman_cohort_still_steps() {
    let mut w = marching_world("Roman", 4, true);
    assert!(run(&mut w, 120.0, 600) > 0, "a charging cohort was skipped");
}

#[test]
fn a_marching_soldier_cohort_still_steps() {
    let mut w = marching_world("Soldier", 4, false);
    assert!(run(&mut w, 120.0, 600) > 0, "a non-Roman was skipped");
}
