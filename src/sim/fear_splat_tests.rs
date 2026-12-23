//! Extracted splat weights: a morale break splats `panicFear` over 70 px
//! (`c3e6031.pretty.js:6133-6138`), and a death splats `deathFear` over 90 px
//! (`c3:6613-6619`). For Soldier the bundle has `panicFear: 0.5` (`c3:12405`,
//! `module466.txt:82`) and `deathFear: 1` (`c3:12406`, `module466.txt:83`).

use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::fear::SCALE;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// Place a unit on a cell centre so bilinear sampling reads the splat amount
/// with falloff exactly 1 at the unit's own cell.
fn soldier_at_cell_centre() -> (World, Vec2) {
    let mut w = World::new(1280.0, 720.0, 1);
    let at = Vec2 { x: 20.0, y: 20.0 };
    w.units.push(mk_unit(0, 0, index_of("Soldier"), at));
    (w, at)
}

#[test]
fn a_breaking_soldier_splats_its_panic_fear() {
    let (mut w, at) = soldier_at_cell_centre();
    w.units[0].morale = 0.0;
    w.units[0].bravery = 1.0;
    w.units[0].state = state::IDLE;
    crate::sim::step::morale_pass::pass(&mut w, 1.0 / 60.0);
    step::step(&mut w, 0, None, None, 1.0 / 60.0);
    assert_eq!(w.units[0].state, state::FLEE, "Soldier did not break");
    let got = w.records.fear.sample(0, at.x, at.y);
    let panic_fear = 0.5 * SCALE;
    let death_fear = SCALE;
    assert!(
        (got - panic_fear).abs() < 1e-6,
        "panic splat used {got}, want panicFear {panic_fear} (deathFear is {death_fear})"
    );
}

#[test]
fn a_dying_soldier_splats_its_death_fear() {
    let (mut w, at) = soldier_at_cell_centre();
    damage::apply(&mut w, 0, 10_000.0, -1);
    assert!(!w.units[0].alive, "Soldier survived a lethal hit");
    let got = w.records.fear.sample(0, at.x, at.y);
    let death_fear = SCALE;
    let panic_fear = 0.5 * SCALE;
    assert!(
        (got - death_fear).abs() < 1e-6,
        "death splat used {got}, want deathFear {death_fear} (panicFear is {panic_fear})"
    );
}
