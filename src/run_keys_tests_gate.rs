//! The destructive and leaking keys the audit found behind a screen the player cannot see
//! (`docs/reports/2026-12-10-battle-screen-audit.md`, F2/F4). Each case is driven through the
//! real key handler and a frame, never by calling a state method, so the screen gate itself is
//! what is under test.

use super::*;
use crate::dev::e2e_support::has;

/// `C` during a battle is refused, so the round rebuilt after it still fields units and ends.
///
/// Before the gate this emptied `editor.drawing` with nothing visible, and the next battle was
/// built from no ink: both sides fielded nothing and `check_win` needs a side to have fielded
/// (`src/sim/battle_watch.rs:44`), so the round never reached a result.
#[test]
fn c_during_a_battle_leaves_a_round_that_can_end() {
    let mut rt = running_battle();
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "the battle is built from two strokes"
    );
    text(&mut rt, "c");
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "C must not empty the ink behind the field"
    );

    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.screen, Screen::Editor);
    // 2026-12-16: teams, and release the hold, because only a team round can end.
    text(&mut rt, "t");
    rt.frame(DT);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.screen, Screen::Battle);
    press(&mut rt, Key::Enter);
    finish(&mut rt);
    assert_eq!(
        rt.state.screen,
        Screen::Result,
        "the round must reach a card"
    );
}

/// The same on the result card: `C` there must not empty the drawing `R` rebuilds from.
#[test]
fn c_on_the_result_card_leaves_a_round_that_can_end() {
    let mut rt = result();
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "the result must still carry the drawing behind it"
    );
    let seed = rt.state.seed;
    text(&mut rt, "c");
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "C must not empty the ink behind the card"
    );

    text(&mut rt, "r");
    assert_eq!(rt.state.screen, Screen::Battle);
    assert_eq!(rt.state.seed, seed + 1, "one rematch, one battle");
    // 2026-12-16: the rematch is team mode and comes up held; release it.
    press(&mut rt, Key::Enter);
    finish(&mut rt);
    assert_eq!(
        rt.state.screen,
        Screen::Result,
        "the round must reach a card"
    );
}

/// A paused battle leaves its pause behind when the player does: `back_to_editor` clears it, so
/// the editor draws no `PAUSED` pill over a surface that still draws and erases.
#[test]
fn a_paused_battle_does_not_leak_the_pill_onto_the_editor() {
    let mut rt = running_battle();
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.paused, "Space must pause the round");
    assert!(has(&rt, "paused"), "the battle must show its own pill");

    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.screen, Screen::Editor);
    assert!(
        !rt.state.paused,
        "the pause belongs to the round, not the editor"
    );
    assert!(
        !has(&rt, "paused"),
        "the editor must draw no PAUSED pill after leaving a paused battle"
    );
}
