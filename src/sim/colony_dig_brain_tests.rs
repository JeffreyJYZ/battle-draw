//! The Digging brain arm (`module527.txt:303-330`) driven through
//! [`super::step`].

use super::*;
use crate::sim::colony::Colony;
use crate::sim::fmath::Det;
use crate::sim::world::World;

const DT: f32 = 1.0 / 60.0;

fn setup() -> (World, usize) {
    let mut w = World::new(1000.0, 1000.0, 11);
    w.time = 5.0;
    let mut c = Colony::new(0, Vec2 { x: 500.0, y: 500.0 });
    c.workers = 4;
    let i = ant::spawn_ant(&mut w, &mut c, false, state::ANT_DIGGING).expect("digger");
    w.units[i].forage_timer = w.time + 10.0;
    (w, i)
}

fn hill() -> Vec2 {
    Vec2 { x: 500.0, y: 500.0 }
}

#[test]
fn a_far_digger_advances_without_feeding_dug() {
    let (mut w, i) = setup();
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 300.0,
        y: w.units[i].pos.y,
    };
    let x0 = w.units[i].pos.x;
    let mut dug = 0.0;
    assert!(step(&mut w, i, hill(), &mut dug, DT));
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert!(w.units[i].pos.x > x0, "the Advance arm did not move");
    assert_eq!(dug, 0.0, "dug only grows while engaged");
}

#[test]
fn engaging_feeds_dug_every_tick_with_hysteresis() {
    let (mut w, i) = setup();
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 3.0,
        y: w.units[i].pos.y,
    };
    let mut dug = 0.0;
    step(&mut w, i, hill(), &mut dug, DT);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert_eq!(dug, DUG_PER_TICK);
    // Engaged, 9 px is still inside the 10 px hold.
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 9.0,
        y: w.units[i].pos.y,
    };
    step(&mut w, i, hill(), &mut dug, DT);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert_eq!(dug, 2.0 * DUG_PER_TICK);
    // 11 px drops back to Advance, and no dug is added.
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 11.0,
        y: w.units[i].pos.y,
    };
    step(&mut w, i, hill(), &mut dug, DT);
    assert_eq!(w.units[i].state, state::ADVANCE);
    assert_eq!(dug, 2.0 * DUG_PER_TICK);
    // From Advance the plain 4 px reach applies: 5 px keeps advancing.
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 5.0,
        y: w.units[i].pos.y,
    };
    step(&mut w, i, hill(), &mut dug, DT);
    assert_eq!(w.units[i].state, state::ADVANCE);
}

#[test]
fn the_strike_cooldown_and_dust_follow_the_bundle_draws() {
    let (mut w, i) = setup();
    let p0 = w.units[i].pos;
    w.units[i].aim = Vec2 {
        x: p0.x + 1.0,
        y: p0.y,
    };
    w.units[i].cooldown = 0.0;
    let mut expect = w.rng.clone();
    let cooldown = DIG_COOLDOWN * expect.range(0.8, 1.25);
    let roll = expect.next_f32();
    let written = w.dust.written();
    let mut dug = 0.0;
    step(&mut w, i, hill(), &mut dug, DT);
    assert_eq!(w.units[i].stance.attack, 1.0, "the strike pose was not set");
    // The same tick's integrate drains the fresh cooldown by dt.
    assert!((w.units[i].cooldown - (cooldown - DT)).abs() < 1e-6);
    if roll < DIG_DUST_CHANCE {
        assert_eq!(
            w.dust.written(),
            written + 1,
            "the puff rolled in but is missing"
        );
        let e = w.dust.get(written).expect("puff");
        assert_eq!(e.kind, DustKind::Dust);
        assert_eq!(e.size, DIG_DUST_SIZE);
        let face = (hill().y - p0.y).det_atan2(hill().x - p0.x);
        assert!((e.x - (p0.x + DIG_DUST_AT * face.det_cos())).abs() < 1e-4);
        assert!((e.y - (p0.y + DIG_DUST_AT * face.det_sin())).abs() < 1e-4);
        assert!((e.angle - (face + std::f32::consts::PI)).abs() < 1e-4);
    } else {
        assert_eq!(w.dust.written(), written, "a puff rolled out but landed");
    }
}

#[test]
fn a_timer_expiry_returns_the_ant_home_and_walks_it() {
    let (mut w, i) = setup();
    w.units[i].pos = Vec2 { x: 700.0, y: 500.0 };
    w.units[i].aim = Vec2 { x: 700.0, y: 500.0 };
    w.units[i].forage_timer = w.time - 0.1;
    let mut dug = 0.0;
    assert!(!step(&mut w, i, hill(), &mut dug, DT));
    assert_eq!(w.units[i].sub_state, state::ANT_HOME);
    assert_eq!(dug, 0.0, "an expired digger still fed dug");
    // The same tick's fallthrough walks it home (`module527.txt:331-354`).
    let d0 = (w.units[i].pos.x - 500.0).abs();
    for _ in 0..120 {
        crate::sim::colony_forage::step(&mut w, i, hill(), DT);
    }
    assert!(
        (w.units[i].pos.x - 500.0).abs() < d0,
        "the ant did not go home: x={} d0={}",
        w.units[i].pos.x,
        d0
    );
}

#[test]
fn a_foraging_ant_never_feeds_dug() {
    let (mut w, i) = setup();
    w.units[i].sub_state = state::ANT_FORAGING;
    w.units[i].aim = Vec2 {
        x: w.units[i].pos.x + 1.0,
        y: w.units[i].pos.y,
    };
    w.units[i].forage_timer = w.time + 10.0;
    crate::sim::colony_forage::step(&mut w, i, hill(), DT);
    assert_eq!(w.units[i].stance.attack, 0.0, "a forager struck the hill");
    assert_ne!(w.units[i].sub_state, state::ANT_DIGGING);
}
