//! Rounds that used to stall, pinned by the mechanism that now frees them.
//!
//! Every case here is a state the port could enter and leave only by ending
//! the round early. The fix is in the simulation, not in a clock: the win
//! watch still ends a round only on a side at zero (`c3e6031.pretty.js:10443-10457`).
//! 2026-12-16: these fixtures use `new_team`, because `watchRound` resolves a
//! winner only in team mode (`:10446`); a normal round can never finish.

use super::*;
use crate::sim::ai;
use crate::sim::battle::Battle;
use crate::sim::step_move;

fn run_to_done(b: &mut Battle, bound: u64) -> u64 {
    let mut t = 0u64;
    while !b.done && t < bound {
        b.tick(1.0 / 60.0);
        t += 1;
    }
    t
}

/// Two Soldiers below half HP at opposite edges. The port used to send a
/// wounded unit to Flee for its HP alone (`c3e6031.pretty.js:4319` is a
/// threat weight, not a state rule), and a forced Flee could never rally
/// (`:6141-6143`), so both ran outward, pinned on the field clamp and stayed
/// there for the whole round.
#[test]
fn wounded_remnants_at_opposite_edges_end_the_round() {
    let empty = Drawing::default();
    let mut b = Battle::new_team(&empty, &empty, 11);
    let soldier = defs::index_of("Soldier");
    let mut a = world::mk_unit(0, 0, soldier, Vec2 { x: 4.0, y: 360.0 });
    let mut c = world::mk_unit(
        1,
        1,
        soldier,
        Vec2 {
            x: 1276.0,
            y: 360.0,
        },
    );
    a.hp = a.max_hp * 0.4;
    c.hp = c.max_hp * 0.4;
    // 2026-12-23: give each remnant its team cohort so the bundle's hunt-intel
    // branch can feed `m`; an ungrouped targetless Soldier now follows the
    // bundle's Idle+reload false branch and never advances.
    b.world.join_cohort(0, 0);
    b.world.join_cohort(1, 1);
    a.cohort = 0;
    c.cohort = 1;
    b.world.units.push(a);
    b.world.units.push(c);
    b.start_counts = [1, 1];
    b.started = true;
    let t = run_to_done(&mut b, 6_000);
    println!(
        "wounded remnants: done={} ticks={t} winner={:?} alive=({},{})",
        b.done,
        b.winner,
        b.world.alive_of(0),
        b.world.alive_of(1)
    );
    assert!(b.done, "wounded remnants never resolved in {t} ticks");
    assert!(
        b.winner.is_some(),
        "the round ended with both sides standing, which no clock invented"
    );
}

/// Forty units a side interleaved into two touching blobs: crowding and
/// mutual separation, the second family a massed drawing can produce.
#[test]
fn interleaved_blobs_clear_themselves() {
    let empty = Drawing::default();
    let mut b = Battle::new_team(&empty, &empty, 5);
    let soldier = defs::index_of("Soldier");
    for k in 0..40u32 {
        let x = 620.0 + (k % 8) as f32 * 6.0;
        let y = 200.0 + (k / 8) as f32 * 6.0;
        b.world
            .units
            .push(world::mk_unit(k, 0, soldier, Vec2 { x, y }));
    }
    for k in 40..80u32 {
        let j = k - 40;
        let x = 660.0 + (j % 8) as f32 * 6.0;
        let y = 200.0 + (j / 8) as f32 * 6.0;
        b.world
            .units
            .push(world::mk_unit(k, 1, soldier, Vec2 { x, y }));
    }
    b.start_counts = [40, 40];
    b.started = true;
    let t = run_to_done(&mut b, 6_000);
    println!(
        "interleaved blobs: done={} ticks={t} winner={:?} alive=({},{})",
        b.done,
        b.winner,
        b.world.alive_of(0),
        b.world.alive_of(1)
    );
    assert!(b.done, "interleaved blobs never resolved in {t} ticks");
}

/// Two holds-ground Snipers in the band between weapon reach and sight.
/// The bundle leaves both in `Alert` with no goal (`c3e6031.pretty.js:
/// 12898-12901`, `:12976-12995`), so they stand at each other for the rest of
/// the round. The port's hold expires after `HOLD_PATIENCE`, and the pair then
/// closes and fights; seed 2 of `battles_terminate` fields 252 Snipers, so this
/// state is reachable from an ordinary drawing.
#[test]
fn a_holds_ground_stand_off_expires_and_the_round_ends() {
    let empty = Drawing::default();
    let mut b = Battle::new_team(&empty, &empty, 13);
    let sniper = defs::index_of("Sniper");
    let mut a = world::mk_unit(0, 0, sniper, Vec2 { x: 400.0, y: 360.0 });
    let mut c = world::mk_unit(1, 1, sniper, Vec2 { x: 885.0, y: 360.0 });
    for (u, foe) in [(&mut a, 1usize), (&mut c, 0usize)] {
        u.state = state::ALERT;
        u.target = Some(foe);
        u.react_target = Some(foe);
        u.next_think = u64::MAX;
    }
    b.world.units.push(a);
    b.world.units.push(c);
    b.start_counts = [1, 1];
    b.started = true;
    let t = run_to_done(&mut b, 6_000);
    println!(
        "sniper stand-off: done={} ticks={t} winner={:?} alive=({},{})",
        b.done,
        b.winner,
        b.world.alive_of(0),
        b.world.alive_of(1)
    );
    assert!(b.done, "the stand-off never resolved in {t} ticks");
}

/// A Sniper with its target inside weapon range keeps its hold indefinitely:
/// every shot resets `fired_at`, so the patience never accrues. The other
/// half of the same rule, where nothing can be shot, is the stand-off test
/// above.
#[test]
fn a_holds_ground_unit_that_keeps_shooting_never_advances() {
    let empty = Drawing::default();
    let mut b = Battle::new_team(&empty, &empty, 15);
    let sniper = defs::index_of("Sniper");
    let giant = defs::index_of("Giant");
    let mut s = world::mk_unit(0, 0, sniper, Vec2 { x: 400.0, y: 360.0 });
    s.next_think = u64::MAX;
    s.state = state::ENGAGE;
    s.target = Some(1);
    s.react_target = Some(1);
    // A Giant's 2200 HP outlasts the window, so the exchange keeps going.
    let mut g = world::mk_unit(1, 1, giant, Vec2 { x: 700.0, y: 360.0 });
    g.hp = 1e6;
    g.max_hp = 1e6;
    g.stun = 1e9;
    g.next_think = u64::MAX;
    b.world.units.push(s);
    b.world.units.push(g);
    b.start_counts = [1, 1];
    b.started = true;
    let hp0 = b.world.units[1].hp;
    let mut advanced = false;
    for _ in 0..60 * 25 {
        b.tick(1.0 / 60.0);
        if b.world.units[0].state == state::ADVANCE {
            advanced = true;
        }
    }
    let dealt = hp0 - b.world.units[1].hp;
    println!(
        "shooting hold: state={} advanced={advanced} damage={dealt:.0} fired_at={:.1}",
        b.world.units[0].state, b.world.units[0].fired_at
    );
    assert!(dealt > 0.0, "the sniper never got a shot off");
    assert!(
        !advanced,
        "a sniper that keeps shooting must never walk in, but it advanced"
    );
}

/// Extracted `odds` is a 110 px radius sum (`c3e6031.pretty.js:4350-4385`).
/// Reading the target's strength at any distance latched "bad odds" forever,
/// so a routed unit could never reach its rally target.
#[test]
fn odds_only_count_enemies_within_the_radius() {
    let mut w = world::World::new(1280.0, 720.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 640.0, y: 360.0 }));
    assert_eq!(ai::odds(&w, 0, None), 0.0, "a lone unit has no bad odds");
    w.units
        .push(world::mk_unit(1, 1, soldier, Vec2 { x: 695.0, y: 360.0 }));
    let near = ai::odds(&w, 0, Some(1));
    println!("odds with one enemy at 55 px: {near:.3}");
    assert!(near > 0.0, "a close enemy must raise odds");
    w.units[1].pos = Vec2 { x: 900.0, y: 360.0 };
    assert_eq!(
        ai::odds(&w, 0, Some(1)),
        0.0,
        "an enemy past 110 px contributes nothing"
    );
}

/// Extracted flee (`c3e6031.pretty.js:11526-11535`): the 90 px edge band
/// pushes a routing unit back inward, so it turns along the boundary instead
/// of walking into the clamp and stopping.
#[test]
fn a_fleeing_unit_turns_away_from_the_edge() {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = defs::index_of("Soldier");
    w.units
        .push(world::mk_unit(0, 0, soldier, Vec2 { x: 4.0, y: 300.0 }));
    // The threat points down-right, so the raw flee direction is up-left and
    // would carry the unit into the left wall; the band must turn it inward.
    w.units[0].threat_x = 0.4;
    w.units[0].threat_y = 0.9165;
    let goal = step_move::flee_goal(&mut w, 0, None, 100.0, 1.0 / 60.0);
    println!("flee goal at the wall: ({:.1}, {:.1})", goal.x, goal.y);
    assert!(
        goal.x > 0.0,
        "the edge band must push the unit back inside, got {goal:?}"
    );
    // Mid-field the same call still runs straight away from the threat.
    w.units[0].pos = Vec2 { x: 300.0, y: 300.0 };
    w.units[0].threat_x = -1.0;
    w.units[0].threat_y = 0.0;
    let open = step_move::flee_goal(&mut w, 0, None, 100.0, 1.0 / 60.0);
    assert!(
        open.x > 0.0 && open.y.abs() < 1e-3,
        "open field flees straight away, got {open:?}"
    );
}
