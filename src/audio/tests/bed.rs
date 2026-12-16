//! The held flame bed, driven from a real battle's own unit state.
//!
//! `c3e6031.pretty.js:8298-8373`: one looping `flame-loop` per live Flamethrower
//! whose `attack` pose is above zero, at most four, released when either ends.

use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::state::ENGAGE;
use crate::sim::world::{World, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

/// A Flamethrower already engaged on a very tough, stunned body: it keeps firing
/// for the whole window, so the bed has to be held rather than retriggered.
fn firing_battle() -> Battle {
    let mut b = Battle::new_normal(&Drawing::default(), &Drawing::default(), 11);
    b.started = true;
    let mut f = mk_unit(0, 0, index_of("Flamethrower"), Vec2 { x: 300.0, y: 300.0 });
    f.state = ENGAGE;
    f.state_time = 1.0;
    f.next_think = u64::MAX;
    f.target = Some(1);
    f.react_target = Some(1);
    f.react = 0.0;
    b.world.units.push(f);
    let mut v = mk_unit(1, 1, index_of("Giant"), Vec2 { x: 340.0, y: 300.0 });
    v.hp = 1.0e9;
    v.max_hp = 1.0e9;
    v.stun = 1.0e9;
    b.world.units.push(v);
    b
}

/// One engine step through the real emitters: battle state, then the bed list,
/// then the mixer's own clock.
fn step(b: &mut Battle, e: &Engine) {
    // 2026-12-16 stats/projectile/density/plague/morale fix: the Flamethrower
    // now shares the breakable Soldier morale block (`c3:4799`), so facing a
    // giant alone drives it below `breakAt 0.22` and it stops firing. This
    // fixture is about the held flame bed, not routing, so hold its nerve;
    // the bed's held/retrigger assertions are unchanged.
    b.world.units[0].morale = 1.0;
    b.tick_force(DT);
    let (beds, n) = crate::sim::voices::flame_beds(&b.world);
    e.set_flame_beds(&beds[..n], b.world.w);
    e.pump(&mut b.world.sounds, DT);
}

#[test]
fn a_firing_flamethrower_holds_one_bed_without_retriggering() {
    let mut b = firing_battle();
    let e = Engine::new_muted(false, false);
    let mut held_ticks = 0;
    for _ in 0..180 {
        step(&mut b, &e);
        if e.held_beds() > 0 {
            held_ticks += 1;
            assert_eq!(e.held_beds(), 1, "more than one bed for one unit");
            assert_eq!(e.bed_starts(), 1, "the bed retriggered while held");
        }
    }
    assert!(
        held_ticks >= 60,
        "the bed was held for only {held_ticks} ticks"
    );
    assert_eq!(e.bed_starts(), 1, "a held owner started a second bed");
}

#[test]
fn the_bed_stops_when_its_owner_dies() {
    let mut b = firing_battle();
    let e = Engine::new_muted(false, false);
    for _ in 0..60 {
        step(&mut b, &e);
    }
    assert_eq!(e.held_beds(), 1, "the bed never started");
    b.world.units[0].alive = false;
    b.world.units[0].hp = 0.0;
    step(&mut b, &e);
    assert_eq!(e.held_beds(), 0, "a dead owner still holds its bed");
    e.set_flame_beds(&[], b.world.w);
    e.pump(&mut b.world.sounds, 0.31);
    assert_eq!(e.live_beds(), 0, "the released bed never finished");
}

#[test]
fn the_bed_stops_when_the_attack_pose_falls_to_zero() {
    let mut b = firing_battle();
    let e = Engine::new_muted(false, false);
    for _ in 0..60 {
        step(&mut b, &e);
    }
    assert_eq!(e.held_beds(), 1, "the bed never started");
    b.world.units[0].stance.attack = 0.0;
    let (beds, n) = crate::sim::voices::flame_beds(&b.world);
    assert_eq!(n, 0, "a zero attack pose still requested a bed");
    e.set_flame_beds(&beds[..n], b.world.w);
    assert_eq!(e.held_beds(), 0, "an idle owner still holds its bed");
}

fn attacking_world(count: u32) -> World {
    let mut w = World::new(400.0, 400.0, 3);
    for i in 0..count {
        let mut u = mk_unit(
            i,
            0,
            index_of("Flamethrower"),
            Vec2 {
                x: 40.0 + 20.0 * i as f32,
                y: 100.0,
            },
        );
        u.stance.attack = 1.0;
        w.units.push(u);
    }
    w
}

#[test]
fn two_flamethrowers_make_two_beds() {
    let w = attacking_world(2);
    let (beds, n) = crate::sim::voices::flame_beds(&w);
    assert_eq!(n, 2);
    let e = Engine::new_muted(false, false);
    e.set_flame_beds(&beds[..n], w.w);
    assert_eq!(e.held_beds(), 2);
    assert_eq!(e.bed_starts(), 2);
}

#[test]
fn five_flamethrowers_make_four_beds() {
    let w = attacking_world(5);
    let (beds, n) = crate::sim::voices::flame_beds(&w);
    assert_eq!(n, MAX_FLAME_BEDS, "the sim cap is not four");
    let e = Engine::new_muted(false, false);
    e.set_flame_beds(&beds[..n], w.w);
    assert_eq!(e.held_beds(), MAX_FLAME_BEDS);

    // The mixer enforces the same cap even if a caller hands it five.
    let mut m = Mixer::new();
    let five = [
        FlameBed { owner: 0, x: 0.1 },
        FlameBed { owner: 1, x: 0.2 },
        FlameBed { owner: 2, x: 0.3 },
        FlameBed { owner: 3, x: 0.4 },
        FlameBed { owner: 4, x: 0.5 },
    ];
    m.set_flame_beds(&five, 1.0);
    assert_eq!(m.held_beds(), MAX_FLAME_BEDS, "the mixer cap is not four");
    assert_eq!(m.bed_starts(), MAX_FLAME_BEDS as u64);
}

#[test]
fn a_held_bed_loops_instead_of_ending() {
    let mut m = Mixer::new();
    m.set_flame_beds(&[FlameBed { owner: 7, x: 0.5 }], 1.0);
    let mut buf = vec![0.0f32; 1024];
    // 400 blocks of 512 stereo frames is 4.27 s, more than the 2 s loop.
    for block in 0..400 {
        m.mix_into(&mut buf);
        assert!(buf.iter().all(|s| s.is_finite()));
        if block >= 10 {
            let e: f32 = buf.iter().map(|s| s * s).sum();
            assert!(e > 0.0, "block {block} fell silent inside the loop");
        }
    }
    assert_eq!(m.held_beds(), 1, "a held bed was freed");
    m.set_flame_beds(&[], 1.0);
    assert_eq!(m.held_beds(), 0);
    m.advance(0.31);
    assert_eq!(m.live_beds(), 0, "the release never finished");
}
