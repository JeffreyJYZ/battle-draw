//! Fire: the extracted burn pass (`c3e6031.pretty.js:13679-13727`).

use super::*;
use crate::sim::defs;
use crate::sim::hill;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world() -> World {
    World::new(640.0, 480.0, 3)
}

fn add(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let i = w.units.len();
    let mut u = mk_unit(i as u32, team, defs::index_of(name), Vec2 { x, y });
    u.id = i as u32;
    w.units.push(u);
    i
}

#[test]
fn a_kindled_body_burns_for_a_jittered_burn_time() {
    let mut w = world();
    let i = hill::spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    assert!(kindle(&mut w, i, IGNITE_SECONDS));
    let b = w.units[i].burning;
    // `burnTime * rng.range(0.5, 1.0)` (`:11081`), `burnTime 8` for the hill.
    assert!(
        (8.0 * KINDLE_MIN - 1e-4..=8.0 + 1e-4).contains(&b),
        "burning {b}"
    );
}

#[test]
fn a_body_with_no_flammability_does_not_light() {
    let mut w = world();
    // The Soldier's block declares no flammability, so it cannot be kindled.
    let i = add(&mut w, "Soldier", 0, 100.0, 100.0);
    assert!(!kindle(&mut w, i, IGNITE_SECONDS));
    assert_eq!(w.units[i].burning, 0.0);
}

#[test]
fn burning_drains_hp_at_the_extracted_rate() {
    let mut w = world();
    let i = hill::spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    w.units[i].max_hp = 1000.0;
    w.units[i].hp = 1000.0;
    w.units[i].burning = 100.0;
    for _ in 0..60 {
        w.time += 1.0 / 60.0;
        tick(&mut w, 1.0 / 60.0);
    }
    // `m = 18` HP per second (`c3e6031.pretty.js:13675`).
    let lost = 1000.0 - w.units[i].hp;
    assert!(
        (lost - BURN_HP_PER_SEC).abs() < 0.2,
        "lost {lost} hp in 1 s"
    );
    // And the timer drains one second per second (`:13687`).
    assert!((w.units[i].burning - 99.0).abs() < 0.05);
}

#[test]
fn a_burning_body_dies_when_its_hp_runs_out() {
    let mut w = world();
    let i = hill::spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    w.units[i].hp = 5.0;
    w.units[i].burning = 30.0;
    for _ in 0..120 {
        tick(&mut w, 1.0 / 60.0);
    }
    assert!(!w.units[i].alive, "the hill never burned out");
    assert_eq!(w.units[i].hp, 0.0);
}

#[test]
fn fire_spreads_to_a_flammable_neighbour() {
    let mut w = world();
    let a = hill::spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    let b = hill::spawn_hill(&mut w, Vec2 { x: 112.0, y: 100.0 }, 1, 2);
    w.units[a].burning = 30.0;
    let mut lit = false;
    for _ in 0..600 {
        tick(&mut w, 1.0 / 60.0);
        if w.units[b].burning > 0.0 {
            lit = true;
            break;
        }
    }
    assert!(lit, "fire never crossed a 12 px gap between two hills");
}

#[test]
fn a_wet_body_does_not_catch() {
    let mut w = world();
    w.terrains.push(crate::sim::world::mk_terrain(
        crate::sim::terrain::TerrainKind::Water,
        Vec2 { x: 100.0, y: 100.0 },
        40.0,
    ));
    // Re-recorded 2026-12-16 for the `wetAt` fix: `kindle` now reads the
    // shelved water field's depth, not footprint membership, so the fixture
    // must build that field first. The assertion is unchanged.
    w.rebuild_water();
    let i = hill::spawn_hill(&mut w, Vec2 { x: 100.0, y: 100.0 }, 0, 1);
    // `:11066`: a wet body does not light unless it is already burning.
    assert!(!kindle(&mut w, i, IGNITE_SECONDS));
}
