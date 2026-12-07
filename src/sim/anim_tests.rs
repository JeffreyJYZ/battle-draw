//! The mood channel, the Giant's meal and the animation channels' determinism.

use super::*;
use crate::sim::battle;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::{self, World};
use crate::types::{Drawing, Stroke, Vec2};

fn unit(name: &str) -> Unit {
    world::mk_unit(0, 0, index_of(name), Vec2::default())
}

#[test]
fn a_charging_boar_reports_the_angry_state() {
    let mut u = unit("Boar");
    u.state = state::CHARGE;
    assert_eq!(mood_target(&u), -1.0, "charge is not the angry target");
    for _ in 0..30 {
        step(&mut u, 1.0 / 60.0);
    }
    assert!(
        u.anim.mood < -0.9,
        "mood never reached charge: {}",
        u.anim.mood
    );
    assert!(
        angry(&u) > 0.9,
        "a charging boar is not angry: {}",
        angry(&u)
    );
}

#[test]
fn a_fleeing_unit_turns_frightened() {
    let mut u = unit("Boar");
    u.state = state::FLEE;
    assert_eq!(mood_target(&u), 1.0);
    for _ in 0..30 {
        step(&mut u, 1.0 / 60.0);
    }
    assert!(u.anim.mood > 0.9);
    assert_eq!(angry(&u), 0.0, "a frightened unit read as angry");
}

#[test]
fn an_eating_giant_reports_it() {
    let mut w = World::new(100.0, 100.0, 1);
    let giant = world::mk_unit(0, 0, index_of("Giant"), Vec2 { x: 10.0, y: 10.0 });
    let mut meal = world::mk_unit(1, 1, index_of("Soldier"), Vec2 { x: 20.0, y: 10.0 });
    meal.hp = 1.0;
    w.units.push(giant);
    w.units.push(meal);
    crate::sim::damage::apply(&mut w, 1, 10.0, 0);
    assert_eq!(w.units[0].anim.eat, EAT_TIME, "the meal never started");
    assert_eq!(eating(&w.units[0]), 0.0, "the meal reads full at its start");
    step(&mut w.units[0], 0.25);
    assert!(eating(&w.units[0]) > 0.9, "the eating face never turned on");
    for _ in 0..60 {
        step(&mut w.units[0], 1.0 / 60.0);
    }
    assert_eq!(w.units[0].anim.eat, 0.0, "the meal never ended");
    assert_eq!(eating(&w.units[0]), 0.0);
}

#[test]
fn a_giant_does_not_eat_a_peer() {
    let mut w = World::new(100.0, 100.0, 1);
    let giant = world::mk_unit(0, 0, index_of("Giant"), Vec2 { x: 10.0, y: 10.0 });
    let mut other = world::mk_unit(1, 1, index_of("Giant"), Vec2 { x: 20.0, y: 10.0 });
    other.hp = 1.0;
    w.units.push(giant);
    w.units.push(other);
    crate::sim::damage::apply(&mut w, 1, 10.0, 0);
    assert_eq!(w.units[0].anim.eat, 0.0, "a Giant ate another Giant");
}

#[test]
fn the_animation_channels_are_deterministic() {
    let d = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 200.0 }, Vec2 { x: 300.0, y: 200.0 }],
            width: 12.0,
            brush: index_of("Soldier") as u32,
        }],
    };
    let mut a = battle::Battle::new_normal(&d, &d, 21);
    let mut b = battle::Battle::new_normal(&d, &d, 21);
    a.started = true;
    b.started = true;
    for _ in 0..300 {
        a.tick(1.0 / 60.0);
        b.tick(1.0 / 60.0);
    }
    assert_eq!(a.world.units.len(), b.world.units.len());
    for (x, y) in a.world.units.iter().zip(&b.world.units) {
        assert_eq!(x.anim.mood.to_bits(), y.anim.mood.to_bits());
        assert_eq!(x.anim.sway.to_bits(), y.anim.sway.to_bits());
        assert_eq!(x.anim.sway_v.to_bits(), y.anim.sway_v.to_bits());
        assert_eq!(x.anim.walk_phase.to_bits(), y.anim.walk_phase.to_bits());
        assert_eq!(x.anim.eat.to_bits(), y.anim.eat.to_bits());
        assert_eq!(x.generation, y.generation);
    }
}
