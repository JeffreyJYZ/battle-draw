//! The Snake's spawn init, stroke re-layout, damage hook and death hook
//! (`c3e6031.pretty.js:20845-20872`) through their production entry points.

use super::{SUB_CONSTRICT, face_stroke, init, on_damaged, on_death};
use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world(seed: u64) -> World {
    World::new(800.0, 800.0, seed)
}

fn push(w: &mut World, team: u8, def: &str, x: f32) {
    w.units.push(mk_unit(
        w.units.len() as u32,
        team,
        index_of(def),
        Vec2 { x, y: 100.0 },
    ));
}

#[test]
fn init_draws_a_cooldown_and_lays_a_70_long_trail() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    init(&mut w, 0);
    assert!(w.units[0].cooldown > 0.0 && w.units[0].cooldown < 0.7);
    assert_eq!(w.units[0].snake.link, -1);
    assert_eq!(w.units[0].snake.role, 0);
    let body = w.snakes.peek(0, 0).expect("trail laid");
    assert_eq!(body.length, 70.0);
    assert_eq!(body.count, 26, "ceil(70/3) + 2");
}

#[test]
fn init_leaves_other_brushes_alone() {
    let mut w = world(7);
    push(&mut w, 0, "Rat", 100.0);
    init(&mut w, 0);
    assert_eq!(w.units[0].cooldown, 0.0);
    assert!(w.snakes.peek(0, 0).is_none());
}

#[test]
fn face_stroke_relays_at_the_final_heading() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    init(&mut w, 0);
    w.units[0].facing = std::f32::consts::FRAC_PI_2;
    face_stroke(&mut w, 0);
    let body = w.snakes.peek(0, 0).expect("trail");
    // Heading +y: the tail lies below the head.
    assert!(body.point_y(10) < body.point_y(0));
    assert!((body.point_x(0) - 100.0).abs() < 1e-4);
}

#[test]
fn on_damaged_remembers_a_live_hostile() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    push(&mut w, 1, "Soldier", 150.0);
    w.units[1].generation = 4;
    w.time = 2.0;
    on_damaged(&mut w, 0, 1);
    assert_eq!(w.units[0].snake.last_victim, 1);
    assert_eq!(w.units[0].snake.aim_gen, 4);
    assert!((w.units[0].timer - 8.0).abs() < 1e-6);
}

#[test]
fn on_damaged_ignores_hazards_dead_and_allies() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    push(&mut w, 0, "Soldier", 150.0);
    push(&mut w, 1, "Soldier", 180.0);
    w.units[2].alive = false;
    on_damaged(&mut w, 0, -1);
    on_damaged(&mut w, 0, 1);
    on_damaged(&mut w, 0, 2);
    assert_eq!(w.units[0].snake.last_victim, -1);
    assert_eq!(w.units[0].timer, 0.0);
}

#[test]
fn on_death_releases_a_constricted_body_and_records_the_dead() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    push(&mut w, 1, "Soldier", 120.0);
    init(&mut w, 0);
    w.units[0].sub_state = SUB_CONSTRICT;
    w.units[0].snake.link = 1;
    w.units[0].snake.link_gen = w.units[1].generation;
    w.units[0].snake.aim_y = 7.0;
    w.units[1].hurled = true;
    w.units[1].radius = 3.0;
    w.time = 5.0;
    on_death(&mut w, 0);
    assert_eq!(w.units[0].sub_state, 0);
    assert!(!w.units[1].hurled);
    assert_eq!(w.units[1].radius, 7.0);
    assert!(w.units[1].z >= 1.0);
    assert_eq!(w.snakes.dead().len(), 1);
    assert_eq!(w.snakes.dead()[0].time, 5.0);
    assert_eq!(w.snakes.dead()[0].girth, w.units[0].radius);
}

#[test]
fn on_death_skips_the_dead_record_when_eaten() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    init(&mut w, 0);
    w.units[0].corpse.eaten = true;
    on_death(&mut w, 0);
    assert!(w.snakes.dead().is_empty());
}

#[test]
fn on_death_leaves_a_stale_link_alone() {
    let mut w = world(7);
    push(&mut w, 0, "Snake", 100.0);
    push(&mut w, 1, "Soldier", 120.0);
    init(&mut w, 0);
    w.units[0].sub_state = SUB_CONSTRICT;
    w.units[0].snake.link = 1;
    w.units[0].snake.link_gen = w.units[1].generation + 1;
    w.units[1].hurled = true;
    on_death(&mut w, 0);
    assert!(w.units[1].hurled, "a stale generation is not released");
    assert_eq!(w.units[0].sub_state, 0);
}
