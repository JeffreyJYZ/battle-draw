//! The result card's numbers, each checked against the battle that produced it.
//!
//! Every fixture here is a real battle: strokes go through `AppState::start_battle`, the
//! sim runs to its own result, and `finish_if_done` builds the outcome and the tally. The
//! card is then rendered headless and its drawn text is read back, so a number is checked
//! where a player sees it, not only where it is computed.

#[path = "result_reconcile_card.rs"]
mod card;
#[path = "result_reconcile_degenerate_tests.rs"]
mod degenerate;
#[path = "result_reconcile_derive.rs"]
mod derive;
#[path = "result_reconcile_numbers_tests.rs"]
mod numbers;
#[path = "result_reconcile_rows_tests.rs"]
mod rows;
#[path = "result_reconcile_tiles_tests.rs"]
mod tiles;

use crate::app::{AppState, stroke};
use crate::run::run_to_result;
use crate::sim::defs;
use crate::types::Drawing;
use crate::ui::result_probe;

/// Far more frames than any fixture needs; a fixture that hits it panics instead.
pub const MAX_FRAMES: u32 = 60 * 60 * 4;

pub fn soldier() -> u32 {
    defs::index_of("Soldier") as u32
}

/// Asymmetric single brush: 45 soldiers against 11, over in about 10 s.
pub fn hold_the_line() -> Vec<(u32, f32, f32, f32)> {
    let s = soldier();
    vec![
        (s, 100.0, 420.0, 300.0),
        (s, 100.0, 420.0, 360.0),
        (s, 100.0, 420.0, 420.0),
        (s, 860.0, 1100.0, 360.0),
    ]
}

/// Two brushes a side, so both panels grow a `Total` row and the rows must add up.
pub fn two_brushes() -> Vec<(u32, f32, f32, f32)> {
    let (soldier, archer) = (soldier(), defs::index_of("Archer") as u32);
    vec![
        (soldier, 100.0, 420.0, 260.0),
        (archer, 100.0, 420.0, 380.0),
        (soldier, 860.0, 1100.0, 300.0),
        (archer, 860.0, 1100.0, 400.0),
    ]
}

/// A single unit a side.
pub fn one_each() -> Vec<(u32, f32, f32, f32)> {
    let s = soldier();
    vec![(s, 300.0, 320.0, 360.0), (s, 960.0, 980.0, 360.0)]
}

pub fn app(strokes: &[(u32, f32, f32, f32)], seed: u64) -> AppState {
    let mut s = AppState::headless();
    s.seed = seed;
    s.editor.drawing = Drawing {
        strokes: strokes
            .iter()
            .map(|(b, x0, x1, y)| stroke(*b, *x0, *x1, *y))
            .collect(),
    };
    // 2026-12-16: only a team round reaches a result now (`c3e6031.pretty.js:10446`),
    // so the shared fixture selects teams before Start.
    s.editor.team_battle = true;
    s.start_battle();
    s
}

/// The app after its own path has produced the result screen.
pub fn finished(strokes: &[(u32, f32, f32, f32)], seed: u64) -> AppState {
    let mut s = app(strokes, seed);
    assert!(
        run_to_result(&mut s, MAX_FRAMES, true),
        "seed {seed} produced no result"
    );
    s
}

pub fn frame(s: &AppState) -> Vec<card::Drawn> {
    let outcome = s.outcome.clone().expect("no outcome");
    let report = s.report.clone().expect("no report");
    result_probe::frame(outcome, report)
        .into_iter()
        .map(|e| card::Drawn {
            key: e.key,
            text: e.text,
        })
        .collect()
}

pub fn drawn(frame: &[card::Drawn], key: &str) -> String {
    frame
        .iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.text.clone())
        .unwrap_or_else(|| panic!("the card drew no {key}"))
}

pub fn drawn_u32(frame: &[card::Drawn], key: &str) -> u32 {
    drawn(frame, key)
        .parse()
        .unwrap_or_else(|_| panic!("{key} is not a count: {:?}", drawn(frame, key)))
}
