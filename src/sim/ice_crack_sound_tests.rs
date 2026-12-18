//! Ice crack and break sound bridge (`c3e6031.pretty.js:6529-6560`): a blast
//! that cracks or breaks live ice queues `IceCrack` / `IceBreak` through the
//! already-routed event, drains both lists each tick, and queues nothing on a
//! no-harm tick or a repeat tick.

use super::terrain::TerrainKind;
use super::terrain_ice::IceField;
use super::world::{World, mk_terrain};
use crate::types::Vec2;

fn ice_world() -> World {
    let mut w = World::new(200.0, 200.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Ice,
        Vec2 { x: 100.0, y: 100.0 },
        20.0,
    ));
    w.ice = IceField::over(&w.terrains, w.w, w.h);
    w
}

fn named(w: &World, name: &str) -> Vec<u64> {
    (0..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some(name))
        .collect()
}

/// A crack above the 0.4 hp gate queues one `IceCrack` at magnitude 1.
#[test]
fn a_crack_above_the_gate_queues_one_ice_crack_at_magnitude_one() {
    let mut w = ice_world();
    assert!(w.ice.harm(Vec2 { x: 100.0, y: 100.0 }, 8.0, 0.3, 0.25));
    let expected_x = w.ice.grid().centre(w.ice.cracked()[0]).x;
    super::terrain_hazards::apply(&mut w);
    let heard = named(&w, "IceCrack");
    assert_eq!(heard.len(), 1, "crack queued {} events", heard.len());
    assert_eq!(w.sounds.size(heard[0]), Some(1.0), "crack magnitude moved");
    let at = w.sounds.position(heard[0]).expect("slot still in ring");
    assert_eq!(at.0, expected_x, "IceCrack must sit at the cracked cell");
    assert!(w.ice.cracked().is_empty(), "cracked list not drained");
}

/// A crack at or below 0.4 hp queues `IceCrack` at magnitude 2.
#[test]
fn a_crack_at_or_below_the_gate_queues_ice_crack_at_magnitude_two() {
    let mut w = ice_world();
    assert!(w.ice.harm(Vec2 { x: 100.0, y: 100.0 }, 8.0, 0.7, 0.25));
    // At least one cracked cell must have survived above zero hp.
    assert!(w.ice.cracked().iter().any(|&i| w.ice.hp_at_index(i) > 0.0));
    let expected_x = w.ice.grid().centre(w.ice.cracked()[0]).x;
    let expected_mag = if w.ice.hp_at_index(w.ice.cracked()[0]) <= 0.4 {
        2.0
    } else {
        1.0
    };
    super::terrain_hazards::apply(&mut w);
    let heard = named(&w, "IceCrack");
    assert_eq!(heard.len(), 1, "crack queued {} events", heard.len());
    assert_eq!(
        w.sounds.size(heard[0]),
        Some(expected_mag),
        "crack magnitude wrong"
    );
    let at = w.sounds.position(heard[0]).expect("slot still in ring");
    assert_eq!(at.0, expected_x, "IceCrack must sit at the cracked cell");
}

/// A broken cell queues one `IceBreak` at the centroid with `min(3, n/4)`.
#[test]
fn a_broken_cell_queues_one_ice_break_at_the_centroid() {
    let mut w = ice_world();
    assert!(w.ice.harm(Vec2 { x: 100.0, y: 100.0 }, 8.0, 9.0, 0.0));
    let n = w.ice.broken().len() as f32;
    assert!(n > 0.0);
    let expected_x: f32 = w
        .ice
        .broken()
        .iter()
        .map(|&i| w.ice.grid().centre(i).x)
        .sum::<f32>()
        / n;
    let expected_size = (n / 4.0).min(3.0);
    super::terrain_hazards::apply(&mut w);
    let heard = named(&w, "IceBreak");
    assert_eq!(heard.len(), 1, "break queued {} events", heard.len());
    assert_eq!(
        w.sounds.size(heard[0]),
        Some(expected_size),
        "break magnitude"
    );
    let at = w.sounds.position(heard[0]).expect("slot still in ring");
    assert_eq!(at.0, expected_x, "IceBreak must sit at the centroid");
    assert!(w.ice.broken().is_empty(), "broken list not drained");
}

/// A tick with no harm queues neither sound.
#[test]
fn a_no_harm_tick_queues_no_ice_sound() {
    let mut w = ice_world();
    super::terrain_hazards::apply(&mut w);
    assert_eq!(w.sounds.written(), 0, "a no-harm tick queued a sound");
    assert!(w.ice.cracked().is_empty());
    assert!(w.ice.broken().is_empty());
}

/// The second tick queues nothing because both lists were drained.
#[test]
fn a_repeat_tick_queues_no_ice_sound() {
    let mut w = ice_world();
    assert!(w.ice.harm(Vec2 { x: 100.0, y: 100.0 }, 8.0, 9.0, 0.0));
    super::terrain_hazards::apply(&mut w);
    let after = w.sounds.written();
    super::terrain_hazards::apply(&mut w);
    assert_eq!(
        w.sounds.written(),
        after,
        "a drained tick queued another sound"
    );
}
