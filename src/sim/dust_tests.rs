//! Tests for the sim's puff requests: landing dust, the walk that raises none,
//! water splash and trample.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::toss::{GRAVITY, integrate, toss};
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// One landing from a toss raises exactly one `Dust`, at angle `0` and size
/// `radius / 8.63` (`c3e6031.pretty.js:11384-11391`), and a second landing is the
/// only way to raise a second entry.
#[test]
fn a_tossed_body_landing_emits_one_dust_puff() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    let radius = w.units[0].radius;
    toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    let dt = 1.0 / 600.0;
    let mut landed = 0;
    for _ in 0..2000 {
        if integrate(&mut w, 0, dt) > 0.0 {
            landed += 1;
        }
    }
    assert_eq!(landed, 1, "the toss must land exactly once");
    assert_eq!(w.dust.written(), 1, "one landing, one puff");
    let d = w.dust.get(0).expect("the landing entry was lost");
    assert_eq!(d.kind, DustKind::Dust);
    assert_eq!(d.angle, 0.0);
    assert!((d.size - radius / 8.63).abs() < 1e-5, "size {}", d.size);
    assert_eq!((d.x, d.y), (300.0, 300.0));
}

/// Walking, and standing on the ground, is not a fall: neither the movement
/// integration nor a grounded z integration raises a puff.
#[test]
fn a_walk_with_no_fall_emits_no_dust() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    w.units[0].vel = Vec2 { x: 60.0, y: 20.0 };
    for _ in 0..120 {
        crate::sim::step_move::integrate(&mut w, 0, 1.0 / 60.0);
        integrate(&mut w, 0, 1.0 / 60.0);
    }
    assert_eq!(w.dust.written(), 0, "a walk raised dust");
}

/// A body coming down in water draws the bundle's `Splash` instead: angle
/// `-PI/2`, size `0.5 + radius / 16` (`c3e6031.pretty.js:11375-11383`).
#[test]
fn a_landing_in_water_emits_one_splash() {
    use crate::sim::terrain::{Shape, Terrain, TerrainKind};
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    w.terrains.push(Terrain {
        kind: TerrainKind::Water,
        pos: Vec2 { x: 300.0, y: 300.0 },
        radius: 60.0,
        hp: 1.0,
        shape: Shape::Circle,

        afloat: false,
    });
    w.rebuild_water();
    let radius = w.units[0].radius;
    toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    for _ in 0..2000 {
        integrate(&mut w, 0, 1.0 / 600.0);
    }
    assert_eq!(w.dust.written(), 1);
    let d = w.dust.get(0).expect("the splash entry was lost");
    assert_eq!(d.kind, DustKind::Splash);
    assert!((d.angle + std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    assert!(
        (d.size - (0.5 + radius / 16.0)).abs() < 1e-5,
        "size {}",
        d.size
    );
}

/// The trample puff is the Giant stomp's (`c3e6031.pretty.js:21502`), so a
/// charging Boar raises none: its charge has no puff (`:333`).
#[test]
fn a_boar_trample_raises_no_dust() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Boar"), Vec2 { x: 300.0, y: 300.0 }));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 320.0, y: 300.0 },
    ));
    w.units[1].hp = 1e6;
    w.units[1].max_hp = 1e6;
    w.units[0].facing = 0.0;
    crate::sim::attack::attack(&mut w, 0, Some(1));
    assert_eq!(w.dust.written(), 0, "a Boar charge raised dust");
}

/// The trample request itself: one `Dust`, angle 0, size 1.6, at the point.
#[test]
fn the_trample_request_is_one_dust_at_the_point() {
    let mut d = Dust::new();
    trample(&mut d, 12.0, 34.0);
    let e = d.get(0).expect("no entry");
    assert_eq!(e.kind, DustKind::Dust);
    assert_eq!(e.angle, 0.0);
    assert_eq!(e.size, TRAMPLE_SIZE);
    assert_eq!((e.x, e.y), (12.0, 34.0));
}

/// The toss itself is not the landing: while the body is still up, nothing is
/// requested, and the entry appears on the tick it comes down.
#[test]
fn dust_is_raised_on_the_landing_tick_not_the_toss() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        1,
        index_of("Soldier"),
        Vec2 { x: 300.0, y: 300.0 },
    ));
    toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    assert_eq!(w.dust.written(), 0, "the toss raised dust");
    let mut ticks = 0;
    while w.dust.written() == 0 && ticks < 2000 {
        integrate(&mut w, 0, 1.0 / 600.0);
        ticks += 1;
    }
    assert_eq!(w.dust.written(), 1);
    // Airtime is `2*vz/g = 1 s`, so the landing tick is near 600 at this dt.
    let want = (2.0 * 450.0 / GRAVITY * 600.0) as i32;
    assert!((ticks as i32 - want).abs() <= 2, "landed at tick {ticks}");
}
