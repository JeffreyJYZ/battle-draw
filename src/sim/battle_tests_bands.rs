//! Holding phase and result bands: the extracted round gate and outcome bands.

use super::*;
use crate::sim::battle::WIN_GRACE;

fn line(brush: u32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 360.0 }, Vec2 { x: 900.0, y: 360.0 }],
            width: 10.0,
            brush,
        }],
    }
}

fn army(brush: u32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 360.0 }, Vec2 { x: 200.0, y: 360.0 }],
            width: 10.0,
            brush,
        }],
    }
}

#[test]
fn a_new_battle_is_held() {
    // Extracted `sim.holding` starts true (`c3e6031.pretty.js:10419`).
    let b = battle::Battle::new_normal(&line(0), &line(0), 1);
    assert!(!b.started, "a fresh battle waits for Start");
    assert!(!b.done);
}

#[test]
fn a_held_battle_does_not_tick() {
    // `holding` freezes clock, units and samples (`:6169`, `:6690`).
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 7);
    let snapshot: Vec<(f32, f32, f32)> = b
        .world
        .units
        .iter()
        .map(|u| (u.pos.x, u.pos.y, u.hp))
        .collect();
    for _ in 0..120 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.time, 0.0, "the clock must not move");
    assert_eq!(b.duration, 0.0);
    assert!(b.world.samples.is_empty(), "nothing is sampled while held");
    let after: Vec<(f32, f32, f32)> = b
        .world
        .units
        .iter()
        .map(|u| (u.pos.x, u.pos.y, u.hp))
        .collect();
    assert_eq!(snapshot, after, "every unit stays exactly in place");
}

#[test]
fn start_releases_the_gate_once() {
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 2);
    assert!(!b.started);
    b.started = true;
    b.tick(1.0 / 60.0);
    assert!(b.world.time > 0.0, "a started battle advances");
}

#[test]
fn a_team_battle_also_holds() {
    // `setTeams(true)` clears and re-holds (`:10411-10414`, `10435`).
    let b = battle::Battle::new_team(&line(0), &line(0), 3);
    assert!(!b.started);
}

#[test]
fn a_win_needs_the_one_point_two_second_grace() {
    // `t.time - this.overSince >= 1.2` (`c3e6031.pretty.js:10455`).
    assert_eq!(WIN_GRACE, 1.2);
    let d = army(super::defs::index_of("Soldier") as u32);
    // 2026-12-16: team mode; `watchRound` is team-only (`:10446`).
    let mut b = battle::Battle::new_team(&d, &d, 9);
    b.started = true;
    // Both sides fielded, then one side is wiped.
    b.fielded = [true, true];
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = false;
            u.hp = 0.0;
        }
    }
    // The first tick records `over_since` but must not declare.
    b.check_win();
    assert!(!b.done, "the grace has not elapsed");
    let since = b.over_since.expect("over_since recorded");
    // Advance the clock almost to the grace and re-check.
    b.world.time = since + WIN_GRACE - 0.01;
    b.check_win();
    assert!(!b.done, "still inside the grace");
    b.world.time = since + WIN_GRACE;
    b.check_win();
    assert!(b.done, "the grace elapsed");
    assert_eq!(b.winner, Some(0));
}

#[test]
fn a_side_that_never_fielded_cannot_win_by_the_other_being_empty() {
    // `this.fielded[0] && this.fielded[1]` guard (`:10449-10451`).
    let d = army(super::defs::index_of("Soldier") as u32);
    let empty = Drawing { strokes: vec![] };
    // 2026-12-16: team mode, the only mode whose watch resolves a result.
    let mut b = battle::Battle::new_team(&d, &empty, 4);
    b.started = true;
    b.world.time = 100.0;
    b.check_win();
    assert!(!b.done, "an empty draw is not a loss");
}

#[test]
fn a_side_returning_before_the_grace_cancels_the_win() {
    // The win clock resets when the wiped side returns (`:10454`).
    let d = army(super::defs::index_of("Soldier") as u32);
    // 2026-12-16: team mode, the only mode whose watch resolves a result.
    let mut b = battle::Battle::new_team(&d, &d, 6);
    b.started = true;
    b.fielded = [true, true];
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = false;
        }
    }
    b.check_win();
    assert!(b.over_since.is_some());
    // A survivor revives the side: the clock resets.
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = true;
            u.hp = 1.0;
        }
    }
    b.check_win();
    assert!(b.over_since.is_none());
    assert!(!b.done);
}

/// Bundle `watchRound` needs `teams && !holding` (`c3e6031.pretty.js:10446`).
/// Fail-on-old: the old watch gated only on `started`, so a normal round ended.
#[test]
fn a_normal_round_never_declares_a_winner() {
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 9);
    b.started = true;
    b.fielded = [true, true];
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = false;
            u.hp = 0.0;
        }
    }
    // The watch never runs in normal mode, so the grace clock cannot be
    // armed by a tick. Seed it and genuinely let the grace elapse; the old
    // ungated watch would declare a winner here.
    b.over_since = Some(b.world.time);
    b.world.time += WIN_GRACE;
    b.tick(1.0 / 60.0);
    assert!(!b.done, "a normal round declared a winner");
    assert!(b.winner.is_none(), "a normal round has a winner");
    b.check_win();
    assert!(!b.done, "a direct check also declared a winner");
}

/// While held the bundle clamps each body to its team half (`:17044-17049`).
/// Fail-on-old: the held tick left x = 700 on the right half.
#[test]
fn a_held_team_unit_is_clamped_to_its_team_half() {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_team(&empty, &empty, 5);
    let soldier = super::defs::index_of("Soldier");
    b.world
        .units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 700.0, y: 360.0 }));
    b.world
        .units
        .push(world::mk_unit(1, 1, soldier, Vec2 { x: 500.0, y: 360.0 }));
    b.tick(1.0 / 60.0);
    let left = &b.world.units[0];
    assert!(
        left.pos.x <= 640.0 - left.radius + 1e-4,
        "left unit held at {}",
        left.pos.x
    );
    let right = &b.world.units[1];
    assert!(
        right.pos.x >= 640.0 + right.radius - 1e-4,
        "right unit held at {}",
        right.pos.x
    );
    assert_eq!(b.world.time, 0.0, "a held round must not advance the clock");
}
