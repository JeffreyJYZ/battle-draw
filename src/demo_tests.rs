//! The demo's own gate: a finished battle lays out, an unfinished one does not.

use super::*;

#[test]
fn the_result_layout_gate_really_fails_an_unfinished_battle() {
    // An editor/empty state has no result screen, so the gate must refuse it.
    assert!(!layout_result(AppState::new()));
}

#[test]
fn a_finished_normal_battle_passes_the_gate() {
    let mut state = AppState::headless();
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 200.0, 420.0, 320.0));
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 860.0, 1080.0, 320.0));
    state.start_battle();
    assert!(run::run_to_result(&mut state, MAX_SIM_FRAMES, true));
    assert!(layout_result(state));
}

#[test]
fn both_modes_complete() {
    assert!(one_battle(false));
    assert!(one_battle(true));
}

/// The demo must report the card's rows, not just that a screen exists: a report that was
/// never built would leave `rows=0` while every layout gate still passed.
#[test]
fn a_finished_battle_lays_out_rows_and_both_actions() {
    let mut state = AppState::headless();
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 200.0, 420.0, 320.0));
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 860.0, 1080.0, 320.0));
    state.start_battle();
    assert!(run::run_to_result(&mut state, MAX_SIM_FRAMES, true));
    let rows = layout_rows(state).expect("no laid-out result tree");
    let units = crate::demo_rows::unit_rows(&rows);
    assert!(!units.is_empty(), "the card drew no unit rows");
    for row in &units {
        assert!(!row.name.is_empty(), "{} drew no name", row.key);
        assert!(
            row.counts.contains('\u{2192}'),
            "{} drew no counts",
            row.key
        );
    }
    let acts = crate::demo_rows::actions(&rows);
    assert_eq!(acts.len(), 2, "the card drew {} actions", acts.len());
}
