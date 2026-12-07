//! The per-name gate table: every reference `perSecond` budget, the frame-cap
//! exemptions, and `lightning-water`'s own row (`c3e6031.pretty.js:7205-7356`).

use super::gates::Gates;
use super::names::{GATES, Id};
use super::voice::Voice;

/// Every `perSecond` in the bundle is on its own name (`:7225-7280`), never on a
/// preset group; `splash-big` has none even though it shares Splash's row.
#[test]
fn the_name_table_carries_every_reference_budget() {
    let gate = |v: Voice| &GATES[v.gate().expect("a gated name") as usize];
    assert_eq!(gate(Voice::Steam).per_second, Some(3.0)); // `:7225`
    assert_eq!(gate(Voice::SlimeHop).per_second, Some(9.0)); // `:7226`
    assert_eq!(gate(Voice::SlimeSplit).per_second, Some(6.0)); // `:7227`
    assert_eq!(gate(Voice::GiantHit).per_second, Some(1.0)); // `:7232`
    assert_eq!(gate(Voice::Cough).per_second, Some(4.0)); // `:7253`
    assert_eq!(gate(Voice::GatorHiss).per_second, Some(0.3)); // `:7277`
    assert_eq!(gate(Voice::PiranhaBite).per_second, Some(2.0)); // `:7279`
    assert_eq!(gate(Voice::Splash).per_second, Some(6.0)); // `:7280`
    assert!(gate(Voice::LightningWater).burst); // `:7242`
    assert!(gate(Voice::RomanCharge).always); // `:7250`
    assert!(gate(Voice::RomanChargeCrowd).always); // `:7251`
    assert!(!gate(Voice::GatorHiss).always);
}

/// `lightning-water` has its own row (`:7239-7243`): 0.2 / max 12 / priority 7 /
/// jitter 0.15, over the Spell row its preset shares.
#[test]
fn lightning_water_carries_its_own_row() {
    let gate = &GATES[Id::LightningWater as usize];
    let row = gate.row.as_ref().expect("lightning-water has no row");
    assert_eq!(row.volume, 0.2);
    assert_eq!(row.max_window, 12);
    assert_eq!(row.priority, 7);
    assert_eq!(row.jitter, 0.15);
}

/// Each budget refuses once its own `asked` count is past it: the odds are
/// `perSecond / asked`, so a near-certain draw fails while asked > budget.
#[test]
fn every_name_budget_refuses_past_its_limit() {
    let budgets = [
        (Voice::Steam, 3.0),
        (Voice::SlimeHop, 9.0),
        (Voice::SlimeSplit, 6.0),
        (Voice::GiantHit, 1.0),
        (Voice::Cough, 4.0),
        (Voice::GatorHiss, 0.3),
        (Voice::PiranhaBite, 2.0),
        (Voice::Splash, 6.0),
    ];
    for (voice, budget) in budgets {
        let id = voice.gate().expect("a budgeted name");
        let mut g = Gates::new();
        for _ in 0..((budget as usize) + 1) {
            g.note_asked(id);
        }
        assert!(
            !g.per_second_allows(id, budget, 0.999),
            "{voice:?} passed past its {budget}/s budget"
        );
        // At the budget the same draw passes.
        let mut at = Gates::new();
        for _ in 0..(budget as usize) {
            at.note_asked(id);
        }
        assert!(
            at.per_second_allows(id, budget, 0.999),
            "{voice:?} refused at its {budget}/s budget"
        );
    }
}
