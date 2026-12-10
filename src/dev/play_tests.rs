//! The `--demo-play` journey as a gate: the same sequence the demo runs, driven
//! headless, with every screen and every click proven.

use super::e2e_support;
use super::play;
use crate::app::AppState;
use crate::types::Screen;

#[test]
fn the_play_demo_reaches_every_screen_through_real_events() {
    let mut rt = e2e_support::app(AppState::headless());
    let p = play::play(&mut rt);

    // Each screen was stepped and asserted inside `play`; this pins the sequence.
    assert_eq!(
        p.screens,
        [
            Screen::Editor,
            Screen::Battle,
            Screen::Result,
            Screen::Battle,
            Screen::Result,
            Screen::Editor,
        ],
        "the journey must pass every screen and end on the editor"
    );
    assert_eq!(
        rt.state.screen,
        Screen::Editor,
        "the journey must end back on the editor"
    );
    assert!(
        rt.panic_report().is_none(),
        "the app panicked: {:?}",
        rt.panic_report()
    );

    // The clicks landed on the elements they aimed at, not merely somewhere.
    assert_eq!(
        p.selected_after_chip, p.chip_clicked as usize,
        "the chip click selected another brush"
    );
    assert!(p.team_after_toggle, "the toggle click did not switch mode");
    assert!(
        p.kept_by_team,
        "team mode must keep the drawing, not wipe it"
    );
    assert!(
        p.cleared_by_clear,
        "the clear button did not empty the field"
    );
    assert!(p.closed_to_editor, "Close did not return to the editor");

    // The battle and result screens really drew, and the battles really ran.
    assert!(p.battle_drew, "the battle screen did not draw");
    assert!(p.result_drew, "the result screen did not draw");
    assert!(p.battle_frames > 0, "the first battle drove no frames");
    assert!(p.rematch_frames > 0, "the rematch drove no frames");

    let names: Vec<&str> = p.stages.iter().map(|s| s.name).collect();
    for want in [
        "editor",
        "drag-squad",
        "click-chip",
        "click-chip-again",
        "click-team-toggle",
        "click-clear",
        "draw-two-squads",
        "enter-battle",
        "battle",
        "result-new-battle",
        "rematch",
        "result-close",
    ] {
        assert!(names.contains(&want), "missing stage {want}: {names:?}");
    }
    assert!(p.frames() > 0, "the journey drove no frames");
}
