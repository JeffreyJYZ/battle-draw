//! Production-path pins for the 2026-12-16 Slime split fix (`c3:18982-19030`).
//! Each test fails on the old half-HP, no-cooldown, compounded-HP behaviour.

use super::defs::index_of;
use super::specials::SLIME_SPLIT_IMPULSE;
use super::specials_split::split_slime;
use super::world::{World, mk_unit};
use crate::types::Vec2;

fn slime_at(w: &mut World, x: f32, y: f32) -> usize {
    w.units
        .push(mk_unit(0, 0, index_of("Slime"), Vec2 { x, y }));
    w.units.len() - 1
}

#[test]
fn a_light_hit_splits_after_wander_without_a_half_hp_gate() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = slime_at(&mut w, 100.0, 100.0);
    w.time = 10.0;
    w.units[i].wander = 0.0;
    w.units[i].hp = w.units[i].max_hp * 0.9;
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 2, "a 90 percent HP slime did not split");
    assert!((w.units[i].hp / w.units[i].max_hp - 0.9).abs() < 1e-3);
}

#[test]
fn a_split_slime_waits_a_quarter_second_before_splitting_again() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = slime_at(&mut w, 100.0, 100.0);
    w.time = 10.0;
    w.units[i].wander = 0.0;
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 2);
    assert!(
        (w.units[i].wander - 10.25).abs() < 1e-6,
        "parent cooldown missing"
    );
    assert!(
        (w.units[1].wander - 10.25).abs() < 1e-6,
        "child cooldown missing"
    );
    assert!(w.units[i].slime.next_hop >= 10.25 && w.units[i].slime.next_hop <= 10.45);
    assert!(w.units[1].slime.next_hop >= 10.25 && w.units[1].slime.next_hop <= 10.45);
    assert_eq!(w.units[i].flash, 1.0);
    assert_eq!(w.units[1].flash, 1.0);
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 2, "second split before 0.25 s");
    w.time = 10.25;
    split_slime(&mut w, i);
    assert_eq!(
        w.units.len(),
        3,
        "a fresh nonlethal hit after the cooldown did not split"
    );
}

#[test]
fn third_generation_max_hp_is_one_eighth_of_base_not_one_sixty_fourth() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = slime_at(&mut w, 100.0, 100.0);
    let base = w.units[i].max_hp;
    w.time = 10.0;
    w.units[i].wander = 0.0;
    w.units[i].split = 2;
    w.units[i].max_hp = base * 0.25;
    w.units[i].hp = w.units[i].max_hp * 0.4;
    split_slime(&mut w, i);
    assert!((w.units[i].max_hp - base * 0.125).abs() < 1e-3);
    assert!((w.units[1].max_hp - base * 0.125).abs() < 1e-3);
    assert_eq!(w.units[i].split, 3);
    assert_eq!(w.units[1].split, 3);
}

#[test]
fn the_child_spawns_on_the_perpendicular_and_the_pair_splits_apart() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = slime_at(&mut w, 100.0, 100.0);
    w.time = 10.0;
    w.units[i].wander = 0.0;
    w.units[i].facing = 0.0; // perpendicular is +y
    w.units[i].target = Some(7);
    w.units[i].generation = 4;
    split_slime(&mut w, i);
    let child = &w.units[1];
    assert!(child.pos.y > w.units[i].pos.y, "children overlap at spawn");
    assert!((child.pos.y - w.units[i].pos.y - w.units[i].radius).abs() < 1e-3);
    assert!((child.vel.y - SLIME_SPLIT_IMPULSE).abs() < 1e-3);
    assert!((w.units[i].vel.y + SLIME_SPLIT_IMPULSE).abs() < 1e-3);
    assert_eq!(child.target, Some(7), "target was not copied");
    assert_eq!(child.generation, 4, "target generation was not copied");
    assert_eq!(child.facing, 0.0);
}

#[test]
fn undead_and_too_young_slimes_do_not_split() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = slime_at(&mut w, 100.0, 100.0);
    w.time = 10.0;
    w.units[i].wander = 11.0;
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 1, "split before wander");
    w.units[i].wander = 0.0;
    w.units[i].undead = true;
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 1, "an undead slime split");
    w.units[i].undead = false;
    w.units[i].hp = 0.0;
    split_slime(&mut w, i);
    assert_eq!(w.units.len(), 1, "a lethal blow split");
}
