//! Fixtures for the held team round and the result card.
//!
//! Split from the input-matrix hub on 2026-12-16 so the hub stays under the
//! repository's 200-line cap. The 2026-12-16 attribution travels with the
//! helpers: only a team round reaches a result (`c3e6031.pretty.js:10446`), so
//! the result fixture starts from the held team round and releases it with
//! Enter. The hub re-exports both helpers to the key-gate suites.

use super::*;

/// Team mode through its own key, the drawing redone, then Enter: a held round.
pub fn held_battle() -> Runtime<AppState> {
    let mut rt = editor();
    draw_two_squads(&mut rt);
    text(&mut rt, "t");
    rt.frame(DT);
    // Team mode keeps the drawing (`c3e6031.pretty.js:10410-10414` clears the sim, not the
    // strokes), so empty the field with its own key before drawing the team squads.
    text(&mut rt, "c");
    rt.frame(DT);
    draw_two_squads(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.screen, Screen::Battle);
    assert!(
        !rt.state.battle.as_ref().unwrap().started,
        "a team round is held"
    );
    rt
}

/// Through every screen to the result card, with the outcome and the tally built.
/// 2026-12-16: only a team round reaches a result (`c3e6031.pretty.js:10446`),
/// so start from the held team fixture and release it with Enter.
pub fn result() -> Runtime<AppState> {
    let mut rt = held_battle();
    press(&mut rt, Key::Enter);
    finish(&mut rt);
    rt
}
