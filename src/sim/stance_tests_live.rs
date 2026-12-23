//! Stance driven by a live [`crate::sim::battle::Battle::tick`], not by an isolated stance call.
//!
//! This is the test that proves the `holdsGround` stop (`c3e6031.pretty.js:12898-12901`) actually
//! opens the brain's no-goal gate: without it every engaged unit is permanently in motion, the
//! prone roll never fires and a climber never gets a quiet moment to look for a tree.

use super::stance_tests_fixtures::{live_battle, live_tree};
use crate::sim::fmath::Det;

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::stance::STILL_EPS;
use crate::types::Vec2;

/// Run a battle and report the deepest each stance ramp got, plus stillness.
struct Seen {
    prone: f32,
    perch: u32,
    climb: f32,
    still_snipers: usize,
    still_with_target: usize,
    max_prone_units: usize,
    max_perch_units: usize,
}

fn run(b: &mut Battle, ticks: usize) -> Seen {
    let mut s = Seen {
        prone: 0.0,
        perch: 0,
        climb: 0.0,
        still_snipers: 0,
        still_with_target: 0,
        max_prone_units: 0,
        max_perch_units: 0,
    };
    for _ in 0..ticks {
        b.tick_force(1.0 / 60.0);
        let mut prone_now = 0;
        let mut perch_now = 0;
        let mut still_now = 0;
        let mut held_now = 0;
        for u in &b.world.units {
            if u.stance.prone > s.prone {
                s.prone = u.stance.prone;
            }
            if u.stance.climb > s.climb {
                s.climb = u.stance.climb;
            }
            if u.stance.perch > 0 {
                s.perch = u.stance.perch;
                perch_now += 1;
            }
            if u.stance.prone > 0.0 {
                prone_now += 1;
            }
            if u.vel.x.det_hypot(u.vel.y) <= STILL_EPS {
                still_now += 1;
                if u.target.is_some() {
                    held_now += 1;
                }
            }
        }
        s.max_prone_units = s.max_prone_units.max(prone_now);
        s.max_perch_units = s.max_perch_units.max(perch_now);
        s.still_snipers = s.still_snipers.max(still_now);
        s.still_with_target = s.still_with_target.max(held_now);
    }
    s
}

#[test]
fn a_live_battle_stops_a_sniper_and_lets_it_go_prone() {
    let mut b = live_battle(index_of("Sniper"), 12, 1);
    // 2026-12-23: targetless Snipers now take the bundle's post-hold_alert
    // Idle fallthrough instead of advancing into sight, so pull the right rank
    // inside the 500 px sight range this test needs to reach the hold.
    for u in &mut b.world.units {
        if u.team == 1 {
            u.pos.x = 700.0;
        }
    }
    let seen = run(&mut b, 900);
    println!(
        "SNIPERS prone={:.3} units_prone_max={} perch={} climb={:.3} still_max={}",
        seen.prone, seen.max_prone_units, seen.perch, seen.climb, seen.still_snipers
    );
    assert!(
        seen.still_snipers > 0,
        "no sniper ever came to rest: the holdsGround stop never engaged"
    );
    // The hold must be a real stop, not a lucky sample: some sniper has to be still *with* a
    // target, which is the state the prone roll needs.
    assert!(
        seen.still_with_target > 0,
        "no sniper ever stood still while holding a target"
    );
    assert!(seen.prone > 0.0, "no sniper ever went prone");
}

#[test]
fn a_live_battle_lets_an_ape_take_a_tree_and_hang() {
    // The ape's perch needs a quiet moment near a tree; both sides get one at their start line, so
    // the tree sits within the 170 px query of the left rank.
    let mut b = live_battle(index_of("Ape"), 12, 2);
    live_tree(&mut b, Vec2 { x: 240.0, y: 300.0 });
    live_tree(&mut b, Vec2 { x: 300.0, y: 500.0 });
    let seen = run(&mut b, 900);
    println!(
        "APES prone={:.3} perch={} units_perched_max={} climb={:.3} still_max={}",
        seen.prone, seen.perch, seen.max_perch_units, seen.climb, seen.still_snipers
    );
    assert!(seen.perch > 0, "no ape ever took a tree in a live battle");
}

#[test]
fn the_live_battle_stance_is_deterministic() {
    fn once() -> (f32, u32, f32) {
        let mut b = live_battle(index_of("Sniper"), 8, 3);
        let s = run(&mut b, 400);
        (s.prone, s.perch, s.climb)
    }
    assert_eq!(once(), once(), "a live battle must replay identically");
}
