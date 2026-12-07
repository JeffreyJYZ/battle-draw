//! Landing on ice and the landing sound, through a real `Battle::tick`:
//! `depthAt >= d && !frozenAt` (`c3e6031.pretty.js:11361`) and the
//! Splash/Flop/Land emit (`:11362-11374`).

use super::*;
use crate::sim::dust::DustKind;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{mk_terrain, mk_unit};

/// Drop `brush` from `z = 10` onto the given terrain and return the first
/// landing puff's kind plus every sound the fall queued.
fn drop_onto(
    brush: &str,
    terrains: &[(TerrainKind, f32)],
    break_ice: bool,
) -> (DustKind, Vec<(String, f32)>) {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 5);
    b.started = true;
    for (k, r) in terrains {
        b.world.terrains.push(mk_terrain(*k, at, *r));
    }
    b.world.rebuild_water();
    if break_ice {
        b.world.ice.harm(at, 100.0, 10.0, 0.0);
        assert_eq!(b.world.ice.hp_at(at), 0.0, "the ice did not break");
    }
    let mut u = mk_unit(0, 0, defs::index_of(brush), at);
    u.z = 10.0;
    // Stunned: it falls straight down instead of walking away.
    u.stun = 10.0;
    b.world.units.push(u);
    let cur = b.world.sounds.written();
    for _ in 0..30 {
        b.tick(1.0 / 60.0);
        if b.world.units[0].z <= 0.0 {
            break;
        }
    }
    let puff = b.world.dust.get(0).expect("the landing raised no puff");
    let heard = (cur..b.world.sounds.written())
        .filter_map(|s| Some((b.world.sounds.kind_name(s)?, b.world.sounds.size(s)?)))
        .collect();
    (puff.kind, heard)
}

fn named(events: &[(String, f32)], name: &str) -> bool {
    events.iter().any(|(k, _)| k == name)
}

#[test]
fn a_landing_in_open_water_splashes() {
    let (kind, heard) = drop_onto("Soldier", &[(TerrainKind::Water, 120.0)], false);
    assert_eq!(kind, DustKind::Splash);
    assert!(named(&heard, "Splash"), "no Splash sound: {heard:?}");
}

#[test]
fn a_landing_on_whole_ice_is_dry() {
    // Deep water under a live ice sheet: `depthAt` is gated by the ice, so the
    // puff is dust and the sound is Land, not Splash.
    let (kind, heard) = drop_onto(
        "Soldier",
        &[(TerrainKind::Water, 120.0), (TerrainKind::Ice, 80.0)],
        false,
    );
    assert_eq!(kind, DustKind::Dust, "a frozen surface splashed");
    assert!(named(&heard, "Land"), "no Land sound: {heard:?}");
    assert!(!named(&heard, "Splash"));
}

#[test]
fn a_landing_on_broken_ice_is_wet_again() {
    // The ice field is the live per-cell one: a cell a blast has broken is
    // water again, whatever the footprint was painted with.
    let (kind, heard) = drop_onto(
        "Soldier",
        &[(TerrainKind::Water, 120.0), (TerrainKind::Ice, 80.0)],
        true,
    );
    assert_eq!(kind, DustKind::Splash);
    assert!(named(&heard, "Splash"));
}

#[test]
fn an_aquatic_body_flops_on_dry_ground() {
    // `aquatic` is the Piranha's alone (`c3e6031:5185`): out of water it flops.
    let (kind, heard) = drop_onto("Piranha", &[], false);
    assert_eq!(kind, DustKind::Dust);
    assert!(named(&heard, "Flop"), "no Flop sound: {heard:?}");
}

#[test]
fn the_landing_sound_size_is_the_extracted_form() {
    // `min(2, impact / 400) * radius / 9` (`:11372` with `v.b = 9`, `:11647`).
    let (_, heard) = drop_onto("Soldier", &[], false);
    let (_, size) = heard
        .iter()
        .find(|(k, _)| k == "Land")
        .expect("no Land sound");
    let radius = crate::sim::defs::UNIT_DEFS[crate::sim::defs::index_of("Soldier")].radius;
    let impact = (2.0 * crate::sim::toss::GRAVITY * 10.0f32).sqrt();
    let want = impact.min(800.0) / 400.0 * radius / 9.0;
    // One Euler step of slop in the impact speed.
    assert!((size - want).abs() < 0.06, "size {size} want {want}");
}
