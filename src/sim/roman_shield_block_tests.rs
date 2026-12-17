//! Roman shield block 0.65 (`c3:5549`): a shield-facing body takes `1 - block`
//! damage, while a hit from behind or on an unshielded body keeps full damage.
//! Fail-on-old: the old 0.5 data returns 0.5 instead of 0.35.

use super::*;
use crate::sim::world::World;
use crate::types::Vec2;

/// Bundle `shield.block` for the Roman (`c3:5549`); the port reads it from data.
const BUNDLE_BLOCK: f32 = 0.65;
/// `m = 1 - R(...)` with `R = block` (`c3:10996-10998`, `:11028-11039`).
const SHIELDED_MULT: f32 = 1.0 - BUNDLE_BLOCK;

fn roman_world() -> World {
    let mut w = world::World::new(400.0, 400.0, 1);
    let mut target = world::mk_unit(0, 1, defs::index_of("Roman"), Vec2 { x: 100.0, y: 100.0 });
    target.facing = 0.0; // faces +x
    let attacker = world::mk_unit(1, 0, defs::index_of("Soldier"), Vec2 { x: 150.0, y: 100.0 });
    w.units.push(target);
    w.units.push(attacker);
    w
}

#[test]
fn shield_facing_roman_takes_bundle_block_multiplier() {
    let mut w = roman_world();
    let hp0 = w.units[0].hp;
    let m = damage::apply(&mut w, 0, 10.0, 1);
    let front = hp0 - w.units[0].hp;
    assert!(
        (m - SHIELDED_MULT).abs() < 1e-6,
        "multiplier {m}, want {SHIELDED_MULT}"
    );
    assert!(
        (front - 10.0 * SHIELDED_MULT).abs() < 1e-4,
        "loss {front}, want {}",
        10.0 * SHIELDED_MULT
    );

    // An attacker behind the shield gets no block at all.
    w.units[0].hp = hp0;
    w.units[1].pos = Vec2 { x: 50.0, y: 100.0 };
    let m = damage::apply(&mut w, 0, 10.0, 1);
    let back = hp0 - w.units[0].hp;
    assert!((m - 1.0).abs() < 1e-6, "behind multiplier {m}");
    assert!((back - 10.0).abs() < 1e-4, "behind loss {back}");
}

#[test]
fn shield_fix_leaves_other_defences_and_fields_unchanged() {
    let roman = &defs::UNIT_DEFS[defs::index_of("Roman")];
    let shield = roman.shield.as_ref().expect("Roman declares a shield");
    assert!(
        (shield.block - BUNDLE_BLOCK).abs() < 1e-6,
        "block {}",
        shield.block
    );
    assert!((shield.arc - 0.5).abs() < 1e-6, "arc {}", shield.arc);
    assert!((shield.brace - 40.0).abs() < 1e-6, "brace {}", shield.brace);
    assert!(
        defs::UNIT_DEFS[defs::index_of("Soldier")].shield.is_none(),
        "an unshielded def gained a shield"
    );
    // 0.5 water armour belongs to the Alligator, not to the shield fix.
    let alligator = &defs::UNIT_DEFS[defs::index_of("Alligator")];
    assert!(
        (alligator.water_armor.unwrap() - 0.5).abs() < 1e-6,
        "Alligator water armour changed"
    );

    let mut w = world::World::new(400.0, 400.0, 1);
    w.units.push(world::mk_unit(
        0,
        1,
        defs::index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(world::mk_unit(
        1,
        0,
        defs::index_of("Soldier"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    let hp0 = w.units[0].hp;
    let m = damage::apply(&mut w, 0, 10.0, 1);
    assert!((m - 1.0).abs() < 1e-6, "unshielded multiplier {m}");
    assert!((hp0 - w.units[0].hp - 10.0).abs() < 1e-4, "unshielded loss");
}
