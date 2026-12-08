//! The ripple splat helpers: only deep water takes a bump, and the blast kind
//! decides its strength.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_mask::Splat;
use crate::sim::world::{mk_terrain, mk_unit};

/// A world with one water dab of `radius` at `(100, 100)`, its field built.
fn wet(radius: f32) -> (World, Vec2) {
    let at = Vec2 { x: 100.0, y: 100.0 };
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 10.0, y: 10.0 },
    ));
    w.terrains.push(mk_terrain(TerrainKind::Water, at, radius));
    w.rebuild_water();
    w.attach_ripple();
    (w, at)
}

fn queued(w: &World) -> Vec<Splat> {
    w.water.ripple().expect("no ripple").queued().to_vec()
}

#[test]
fn a_blast_bumps_deep_water() {
    let (mut w, at) = wet(120.0);
    blast(&mut w, at, 34.0 * 0.8, 3);
    assert_eq!(
        w.water.ripple().expect("no ripple").peak(),
        0.0,
        "a queued bump is not stepped yet"
    );
    w.water.step_ripple(1.0 / 60.0);
    assert!(
        w.water.ripple().expect("no ripple").peak() > 0.0,
        "a kind-3 blast raised nothing"
    );
}

#[test]
fn a_leap_landing_splats() {
    // The leap landing's blast is kind 3, radius `1.6 * radius` (`c3:1685`).
    let (mut w, at) = wet(120.0);
    blast(&mut w, at, 1.6 * 13.0, 3);
    let q = queued(&w);
    assert_eq!(q.len(), 1, "one blast, one bump");
    assert_eq!(q[0].strength, -5.0, "a kind-3 blast takes the hard -5");
    assert!((q[0].radius - 0.3 * 1.6 * 13.0).abs() < 1e-5);
}

#[test]
fn a_club_blast_splats() {
    // The Giant's club is a kind-3 blast of radius 34 (`c3:21556`).
    let (mut w, at) = wet(120.0);
    blast(&mut w, at, 34.0, 3);
    let q = queued(&w);
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].strength, -5.0);
}

#[test]
fn a_hop_blast_is_soft() {
    // A Necromancer hop is a kind-2 blast of radius 18 (`c3:19241`, `:19245`).
    let (mut w, at) = wet(120.0);
    blast(&mut w, at, 18.0, 2);
    assert_eq!(queued(&w)[0].strength, -3.0);
}

#[test]
fn a_splash_puff_bumps_deep_water() {
    let (mut w, at) = wet(120.0);
    splash(&mut w, at, 1.0);
    w.water.step_ripple(1.0 / 60.0);
    assert!(w.water.ripple().expect("no ripple").peak() > 0.0);
}

#[test]
fn a_splash_puff_request_is_a_bump_too() {
    // The one path the sim records a Splash through also splats it.
    let (mut w, at) = wet(120.0);
    splash_puff(&mut w, at, -std::f32::consts::FRAC_PI_2, 1.6);
    assert_eq!(w.dust.get(0).expect("no puff").kind, DustKind::Splash);
    let q = queued(&w);
    assert_eq!(q.len(), 1);
    assert!((q[0].strength + 1.92).abs() < 1e-5);
    assert!((q[0].radius - 8.8).abs() < 1e-5);
}

#[test]
fn a_water_explosion_uses_the_stronger_strength() {
    // Over deep water a non-plasma explosion is eight Splash puffs of size 1.6
    // and a kind-3 blast at 0.8 radius, never the full-radius soft blast
    // (`c3:11186-11198`).
    let (mut w, at) = wet(120.0);
    explosion(&mut w, at, 40.0, false);
    let q = queued(&w);
    assert_eq!(q.len(), EXPLOSION_PUFFS + 1, "puffs then one blast");
    for s in &q[..EXPLOSION_PUFFS] {
        assert!((s.strength + 1.92).abs() < 1e-5, "puff {s:?}");
    }
    let b = q[EXPLOSION_PUFFS];
    assert_eq!(b.strength, -5.0, "the water blast took the soft strength");
    assert!((b.radius - 0.3 * EXPLOSION_WATER_BLAST * 40.0).abs() < 1e-5);
}

#[test]
fn a_water_explosion_publishes_its_kind_3_blast() {
    // The deep-water branch raises a kind-3 blast at 0.8 radius (`c3:11198`),
    // and the effects pass draws every kind-3 request as a Shockwave ring.
    let (mut w, at) = wet(120.0);
    explosion(&mut w, at, 40.0, false);
    let e = w.blasts.get(0).expect("no blast request");
    assert_eq!(e.kind, 3, "the water blast is not a kind-3 ring");
    assert!((e.radius - EXPLOSION_WATER_BLAST * 40.0).abs() < 1e-5);
    assert_eq!((e.x, e.y), (at.x, at.y));
}

#[test]
fn a_plasma_bolt_over_water_is_still_soft() {
    // `m = !l.plasma && isDeepAt` (`c3:11109`): plasma never takes the water
    // branch, so one kind-1 blast of the full radius.
    let (mut w, at) = wet(120.0);
    explosion(&mut w, at, 40.0, true);
    let q = queued(&w);
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].strength, -3.0);
    assert!((q[0].radius - 0.3 * 40.0).abs() < 1e-5);
}

#[test]
fn shallow_water_takes_no_bump() {
    // A dab two cells across never reaches the 0.75 deep threshold, though
    // its middle is wet enough for the ripple mask to keep.
    let (mut w, at) = wet(16.0);
    assert!(w.depth_at(at) < crate::sim::terrain_mask::DEEP_LEVEL);
    assert!(w.water.wet_at(at) > 0.5, "the middle must be wet");
    blast(&mut w, at, 20.0, 0);
    splash(&mut w, at, 1.0);
    w.water.step_ripple(1.0 / 60.0);
    assert_eq!(w.water.ripple().expect("no ripple").peak(), 0.0);
}

#[test]
fn a_dry_blast_still_does_nothing() {
    let (mut w, _) = wet(120.0);
    let far = Vec2 { x: 380.0, y: 380.0 };
    blast(&mut w, far, 34.0, 3);
    splash(&mut w, far, 2.0);
    explosion(&mut w, far, 40.0, false);
    w.water.step_ripple(1.0 / 60.0);
    assert_eq!(w.water.ripple().expect("no ripple").peak(), 0.0);
}
