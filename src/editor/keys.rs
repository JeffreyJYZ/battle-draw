//! Editor key handling: the bindings that actually reach this handler.
//!
//! `run_keys::chain` takes the reference's Tab, 1-9, C, E and Period first and returns, so this
//! handler owns only the app-side keys: `T` (teams), `U`/`R` and the Command chords (undo/redo)
//! (`docs/reports/2026-12-16-ui-input-audit.md`). The four duplicate Tab/digit/E/C arms were
//! removed on 2026-12-16; no reference binding was dropped, since the chain still takes them.

use super::EditorState;
use rune::Key;

/// Keys the editor consumes after the chain has passed them on. Returns whether it was handled.
pub fn on_key(s: &mut EditorState, ev: &rune::KeyEvent, _tx: &mut rune::Tx) -> bool {
    match &ev.key {
        Key::Text(t) if t == "t" || t == "T" => {
            s.team_battle = !s.team_battle;
            true
        }
        Key::Text(t) if t == "u" || t == "U" => s.undo(),
        Key::Text(t) if t == "r" || t == "R" => s.redo(),
        Key::Command(c) if *c == 'z' => {
            if ev.mods.shift {
                s.redo()
            } else {
                s.undo()
            }
        }
        Key::Command(c) if *c == 'y' => s.redo(),
        _ => false,
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
