//! Editor key handling: category, erase mode, clear, teams, undo/redo.
//!
//! Bindings follow the reference's hint bar where it has one (Tab, C, Space, M) plus `E` for the
//! eraser toggle the reference's `#erase` button carries (`1ba73cf.js`, `title:"Erase (E)"`).
//! Undo/redo is app-side: the reference has no undo (report §1).
//!
//! | Key | Action |
//! |---|---|
//! | Tab | cycle category (reference) |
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

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Key, KeyEvent, Mods};

    fn key(text: &str) -> KeyEvent {
        KeyEvent {
            key: Key::Text(text.to_string()),
            mods: Mods::default(),
        }
    }

    fn cmd(c: char, shift: bool) -> KeyEvent {
        KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                shift,
                ..Mods::default()
            },
        }
    }

    fn press(s: &mut EditorState, text: &str) -> bool {
        let ev = key(text);
        let mut tx = rune::Tx::default();
        on_key(s, &ev, &mut tx)
    }

    fn press_ev(s: &mut EditorState, ev: &KeyEvent) -> bool {
        let mut tx = rune::Tx::default();
        on_key(s, ev, &mut tx)
    }

    #[test]
    fn tab_cycles_the_category() {
        let mut s = EditorState::new();
        press(&mut s, "\t");
        assert_eq!(s.tab_index, 1);
    }

    #[test]
    fn e_toggles_erase_mode_both_ways() {
        let mut s = EditorState::new();
        assert!(!s.erase_mode);
        assert!(press(&mut s, "e"), "E must be handled");
        assert!(s.erase_mode);
        assert!(s.shows_erase_ring(), "erase mode must tint the ring");
        press(&mut s, "e");
        assert!(!s.erase_mode, "a second E must toggle it off");
        assert!(!s.shows_erase_ring());
    }

    #[test]
    fn t_toggles_team_battle() {
        let mut s = EditorState::new();
        press(&mut s, "t");
        assert!(s.team_battle);
        press(&mut s, "t");
        assert!(!s.team_battle);
    }

    #[test]
    fn the_removed_bindings_fall_through() {
        let mut s = EditorState::new();
        for gone in ["[", "]", "s", "S", "o", "O", "l", "L"] {
            assert!(!press(&mut s, gone), "{gone} must no longer be bound");
        }
    }

    #[test]
    fn unbound_keys_fall_through() {
        let mut s = EditorState::new();
        let ev = key("q");
        let mut tx = rune::Tx::default();
        assert!(!on_key(&mut s, &ev, &mut tx));
    }

    #[test]
    fn u_undoes_and_r_redoes() {
        let mut s = EditorState::new();
        s.plan_push(crate::types::Stroke {
            points: vec![crate::types::Vec2 { x: 1.0, y: 1.0 }],
            width: 4.0,
            brush: 0,
        });
        assert!(press(&mut s, "u"));
        assert!(s.drawing.strokes.is_empty(), "u must undo");
        assert!(press(&mut s, "r"));
        assert_eq!(s.drawing.strokes.len(), 1, "r must redo");
    }

    #[test]
    fn command_z_undoes_and_shift_command_z_redoes() {
        let mut s = EditorState::new();
        s.plan_push(crate::types::Stroke {
            points: vec![crate::types::Vec2 { x: 1.0, y: 1.0 }],
            width: 4.0,
            brush: 0,
        });
        assert!(press_ev(&mut s, &cmd('z', false)));
        assert!(s.drawing.strokes.is_empty());
        assert!(press_ev(&mut s, &cmd('z', true)));
        assert_eq!(s.drawing.strokes.len(), 1);
    }
}
