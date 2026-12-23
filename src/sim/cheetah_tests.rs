//! Production-path tests for the Cheetah brain: the pounce decision, the leap,
//! the maul and the crowd gate (`c3e6031.pretty.js:23193-23437`).

use super::*;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn world() -> World {
    World::new(800.0, 800.0, 7)
}

fn push(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let i = w.units.len();
    w.units
        .push(mk_unit(i as u32, team, index_of(name), Vec2 { x, y }));
    i
}

fn cheetah(w: &mut World, x: f32, y: f32) -> usize {
    let i = push(w, "Cheetah", 0, x, y);
    w.units[i].facing = 0.0;
    w.units[i].react_time = 0.0;
    i
}

#[test]
fn a_seen_target_starts_a_charge() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    // 150 px is outside the 45..95 leap band, so the charge stays a charge.
    let t = push(&mut w, "Soldier", 1, 250.0, 100.0);
    step::step(&mut w, c, Some(t), None, DT);
    assert_eq!(w.units[c].cheetah.sub_state, SUB_CHARGE);
    assert_eq!(w.units[c].state, state::CHARGE);
    assert_eq!(w.units[c].cheetah.last_victim, t as i32);
    assert_eq!(w.units[c].cheetah.aim_x, w.units[t].generation);
    assert!((w.units[c].cheetah.timer - (w.time + 3.0)).abs() < 1e-5);
    assert!(matches!(w.units[c].cheetah.aim_y, 0 | 1));
}

#[test]
fn a_crowded_target_is_not_pounced() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    let t = push(&mut w, "Soldier", 1, 300.0, 100.0);
    // The target plus three friends within 60 px: `o - 1 >= 3`.
    for k in 0..3 {
        push(&mut w, "Soldier", 1, 300.0 + 10.0 * k as f32, 110.0);
    }
    step::step(&mut w, c, Some(t), None, DT);
    assert_ne!(w.units[c].cheetah.sub_state, SUB_CHARGE);
    assert_eq!(w.units[c].state, state::ALERT);
}

#[test]
fn a_light_target_at_leap_range_is_pounced_into_the_air() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    let t = push(&mut w, "Zombie", 1, 160.0, 100.0);
    w.units[c].cheetah.sub_state = SUB_CHARGE;
    w.units[c].cheetah.timer = w.time + 3.0;
    w.units[c].cheetah.last_victim = t as i32;
    w.units[c].cheetah.aim_x = w.units[t].generation;
    w.units[c].cheetah.aim_y = 1;
    brain(&mut w, c, Some(t), None, DT);
    let ch = &w.units[c].cheetah;
    assert!(ch.leaping);
    assert_eq!(ch.sub_state, SUB_LEAP);
    assert!(
        (ch.timer - (w.time + 0.22)).abs() < 1e-5,
        "d/330 clamped low"
    );
    assert!((ch.hop_start - w.time).abs() < 1e-6);
    assert!(w.units[c].vel.x > 0.0);
}

#[test]
fn a_light_target_in_reach_is_mauled_and_held() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    let t = push(&mut w, "Zombie", 1, 126.0, 100.0);
    w.units[c].cheetah.sub_state = SUB_CHARGE;
    w.units[c].cheetah.timer = w.time + 3.0;
    w.units[c].cheetah.last_victim = t as i32;
    w.units[c].cheetah.aim_x = w.units[t].generation;
    let hp = w.units[t].hp;
    brain(&mut w, c, Some(t), None, DT);
    assert!(
        (hp - w.units[t].hp - 15.0).abs() < 1e-4,
        "non-leap bite is 15"
    );
    assert!((w.units[t].stun - 1.25).abs() < 1e-5);
    assert!(w.units[t].vel.x > 0.0, "no shove");
    assert_eq!(w.units[c].cheetah.sub_state, SUB_BITE);
    assert_eq!(w.units[c].state, state::ENGAGE);
    assert!((w.units[c].cheetah.timer - (w.time + 0.95)).abs() < 1e-5);
}

#[test]
fn a_heavy_target_takes_the_short_blow_and_drops_the_charge() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    let t = push(&mut w, "Giant", 1, 132.0, 100.0);
    w.units[c].cheetah.sub_state = SUB_CHARGE;
    w.units[c].cheetah.timer = w.time + 3.0;
    w.units[c].cheetah.last_victim = t as i32;
    w.units[c].cheetah.aim_x = w.units[t].generation;
    let hp = w.units[t].hp;
    brain(&mut w, c, Some(t), None, DT);
    assert!((hp - w.units[t].hp - 20.0).abs() < 1e-4, "heavy blow is 20");
    assert_eq!(w.units[c].cheetah.sub_state, SUB_COOLDOWN);
    assert_eq!(w.units[c].state, state::IDLE);
}

#[test]
fn a_held_bite_stuns_faces_and_strikes_on_cooldown() {
    let mut w = world();
    let c = cheetah(&mut w, 100.0, 100.0);
    let t = push(&mut w, "Zombie", 1, 118.0, 100.0);
    w.units[c].cheetah.sub_state = SUB_BITE;
    w.units[c].cheetah.timer = w.time + 0.95;
    w.units[c].cheetah.last_victim = t as i32;
    w.units[c].cheetah.aim_x = w.units[t].generation;
    let hp = w.units[t].hp;
    brain(&mut w, c, Some(t), None, DT);
    assert!((hp - w.units[t].hp - 30.0).abs() < 1e-4, "bite is 30");
    assert!((w.units[t].stun - 0.25).abs() < 1e-5);
    assert!((w.units[c].facing - 0.0).abs() < 1e-5);
    // `integrate` decrements the cooldown in the same tick, so the 0.3 the blow
    // sets is read one dt later.
    assert!((w.units[c].cooldown - (0.3 - DT)).abs() < 1e-5);
}

#[test]
fn a_cooldown_retreats_from_the_threat_then_resumes() {
    let mut w = world();
    let c = cheetah(&mut w, 400.0, 400.0);
    w.units[c].cheetah.sub_state = SUB_COOLDOWN;
    w.units[c].cheetah.timer = w.time + 2.0;
    w.units[c].threat_x = 10.0;
    w.units[c].threat_y = 0.0;
    brain(&mut w, c, None, None, DT);
    assert!(w.units[c].vel.x < 0.0, "did not run from the threat");
    // Once the timer is spent the sub-state drops back to none.
    w.units[c].cheetah.timer = w.time;
    brain(&mut w, c, None, None, DT);
    assert_eq!(w.units[c].cheetah.sub_state, SUB_NONE);
    assert_eq!(w.units[c].state, state::IDLE);
}

#[test]
fn a_fleeing_cheetah_runs_from_its_target() {
    let mut w = world();
    let c = cheetah(&mut w, 400.0, 400.0);
    let t = push(&mut w, "Soldier", 1, 460.0, 400.0);
    w.units[c].state = state::FLEE;
    brain(&mut w, c, Some(t), None, DT);
    assert!(w.units[c].vel.x < 0.0, "a fleeing Cheetah did not run");
}
