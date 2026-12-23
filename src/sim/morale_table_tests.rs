//! Production tests for the extracted per-unit morale blocks the audit found
//! mapped to STEADY (`docs/reports/2026-12-16-core-stats-audit.md`, row 7).
//! Each bundle number is asserted directly, not against an old port value.

use super::fear::SCALE;
use super::morale_table::for_unit;
use crate::sim::morale::breaks;

#[test]
fn backline_units_share_the_soldier_block() {
    for name in [
        "Soldier",
        "Flamethrower",
        "Grenadier",
        "Sniper",
        "Archer",
        "Mage",
        "Necromancer",
    ] {
        let m = for_unit(name); // m466:68-84
        assert!(m.can_break, "{name} must rout");
        assert!((m.break_at - 0.22).abs() < 1e-6, "{name}");
        assert!((m.rally_at - 0.55).abs() < 1e-6, "{name}");
        assert!((m.min_flee_time - 2.5).abs() < 1e-6, "{name}");
        assert!((m.death_fear - SCALE).abs() < 1e-6, "{name}");
        assert!((m.panic_fear - 0.5 * SCALE).abs() < 1e-6, "{name}");
    }
}

#[test]
fn the_giant_breaks_earlier_and_declares_no_holds_nerve() {
    let g = for_unit("Giant"); // c3:21396-21402
    assert!((g.break_at - 0.08).abs() < 1e-6);
    // `holdsNerve` is the Cheetah's (:23349-23352), not the Giant's: with the
    // static flag gone a Giant at zero morale breaks.
    assert!(
        breaks(&g, 0.0),
        "the Giant still holds its nerve statically"
    );
    assert!((g.baseline - 1.0).abs() < 1e-6);
    assert!((g.odds_weight - 0.1).abs() < 1e-6);
    assert!((g.hit_shock).abs() < 1e-6);
}

#[test]
fn non_breaking_tables_carry_their_display_and_fear_values() {
    let boar = for_unit("Boar"); // c3:22512-22527
    assert!(!boar.can_break);
    assert!((boar.baseline - 0.9).abs() < 1e-6);
    assert!((boar.casualty_weight - 0.15).abs() < 1e-6);
    assert!((boar.wound_weight - 0.8).abs() < 1e-6);
    assert!((super::morale_table::fear_weights("Boar").0 - 0.4 * SCALE).abs() < 1e-6);
    let gator = for_unit("Alligator"); // c3:2142-2157
    assert!(!gator.can_break);
    assert!((gator.wound_weight - 0.5).abs() < 1e-6);
    let snake = for_unit("Snake"); // c3:20820-20835
    assert!(!snake.can_break);
    assert!((snake.wound_weight - 0.3).abs() < 1e-6);
    let ant = for_unit("Ant"); // c3:14751
    assert!(!ant.can_break);
    assert!((ant.baseline - 1.0).abs() < 1e-6);
    assert!((super::morale_table::fear_weights("Ant").0 - 0.1 * SCALE).abs() < 1e-6);
}

#[test]
fn row_nine_fear_scale_is_the_only_amplitude_divergence() {
    // PARITY row 9 records the accepted 0.3 amplitude scale; row 7's table
    // uses the same constant rather than a second, competing number.
    assert!((SCALE - 0.3).abs() < 1e-6);
    assert!((for_unit("Soldier").death_fear - SCALE).abs() < 1e-6);
}
