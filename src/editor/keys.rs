//! Editor key handling: category, slot digits, erase mode, clear, teams, undo/redo.
//!
//! Bindings follow the reference's hint bar where it has one (Tab, C, Space, M) plus `E` for the
//! eraser toggle the reference's `#erase` button carries (`1ba73cf.js`, `title:"Erase (E)"`).
//! Undo/redo is app-side: the reference has no undo (report §1).
//!
//! | Key | Action |
//! |---|---|
//! | Tab | cycle category (reference) |
//! | 1–9 | pick the nth chip of the open tab (reference `selectSlot`) |
//! | E | toggle erase mode (reference `#erase`) |
//! | C, T | clear, team-battle toggle (reference) |
//! | U, R, Cmd-Z, Shift-Cmd-Z, Cmd-Y | undo, redo (app-side, no reference undo) |

use super::EditorState;
use rune::Key;

/// Keys the editor consumes. Returns whether the key was handled.
pub fn on_key(s: &mut EditorState, ev: &rune::KeyEvent, _tx: &mut rune::Tx) -> bool {
    match &ev.key {
        Key::Text(t) if t == "\t" => {
            s.cycle_category();
            true
        }
        // `1`–`9` pick a slot in the row on screen (`/^Digit[1-9]$/`, `1ba73cf.js`). The bare
        // text is matched, so the keypad digits select too; the reference reads the physical
        // `Digit*` code and leaves the keypad alone.
        Key::Text(t) if is_slot_digit(t) => {
            s.select_slot(t.as_bytes()[0] as usize - b'1' as usize);
            true
        }
        Key::Text(t) if t == "e" || t == "E" => {
            s.toggle_erase_mode();
            true
        }
        Key::Text(t) if t == "c" || t == "C" => {
            s.clear();
            true
        }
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

/// One character, `1` through `9`: a palette slot key and nothing else.
fn is_slot_digit(t: &str) -> bool {
    t.len() == 1 && matches!(t.as_bytes()[0], b'1'..=b'9')
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
