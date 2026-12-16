//! The report hook: built once from the finished battle, drawn on the card, and the
//! card's two buttons moving the app.

use super::*;
use crate::run::run_to_result;
use crate::types::Screen;
use crate::ui::dump::{dump, keys_of, row_with_key, text_of};
use crate::ui::result::ResultAction;
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (1280.0, 720.0);

/// Two squads a side, the shape a player would draw.
/// 2026-12-16: teams, because a normal round no longer reaches a result.
fn both_sides() -> AppState {
    let mut s = AppState::headless();
    s.editor.team_battle = true;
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

/// A finished battle sitting on the result screen.
fn at_result() -> AppState {
    let mut s = both_sides();
    s.start_battle();
    assert!(run_to_result(&mut s, 60 * 60 * 5, true), "no result");
    s
}

#[test]
fn a_finished_battle_builds_a_report_with_a_row_per_brush() {
    let s = at_result();
    let report = s.report.as_ref().expect("no report built with the outcome");
    for team in &report.teams {
        assert!(!team.rows.is_empty(), "{:?} has no rows", team.team);
        for unit in team.units() {
            assert!(!unit.name.is_empty(), "brush {} unnamed", unit.brush);
            assert!(unit.fielded > 0, "brush {} fielded nothing", unit.brush);
            assert!(
                unit.survived <= unit.fielded,
                "brush {} survived more than it fielded",
                unit.brush
            );
        }
    }
    // Both drawn brushes appear on their own side.
    let red: Vec<u32> = report.teams[0].units().iter().map(|u| u.brush).collect();
    let blue: Vec<u32> = report.teams[1].units().iter().map(|u| u.brush).collect();
    assert!(red.contains(&0), "Red has no soldier row: {red:?}");
    assert!(blue.contains(&0), "Blue has no soldier row: {blue:?}");
}

#[test]
fn the_outcome_and_its_report_are_built_only_once() {
    let mut s = at_result();
    let first = s.report.clone().expect("no report");
    // Re-entering the path must return on the guard, not rebuild.
    s.finish_if_done();
    assert_eq!(
        s.report.as_ref(),
        Some(&first),
        "the report was rebuilt by a second finish_if_done"
    );
}

#[test]
fn the_card_draws_a_row_for_every_brush_that_fought() {
    let s = at_result();
    let keys = keys_of(&dump(s, SIZE));
    let rows = keys
        .iter()
        .filter(|k| k.starts_with("report-unit-"))
        .count();
    // Two brushes plus one `Total` line, over two panels.
    assert!(rows >= 4, "the card drew {rows} row keys: {keys:?}");
    assert!(keys.iter().any(|k| k == "report-team-0"), "no Red panel");
    assert!(keys.iter().any(|k| k == "report-team-1"), "no Blue panel");
}

#[test]
fn the_card_draws_the_winner_badge_and_the_band_line() {
    let s = at_result();
    let winner = s.outcome.as_ref().and_then(|o| o.winner).map(|t| t.index());
    let drawn = dump(s, SIZE);
    if let Some(side) = winner {
        let badge = row_with_key(&drawn, &format!("report-badge-text-{side}"))
            .expect("the winning side drew no badge");
        assert!(badge.contains("Winner"), "wrong badge: {badge}");
    }
    let sub = row_with_key(&drawn, "report-sub").expect("no band line");
    assert!(
        text_of(sub).contains(" in "),
        "the sub line has no band: {sub}"
    );
}

/// The keys the labels advertise are the keys the run loop binds.
#[test]
fn both_labels_shortcuts_move_the_app() {
    let mut s = at_result();
    let mut tx = rune::Tx::default();
    let enter = rune::KeyEvent {
        key: rune::Key::Enter,
        mods: rune::Mods::default(),
    };
    assert!(crate::run::on_key(&mut s, &enter, &mut tx));
    assert_eq!(s.screen, Screen::Battle, "Enter did not start a new battle");

    let mut s = at_result();
    let esc = rune::KeyEvent {
        key: rune::Key::Escape,
        mods: rune::Mods::default(),
    };
    assert!(crate::run::on_key(&mut s, &esc, &mut tx));
    assert_eq!(s.screen, Screen::Editor, "Escape did not close the card");
}

/// Click the centre of the element keyed `key`, then let one frame apply it.
fn click(rt: &mut Runtime<AppState>, key: &str) {
    // The screen enters on a 0.35 s scale transition, so its rects are only final once a
    // few frames have settled; hit-testing a half-scale button would miss it.
    for i in 0..30 {
        rt.frame(1.0 / 60.0 * f64::from(i + 1));
    }
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no {key} on the result screen"));
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

#[test]
fn new_battle_presses_into_a_fresh_battle_with_a_new_seed() {
    let seed = at_result().seed;
    let mut rt = Runtime::new(at_result(), view, SIZE, Env::default());
    rt.frame(0.0);
    click(&mut rt, "result-action-New battle");

    let s = &rt.state;
    assert_eq!(s.screen, Screen::Battle, "New battle stayed on the result");
    assert!(s.battle.is_some(), "New battle built no battle");
    assert_eq!(s.seed, seed + 1, "New battle reused the last seed");
    assert!(s.outcome.is_none(), "the old outcome outlived the rematch");
    assert!(s.report.is_none(), "the old report outlived the rematch");
}

#[test]
fn close_presses_back_to_the_editor_with_the_drawing_intact() {
    let strokes = at_result().editor.drawing.strokes.len();
    assert!(strokes > 0, "the fixture drew nothing");
    let mut rt = Runtime::new(at_result(), view, SIZE, Env::default());
    rt.frame(0.0);
    click(&mut rt, "result-action-Close");

    let s = &rt.state;
    assert_eq!(s.screen, Screen::Editor, "Close stayed on the result");
    assert!(s.battle.is_none(), "the finished battle was kept");
    assert_eq!(
        s.editor.drawing.strokes.len(),
        strokes,
        "Close lost the drawing"
    );
}

#[test]
fn both_actions_name_the_transitions_they_call() {
    let mut s = at_result();
    ResultAction::Rematch.apply(&mut s);
    assert_eq!(s.screen, Screen::Battle);

    let mut s = at_result();
    ResultAction::Edit.apply(&mut s);
    assert_eq!(s.screen, Screen::Editor);
}
