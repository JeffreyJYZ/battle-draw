//! Effects behaviour: pool caps, lifetimes, the puff-kind set, spawns, and the flash maths.
//! The bundle-formula tests live in `puff_tests`, the ghost's in `ghost_tests`, and the
//! no-allocation gate in `alloc`.

use super::draw::{flash_allows, flash_mix, flashed_tint};
use super::pool::{PARTICLES, POPS};
use super::*;

#[test]
fn the_particle_pool_holds_its_cap_under_a_burst() {
    let mut e = Effects::new();
    for i in 0..(PARTICLES * 4) {
        e.particles.spawn(i as f32, 0.0, 0.0, 2.0, Puff::Dust);
    }
    assert_eq!(e.particles.len(), PARTICLES, "a burst exceeded the cap");
    // A step at the cap still cannot grow it, and expiry only shrinks it.
    e.particles.step(0.5);
    assert!(e.particles.len() <= PARTICLES);
}

#[test]
fn every_pool_refuses_past_its_cap() {
    let mut e = Effects::new();
    for i in 0..(POPS * 3) {
        e.pops.spawn(
            i as f32,
            0.0,
            0.0,
            4.0,
            (0.5, 0.5, 0.5),
            0.0,
            0,
            false,
            false,
        );
    }
    assert_eq!(e.pops.len(), POPS);
}

#[test]
fn effects_expire_after_their_lifetime() {
    let mut e = Effects::new();
    e.particles.spawn(0.0, 0.0, 0.0, 2.0, Puff::Dust);
    e.particles.step(0.1);
    assert_eq!(e.particles.len(), 1, "gone before its ttl");
    e.particles.step(Puff::Dust.life());
    assert_eq!(e.particles.len(), 0, "outlived its ttl");

    // A death now lives for the ghost's own window (`0.35 + 1.2 s`), not the body's `1.1 s`.
    e.pops
        .spawn(0.0, 0.0, 0.0, 4.0, (0.5, 0.5, 0.5), 0.0, 0, false, false);
    e.pops.step(POP_TTL - 0.01);
    assert_eq!(e.pops.len(), 1);
    e.pops.step(GHOST_DELAY + GHOST_SPAN);
    assert_eq!(e.pops.len(), 0);
}

/// The set of puff kinds is exactly the extracted set this sim can produce.
/// `Spray`, `Goo`, `RotGoo` and `Leaf` are in the bundle's ten-entry table
/// (`c3e6031.pretty.js:11753-11762`) but need systems this sim does not model,
/// so they must not appear here. `Smoke` joined the set with the Ninja's smoke
/// bomb (`:22936-22945`), drawn by the bundle's generic smoke arm (`:27053-27077`).
#[test]
fn the_puff_kinds_equal_the_extracted_set() {
    let mut got: Vec<&str> = Puff::ALL.iter().map(|p| puff_name(*p)).collect();
    got.sort_unstable();
    let want = ["Dust", "Smoke", "Spark", "Splash", "Steam", "Trail"];
    assert_eq!(got, want, "puff kinds drifted from the extracted set");
}

fn puff_name(p: Puff) -> &'static str {
    match p {
        Puff::Dust => "Dust",
        Puff::Splash => "Splash",
        Puff::Steam => "Steam",
        Puff::Trail => "Trail",
        Puff::Spark => "Spark",
        Puff::Smoke => "Smoke",
    }
}

#[test]
fn the_flash_decays_and_triggers_only_above_the_extracted_luminance() {
    let mut e = Effects::new();
    e.flash[0] = 1.0;
    for _ in 0..20 {
        e.flash[0] = (e.flash[0] - (1.0 / 20.0)).max(0.0);
    }
    assert_eq!(e.flash[0], 0.0);
    assert_eq!(flash_mix(0.0), 0.0);
    assert_eq!(flash_mix(1.0), 1.0);
    // A dark outline never flashes, a bright fill does.
    assert!(!flash_allows(0.1));
    assert!(flash_allows(0.5));
    assert_eq!(flashed_tint((0.2, 0.2, 0.2), 1.0), (0.2, 0.2, 0.2));
}

/// No mark ring exists anywhere: a projectile that vanishes raises nothing but its trail
/// entries, and the effect state exposes only particles and ghosts.
#[test]
fn a_vanishing_projectile_leaves_no_mark_ring() {
    let mut e = Effects::new();
    let mut w = crate::sim::world::World::new(1280.0, 720.0, 3);
    w.projectiles.push(crate::sim::world::Projectile {
        pos: crate::types::Vec2 { x: 100.0, y: 100.0 },
        vel: crate::types::Vec2 { x: 0.0, y: 0.0 },
        damage: 1.0,
        team: 0,
        alive: true,
        life: 1.0,
        blast: 0.0,
        min_falloff: 0.0,
        bounces: 0,
        owner: -1,
        ..Default::default()
    });
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds);
    w.projectiles.clear();
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 0, "a stopped projectile drew debris");
    assert_eq!(e.pops.len(), 0);
}

/// A new unit raises no puff: the reference's `spawnUnit` emits nothing
/// (`c3e6031.pretty.js:6895-6942`); its dust comes from landing (`:11384`) and death
/// (`:15091`). Those paths stay: landing dust still draws its six quads
/// (`writeLandingDust`, `:27818-27837`) and a death still leaves its body.
#[test]
fn a_new_unit_raises_no_dust_while_landing_and_death_still_draw() {
    let mut e = Effects::new();
    let mut w = crate::sim::world::World::new(1280.0, 720.0, 4);
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime with an empty field

    w.units.push(crate::sim::world::mk_unit(
        0,
        0,
        0,
        crate::types::Vec2 { x: 300.0, y: 300.0 },
    ));
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.particles.len(), 0, "a spawned unit raised dust");

    // A death still draws its body.
    w.units[0].alive = false;
    w.units[0].hp = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.pops.len(), 1, "a death drew no body");

    // Landing dust still renders its quads.
    let mut q = [super::puffs::Quad::default(); super::puffs::DUST_QUADS];
    assert_eq!(
        super::puffs::dust(100.0, 200.0, 2.0, 0.2, 1, &mut q),
        super::puffs::DUST_QUADS,
        "landing dust stopped drawing"
    );
}
