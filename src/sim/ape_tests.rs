//! Ape brain arms through the production `step` dispatch
//! (`c3e6031.pretty.js:17239-17712`): init, the onDamaged rage gate, the smash
//! wind-up and strike with its blast and dust, the hurl grab, the chest beat
//! hold, the no-target wander and a non-Ape control.

use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

const DT: f32 = 1.0 / 60.0;

#[test]
fn init_draws_a_sub_second_cooldown() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    super::init(&mut w, i);
    assert!(w.units[i].cooldown >= 0.0 && w.units[i].cooldown < 0.7);
}

#[test]
fn a_five_point_blow_enrages_and_a_smaller_one_does_not() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    crate::sim::damage::apply(&mut w, i, 4.0, -1);
    assert_eq!(w.units[i].ape.rage, 0.0, "under 5 does not enrage");
    crate::sim::damage::apply(&mut w, i, 5.0, -1);
    assert_eq!(w.units[i].ape.rage, 5.0, "5 enrages for five seconds");
}

#[test]
fn a_close_target_starts_the_smash_and_it_strikes_on_the_timer() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Alligator", 1, 315.0, 300.0);
    w.units[i].cooldown = 0.0;
    w.units[i].react_time = 0.0;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].sub_state, super::SUB_SMASH);
    let armed = w.units[i].timer;
    // The bundle number as a literal (`P = 0.45`, `:17226`), so a wrong
    // constant fails here too.
    assert!((armed - 0.45).abs() < 1e-5);
    let hp = w.units[e].hp;
    for _ in 0..40 {
        w.time += DT;
        w.tick += 1;
        step(&mut w, i, Some(e), None, DT);
        if w.units[e].hp < hp {
            break;
        }
    }
    let lost = hp - w.units[e].hp;
    assert!((lost - 46.0).abs() <= 6.5, "strike is 46 +- 6, lost {lost}");
}

#[test]
fn the_smash_strike_writes_a_blast_and_three_dust() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 315.0, 300.0);
    w.units[i].react_time = 0.0;
    w.units[i].sub_state = super::SUB_SMASH;
    w.units[i].timer = 0.1;
    w.units[i].facing = 0.0;
    step(&mut w, i, Some(e), None, DT);
    assert!(w.blasts.written() >= 1, "the strike rings a blast");
    assert!(w.dust.written() >= 3, "the strike puffs dust");
    assert_eq!(w.units[i].stance.attack, 1.0);
}

#[test]
fn a_light_enemy_is_grabbed_and_hurled() {
    let mut w = World::new(800.0, 800.0, 11);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 420.0, 300.0);
    w.units[i].cooldown = 5.0;
    w.units[i].react_time = 0.0;
    w.units[i].ape.next_throw = 0.0;
    let mut grabbed = false;
    for _ in 0..200 {
        w.time += DT;
        w.tick += 1;
        step(&mut w, i, Some(e), None, DT);
        if w.units[e].hurled {
            grabbed = true;
            break;
        }
    }
    assert!(
        grabbed,
        "not grabbed: sub {} victim {} d {} hurled {}",
        w.units[i].sub_state,
        w.units[i].ape.victim,
        (w.units[e].pos.x - w.units[i].pos.x).hypot(w.units[e].pos.y - w.units[i].pos.y),
        w.units[e].hurled
    );
    let held = w.units[i].sub_state;
    assert_eq!(held, super::SUB_HURL_HOLD);
}

#[test]
fn the_chest_beat_holds_alert_then_expires() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 700.0, 300.0);
    w.units[i].react_time = 0.0;
    w.units[i].sub_state = super::SUB_BEAT;
    w.units[i].timer = 1.0;
    let p = w.units[i].pos;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::ALERT);
    assert_eq!(w.units[i].pos.x, p.x, "the beat holds the body");
    w.units[i].timer = -1.0;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].sub_state, 0, "the beat clears on its timer");
}

#[test]
fn a_targetless_ape_falls_back_to_the_idle_wander() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    for _ in 0..5 {
        w.time += DT;
        w.tick += 1;
        step(&mut w, i, None, None, DT);
    }
    assert_eq!(w.units[i].state, state::IDLE);
}

#[test]
fn a_non_ape_never_touches_the_ape_state() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Soldier", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 600.0, 300.0);
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].ape.rage, 0.0);
    assert_eq!(w.units[i].ape.victim, -1);
    assert_eq!(w.units[i].sub_state, 0);
}

/// The extracted module constants (`c3e6031.pretty.js:17219-17236`,
/// `:17661-17662`), written as literals so a wrong port fails on its own.
#[test]
fn the_bundle_constants_are_exact() {
    assert_eq!(super::SMASH_TIME, 0.45);
    assert_eq!(super::SMASH_STRIKE_AT, 0.6);
    assert_eq!(super::SMASH_DAMAGE, 46.0);
    assert_eq!(super::SMASH_TRAMPLE, 1.2);
    assert_eq!(super::SMASH_SPEED, 0.75);
    assert_eq!(super::SMASH_REACH, 1.2);
    assert_eq!(super::HURL_TIME, 0.55);
    assert_eq!(super::BEAT_TIME, 1.2);
    assert_eq!(super::BEAT_RADIUS, 140.0);
    assert_eq!(super::RAGE_SPEED, 1.25);
    assert_eq!(super::LEAP_UP, 120.0);
    assert_eq!(super::SLAM_DAMAGE, 60.0);
    assert_eq!(super::SLAM_BLAST, 26.0);
    assert_eq!(super::SLAM_BLAST_KIND, 3);
    assert_eq!(super::SLAM_PUSH, 190.0);
    assert_eq!(super::SLAM_STUN, 0.6);
}
