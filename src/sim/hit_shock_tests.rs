//! Direct-hit morale shock must come from the bundle's morale table
//! (`c3e6031.pretty.js:11018`), not from `UnitDef::hit_shock`, a field
//! `unit-stats.json` never declared. Every expectation below is a bundle
//! number transcribed by hand, never read back through the production table.

use super::*;
use crate::sim::world::World;
use crate::types::Vec2;

/// A blow small enough that every fixture target survives to be inspected.
const BASE: f32 = 10.0;
/// Start morale at a known value instead of a table baseline.
const MORALE_START: f32 = 1.0;

fn direct_hit_world(target_name: &str) -> World {
    let mut w = World::new(400.0, 400.0, 1);
    let mut target = world::mk_unit(
        0,
        1,
        defs::index_of(target_name),
        Vec2 { x: 100.0, y: 100.0 },
    );
    target.morale = MORALE_START;
    target.facing = 0.0; // faces +x, toward the attacker
    let attacker = world::mk_unit(1, 0, defs::index_of("Soldier"), Vec2 { x: 150.0, y: 100.0 });
    w.units.push(target);
    w.units.push(attacker);
    w
}

/// Drive the production applier and compare against the transcribed bundle
/// declaration. `shock` is the oracle; it is not fetched from `for_unit`.
fn assert_shock(name: &str, shock: f32) {
    let mut w = direct_hit_world(name);
    let hp0 = w.units[0].hp;
    let m = damage::apply(&mut w, 0, BASE, 1);
    assert!(hp0 > BASE, "{name} died before morale could be read");
    assert!((m - 1.0).abs() < 1e-6, "{name} unblocked m {m}");
    let drop = MORALE_START - w.units[0].morale;
    assert!(
        (drop - shock).abs() < 1e-6,
        "{name} shock {drop}, want {shock}"
    );
}

#[test]
fn seven_declared_units_lose_their_bundle_shock() {
    assert_shock("Alligator", 0.02); // c3:2148
    assert_shock("Rat", 0.03); // c3:13883
    assert_shock("Cavalry", 0.02); // c3:15594
    assert_shock("Ape", 0.03); // c3:17290
    assert_shock("Snake", 0.02); // c3:20826
    assert_shock("Boar", 0.02); // c3:22518
    assert_shock("Cheetah", 0.03); // c3:23166
}

#[test]
fn zero_declaration_units_lose_nothing() {
    // The Ant inherits the shared backline block's 0 at c3:12397 through
    // :14751; the unsupported 0.25 from defs_table is gone.
    assert_shock("Ant", 0.0);
    assert_shock("Soldier", 0.0); // c3:12391-12400
    // c3:22826 overrides only breakAt and oddsWeight; the shared module466
    // block declares hitShock 0 (module466.txt:74).
    assert_shock("Ninja", 0.0);
}

#[test]
fn shield_multiplier_still_gates_the_shock_path() {
    let mut w = direct_hit_world("Roman");
    let m = damage::apply(&mut w, 0, BASE, 1);
    assert!((m - 0.35).abs() < 1e-6, "shielded m {m}, want 0.35");
    assert!(
        (w.units[0].morale - MORALE_START).abs() < 1e-6,
        "a zero-declaration shielded body lost morale"
    );
}

#[test]
fn shock_clamps_morale_at_zero() {
    let mut w = direct_hit_world("Ape"); // c3:17290, shock 0.03
    w.units[0].morale = 0.01;
    damage::apply(&mut w, 0, BASE, 1);
    assert_eq!(w.units[0].morale, 0.0);
}
