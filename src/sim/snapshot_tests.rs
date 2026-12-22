//! Snapshot rebuild: the empty world and the optional kill list.

use super::super::world::World;
use super::*;

#[test]
fn rebuild_empty() {
    let w = World::new(10.0, 10.0, 1);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(s.units.is_empty());
    assert!(s.kills.is_empty());
}

/// The kill list reaches the snapshot only while it is enabled, and it keeps
/// the attacker's brush, the victim's brush and the time.
#[test]
fn the_kill_list_is_published_only_when_enabled() {
    let mut w = World::new(100.0, 100.0, 1);
    w.units.push(super::super::world::mk_unit(
        0,
        0,
        super::super::defs::index_of("Soldier"),
        crate::types::Vec2 { x: 10.0, y: 10.0 },
    ));
    w.units.push(super::super::world::mk_unit(
        1,
        1,
        super::super::defs::index_of("Giant"),
        crate::types::Vec2 { x: 12.0, y: 10.0 },
    ));
    w.time = 3.5;
    super::super::damage::apply(&mut w, 1, 10_000.0, 0);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(s.kills.is_empty(), "recorded while disabled");

    w.records.kills.enabled = true;
    super::super::damage::apply(&mut w, 0, 10_000.0, 1);
    s.rebuild(&w);
    let k = s.kills.last().expect("no kill published");
    assert_eq!(k.attacker, super::super::defs::index_of("Giant") as u16);
    assert_eq!(k.victim, super::super::defs::index_of("Soldier") as u16);
    assert_eq!(k.time, 3.5);
}

/// The animation rows stay index-parallel to the lists they describe, and each
/// carries the unit's own integrated channels rather than a copy of a neighbour.
#[test]
fn the_animation_rows_are_index_parallel() {
    let mut w = World::new(200.0, 200.0, 1);
    w.time = 4.0;
    let mut a = super::super::world::mk_unit(
        0,
        0,
        super::super::defs::index_of("Giant"),
        crate::types::Vec2 { x: 10.0, y: 10.0 },
    );
    a.state = super::super::state::CHARGE;
    a.anim.mood = -0.5;
    a.anim.sway = 0.25;
    a.anim.walk_phase = 1.5;
    a.anim.stride_size = 0.6;
    a.anim.limp = 0.25;
    // The two Giant pose channels are seeded on the first unit so a row cannot copy
    // its neighbour: the Giant carries both, the Soldier neither.
    a.anim.windup = 0.4;
    a.stance.attack = 0.75;
    let b = super::super::world::mk_unit(
        1,
        1,
        super::super::defs::index_of("Soldier"),
        crate::types::Vec2 { x: 30.0, y: 10.0 },
    );
    w.units.push(a);
    w.units.push(b);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.units.len(), s.motion.len());
    assert_eq!(s.hills.len(), s.hill_growth.len());
    assert_eq!(s.motion[0].mood, -0.5);
    assert_eq!(s.motion[0].angry, 0.5);
    assert_eq!(s.motion[0].sway, 0.25);
    assert_eq!(s.motion[0].walk_phase, 1.5);
    assert_eq!(s.motion[0].stride_size, 0.6, "the stride size was lost");
    assert_eq!(s.motion[0].limp, 0.25, "the limp was lost");
    assert_eq!(s.motion[0].time, 4.0);
    assert_eq!(s.motion[0].giant_windup, 0.4, "the wind-up row was lost");
    assert_eq!(s.motion[0].giant_attack, 0.75, "the attack row was lost");
    assert_eq!(s.motion[1].mood, 0.0, "the second unit copied the first");
    assert_eq!(
        s.motion[1].giant_windup, 0.0,
        "a Soldier copied the Giant's wind-up"
    );
    assert_eq!(
        s.motion[1].giant_attack, 0.0,
        "a Soldier copied the Giant's attack"
    );
    // The dart seed is the bundle's golden-ratio spread by index (`:26375`).
    assert_eq!(s.motion[0].dart_seed, 0.0);
    assert!((s.motion[1].dart_seed - 0.618034).abs() < 1e-5);
    // `SnapUnit.phase` is the stride phase the gait reads, not the facing.
    assert_eq!(s.units[0].phase, 1.5);
    assert_eq!(s.units[1].phase, b.anim.walk_phase);
}

/// The motion row publishes the undead bit and the raw meal fraction beside the
/// smoothstepped one: a renderer milks a risen unit's eye and chomps on the
/// meal's own progress (`c3e6031.pretty.js:22213`).
#[test]
fn the_motion_row_carries_undead_and_the_raw_meal() {
    let mut w = World::new(200.0, 200.0, 1);
    let mut giant = super::super::world::mk_unit(
        0,
        0,
        super::super::defs::index_of("Giant"),
        crate::types::Vec2 { x: 10.0, y: 10.0 },
    );
    giant.anim.eat = super::super::anim::EAT_TIME * 0.5;
    let zombie = super::super::world::mk_unit(
        1,
        1,
        super::super::defs::index_of("Zombie"),
        crate::types::Vec2 { x: 30.0, y: 10.0 },
    );
    w.units.push(giant);
    w.units.push(zombie);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(!s.motion[0].undead, "a living Giant read as undead");
    assert!(s.motion[1].undead, "a risen Zombie did not report undead");
    assert_eq!(s.motion[0].eat, 0.5, "the raw meal fraction was lost");
    assert_eq!(
        s.motion[0].eating, 1.0,
        "past the 0.2 ramp the smoothstep is flat"
    );
}

/// The generic attack pose and the aim channel are published for every brush, not only the
/// Giant, and the aim is the bundle's clamped, mirrored look angle (`:26016-26028`).
#[test]
fn the_motion_row_publishes_attack_and_aim() {
    use std::f32::consts::PI;
    let mut w = World::new(200.0, 200.0, 1);
    let mk = |id: u32, facing: f32| {
        let mut u = super::super::world::mk_unit(
            id,
            0,
            super::super::defs::index_of("Soldier"),
            crate::types::Vec2 {
                x: 10.0 + id as f32,
                y: 10.0,
            },
        );
        u.facing = facing;
        u.stance.attack = 0.75;
        u
    };
    w.units.push(mk(0, 0.5));
    w.units.push(mk(1, PI));
    w.units.push(mk(2, PI * 0.5));
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.motion[0].attack, 0.75, "the attack pose was lost");
    assert_eq!(s.motion[0].aim, 0.5, "the aim is not the look angle");
    assert_eq!(s.motion[1].aim, 0.0, "facing left is not mirrored to 0");
    assert_eq!(s.motion[2].aim, 1.1, "the look angle is not clamped");
    assert_eq!(super::aim_angle(0.0), 0.0);
    assert_eq!(super::aim_angle(-PI * 0.5), -1.1);
}
