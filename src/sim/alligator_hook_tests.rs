//! The Alligator's init draw and damage hook through the production
//! `damage` dispatch (`c3e6031.pretty.js:2167-2184`, `:2344-2359`).

use super::{JAWS_LOCK, SUB_ENGAGE};
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

#[test]
fn init_draws_one_angle_per_alligator_in_spawn_order() {
    let mut w = World::new(1280.0, 720.0, 42);
    let a = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
    let s = spawn(&mut w, "Soldier", 0, 200.0, 100.0);
    let b = spawn(&mut w, "Alligator", 1, 300.0, 100.0);
    let mut r = w.rng.clone();
    let ea = r.next_f32() * std::f32::consts::TAU;
    let eb = r.next_f32() * std::f32::consts::TAU;
    let after = r.next_f32();
    let s0 = w.units[s].wander;
    for i in 0..w.units.len() {
        super::init(&mut w, i);
    }
    assert_eq!(
        w.units[a].wander, ea,
        "first Alligator takes the first draw"
    );
    assert_eq!(
        w.units[b].wander, eb,
        "second takes the next, in spawn order"
    );
    assert_eq!(w.units[s].wander, s0, "a Soldier draws nothing");
    assert_eq!(w.rng.clone().next_f32(), after, "exactly two draws spent");
}

#[test]
fn on_damaged_locks_the_victim_and_charges_only_above_twenty_percent() {
    let mut w = World::new(1280.0, 720.0, 1);
    let g = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
    let s = spawn(&mut w, "Soldier", 1, 140.0, 100.0);
    w.units[g].hp = 0.5 * w.units[g].max_hp;
    let before = w.sounds.written();
    damage::apply(&mut w, g, 10.0, s as i32);
    assert_eq!(w.units[g].sub_state, JAWS_LOCK);
    assert_eq!(w.units[g].alligator.last_victim, s as i32);
    assert_eq!(w.units[g].target, Some(s));
    assert_eq!(w.units[g].timer, w.time + 7.0);
    assert_eq!(w.sounds.written(), before + 2, "Hurt then Charge");

    // Below 20% after the blow: the hook returns before M, so no new lock.
    let mut w = World::new(1280.0, 720.0, 1);
    let g = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
    let s = spawn(&mut w, "Soldier", 1, 140.0, 100.0);
    w.units[g].hp = 0.21 * w.units[g].max_hp;
    let before = w.sounds.written();
    damage::apply(&mut w, g, 10.0, s as i32);
    assert_eq!(w.units[g].sub_state, 0, "no lock below the threshold");
    assert_eq!(w.sounds.written(), before + 1, "only the Hurt");
}

#[test]
fn on_damaged_ignores_a_friendly_or_dead_attacker() {
    for friendly in [true, false] {
        let mut w = World::new(1280.0, 720.0, 1);
        let g = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
        let s = spawn(
            &mut w,
            "Soldier",
            if friendly { 0 } else { 1 },
            140.0,
            100.0,
        );
        if !friendly {
            w.units[s].alive = false;
        }
        let before = w.sounds.written();
        damage::apply(&mut w, g, 10.0, s as i32);
        assert_eq!(w.units[g].sub_state, 0);
        assert_eq!(w.sounds.written(), before + 1, "no Charge");
    }
}

#[test]
fn a_repeat_hit_from_the_locked_victim_skips_the_charge() {
    let mut w = World::new(1280.0, 720.0, 3);
    let g = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
    let a = spawn(&mut w, "Soldier", 1, 130.0, 100.0);
    let b = spawn(&mut w, "Soldier", 1, 160.0, 100.0);
    damage::apply(&mut w, g, 10.0, a as i32);
    let timer = w.units[g].timer;
    w.time += 1.0;
    let before = w.sounds.written();
    damage::apply(&mut w, g, 10.0, a as i32);
    assert_eq!(w.sounds.written(), before + 1, "same victim, no Charge");
    assert_eq!(w.units[g].sub_state, JAWS_LOCK);
    assert!(w.units[g].timer > timer, "M still refreshes the lock");
    let before = w.sounds.written();
    damage::apply(&mut w, g, 10.0, b as i32);
    assert_eq!(w.sounds.written(), before + 2, "a new victim charges");
    assert_eq!(w.units[g].alligator.last_victim, b as i32);
}

#[test]
fn on_damaged_recruits_only_a_nearby_healthy_idle_alligator() {
    let mut w = World::new(1280.0, 720.0, 5);
    let g = spawn(&mut w, "Alligator", 0, 100.0, 100.0);
    let near = spawn(&mut w, "Alligator", 0, 200.0, 100.0);
    let far = spawn(&mut w, "Alligator", 0, 500.0, 100.0);
    let busy = spawn(&mut w, "Alligator", 0, 150.0, 100.0);
    w.units[busy].sub_state = SUB_ENGAGE;
    let s = spawn(&mut w, "Soldier", 1, 130.0, 100.0);
    damage::apply(&mut w, g, 5.0, s as i32);
    assert_eq!(w.units[near].sub_state, JAWS_LOCK);
    assert_eq!(w.units[near].alligator.last_victim, s as i32);
    assert_eq!(w.units[near].alligator.aim_gen, w.units[s].generation);
    assert_eq!(w.units[near].target, Some(s));
    assert_eq!(w.units[near].timer, w.time + 7.0);
    assert_eq!(w.units[far].sub_state, 0, "outside 300 px");
    assert_eq!(w.units[busy].sub_state, SUB_ENGAGE, "not idle");
}
