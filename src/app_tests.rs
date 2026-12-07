//! App state machine tests: routing, the team toggle, and the result handoff.

use super::*;
use crate::run::run_to_result;
use crate::sim::battle::Mode;
use crate::types::Drawing;
use crate::ui::result::TeamId;

fn both_sides() -> AppState {
    let mut s = AppState::new();
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 200.0, 420.0, 320.0));
    s.editor
        .drawing
        .strokes
        .push(stroke(0, 860.0, 1080.0, 320.0));
    s
}

#[test]
fn starts_on_the_editor() {
    assert_eq!(AppState::new().screen, Screen::Editor);
}

#[test]
fn start_battle_builds_a_battle_from_the_drawing() {
    let mut s = both_sides();
    s.start_battle();
    assert_eq!(s.screen, Screen::Battle);
    let battle = s.battle.as_ref().expect("battle built");
    assert!(!battle.world.units.is_empty(), "no units spawned");
    let teams: Vec<u8> = battle.world.units.iter().map(|u| u.team).collect();
    assert!(
        teams.contains(&0) && teams.contains(&1),
        "one side only: {teams:?}"
    );
}

#[test]
fn the_toggle_selects_team_mode() {
    let mut s = both_sides();
    s.start_battle();
    assert!(matches!(s.battle.as_ref().unwrap().mode, Mode::Normal));

    s.editor.team_battle = true;
    s.start_battle();
    assert!(matches!(s.battle.as_ref().unwrap().mode, Mode::Team));
}

#[test]
fn rematch_uses_a_new_seed() {
    let mut s = both_sides();
    s.start_battle();
    let first = s.seed;
    s.rematch();
    assert_eq!(s.seed, first + 1);
}

#[test]
fn the_battle_runs_to_a_result_with_a_chart_series() {
    let mut s = both_sides();
    s.start_battle();
    assert!(
        run_to_result(&mut s, 60 * 60 * 5, true),
        "battle never finished"
    );
    assert_eq!(s.screen, Screen::Result);
    let outcome = s.outcome.as_ref().expect("outcome built");
    assert!(!outcome.series.is_empty(), "alive series is empty");
    assert!(outcome.winner.is_some(), "no winner reported");
    assert!(s.ticks > 0, "no ticks consumed");
}

#[test]
fn every_screen_renders_headless() {
    let mut s = both_sides();
    let size = (crate::ui::theme::CANVAS_W, crate::ui::theme::CANVAS_H);
    let _ = crate::ui::dump::dump(AppState::new(), size);

    s.start_battle();
    let battle_rows = crate::ui::dump::dump(s, size);
    assert!(crate::ui::dump::row_with_key(&battle_rows, "battle").is_some());

    let mut s = both_sides();
    s.start_battle();
    assert!(run_to_result(&mut s, 60 * 60 * 5, true));
    let result_rows = crate::ui::dump::dump(s, size);
    let result = crate::ui::dump::row_with_key(&result_rows, "result")
        .expect("result screen is not the active view");
    assert!(result.contains("text=") || !result.is_empty());
    assert!(
        crate::ui::dump::row_with_key(&result_rows, "report-chart").is_some(),
        "chart is missing from the result screen"
    );
    let winner =
        crate::ui::dump::row_with_key(&result_rows, "result-text").expect("no winner line");
    assert!(
        ["Red team wins!", "Blue team wins!", "It's a draw!"]
            .iter()
            .any(|w| winner.contains(w)),
        "winner line unreadable: {winner}"
    );
}

#[test]
fn split_puts_each_stroke_on_its_side() {
    let mut d = Drawing {
        strokes: Vec::new(),
    };
    d.strokes.push(stroke(0, 100.0, 300.0, 320.0));
    d.strokes.push(stroke(0, 900.0, 1100.0, 320.0));
    let (left, right) = split_at_midline(&d);
    assert_eq!((left.strokes.len(), right.strokes.len()), (1, 1));
}

#[test]
fn a_won_battle_reports_the_losing_side_at_zero() {
    let mut s = both_sides();
    s.start_battle();
    assert!(run_to_result(&mut s, 60 * 60 * 5, true));
    let (red, blue) = s.battle.as_ref().unwrap().result_metric();
    match s.outcome.as_ref().unwrap().winner {
        Some(TeamId::Red) => assert_eq!(blue, 0),
        Some(TeamId::Blue) => assert_eq!(red, 0),
        None => {}
    }
}
