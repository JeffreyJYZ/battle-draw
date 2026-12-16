//! Production pins for the 2026-12-16 Grenadier dodge-consumer and blast-toss
//! arms (`c3:3958-3965`, `:6185`, `:11147-11159`).

use super::defs::index_of;
use super::explosion::Blast;
use super::specials::{GRENADE_HAT_CHANCE, GRENADE_TOSS_FROM, GRENADE_TOSS_SPEED, GRENADE_TOSS_UP};
use super::world::{World, mk_unit};
use crate::types::Vec2;

#[test]
fn the_dodge_warning_overrides_steering_after_the_delay() {
    use super::state;
    use super::step_move;
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].state = state::ADVANCE;
    w.units[0].dodge_x = 1.0;
    w.units[0].dodge_y = 0.0;
    w.units[0].dodge_delay = 0.1;
    w.units[0].dodge_time = 1.0;
    step_move::move_by_state(&mut w, 0, None, None, 1.0 / 60.0);
    assert_eq!(w.units[0].vel.x, 0.0, "it ran before the reaction delay");
    for _ in 0..8 {
        step_move::move_by_state(&mut w, 0, None, None, 1.0 / 60.0);
    }
    assert!(
        w.units[0].vel.x > 0.0,
        "the warning never overrode steering"
    );
    assert!(w.units[0].pos.x > 100.0, "the warned body never moved");
    assert!(
        w.units[0].dodge_time < 1.0,
        "the dodge window never drained"
    );
}

fn blast(toss: bool) -> Blast {
    Blast {
        radius: 50.0,
        min_falloff: 0.2,
        damage: 1.0,
        push: 220.0,
        stun: 0.5,
        noise_radius: 0.0,
        toss_up: if toss { GRENADE_TOSS_UP } else { 0.0 },
        toss_speed: if toss { GRENADE_TOSS_SPEED } else { 0.0 },
        toss_from: if toss { GRENADE_TOSS_FROM } else { 0.0 },
        hat_chance: if toss { GRENADE_HAT_CHANCE } else { 0.0 },
        plasma: false,
        owner: -1,
    }
}

/// Re-recorded 2026-12-16 with the hat knock-off arm (`c3:11160-11163`,
/// `:11289-11291`). The old descriptor carried `hat_chance` but no unit bit
/// existed, so neither the flag nor the event was produced.
#[test]
fn a_tossing_blast_knocks_the_hat_off_and_emits_hat_off_last() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 110.0, y: 100.0 },
    ));
    let mut b = blast(true);
    b.hat_chance = 1.0;
    super::explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &b);
    assert!(w.units[0].hatless, "the toss did not knock off the hat");
    assert_eq!(
        w.sounds.kind_name(w.sounds.written() - 1).as_deref(),
        Some("HatOff"),
        "HatOff was not the last sound emitted"
    );

    // The same chance on a merely pushed, living body consumes no hat roll.
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 145.0, y: 100.0 },
    ));
    super::explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &b);
    assert!(!w.units[0].hatless, "a push knocked off the hat");
}

#[test]
fn a_close_blast_tosses_instead_of_shoving_above_the_threshold() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 110.0, y: 100.0 },
    ));
    super::explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &blast(true));
    assert!(
        w.units[0].vz > 0.0 || w.units[0].z > 0.0,
        "close victim was not tossed"
    );

    // Below `tossFrom` the same blast only knocks back.
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 145.0, y: 100.0 },
    ));
    super::explosion::explode(&mut w, Vec2 { x: 100.0, y: 100.0 }, &blast(true));
    assert_eq!(w.units[0].vz, 0.0, "far victim was tossed");
    assert!(w.units[0].vel.x != 0.0, "far victim was not knocked back");
}
