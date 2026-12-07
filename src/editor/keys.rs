//! Editor key handling: brush size, erase, clear, undo, tabs, and the saved-drawing panel.
//!
//! Bindings follow the reference's hint bar where it has one (Tab, C, Space, M) and add the
//! saved-drawing keys the reference lacks, because it has no save/load at all (report §1).
//! Undo/redo is app-side: the reference has no undo (report, Unknowns).
//!
//! | Key | Action |
//! |---|---|
//! | Tab, `]`, `[` | cycle category, cycle brush, shrink brush (reference) |
//! | C, T | clear, team-battle toggle (reference) |
//! | U, R, Cmd-Z, Shift-Cmd-Z, Cmd-Y | undo, redo (app-side, no reference undo) |
//! | S, Cmd-S | save to a new slot (app-side) |
//! | O, L | open or close the saved-drawings picker (app-side) |
//! | Up, Down, Enter, Delete, Escape | inside the picker: select, load, delete, close |

use super::EditorState;
use crate::ui::theme;
use rune::Key;

/// Keys the editor consumes. Returns whether the key was handled.
pub fn on_key(s: &mut EditorState, ev: &rune::KeyEvent, _tx: &mut rune::Tx) -> bool {
    // The picker takes the arrow keys, Enter and Delete while it is open.
    if s.library.open && picker_key(s, ev) {
        return true;
    }
    match &ev.key {
        Key::Text(t) if t == "\t" => {
            s.cycle_category();
            true
        }
        Key::Text(t) if t == "]" => {
            s.cycle_brush();
            s.show_selected_brush();
            true
        }
        Key::Text(t) if t == "[" => {
            s.brush_size = (s.brush_size - theme::BRUSH_SCROLL_STEP)
                .clamp(theme::MIN_BRUSH_SIZE, theme::MAX_BRUSH_SIZE);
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
        Key::Text(t) if t == "s" || t == "S" => {
            s.save(false);
            true
        }
        Key::Text(t) if t == "o" || t == "O" || t == "l" || t == "L" => {
            s.toggle_library();
            true
        }
        Key::Command(c) if *c == 'z' => {
            if ev.mods.shift {
                s.redo()
            } else {
                s.undo()
            }
        }
        Key::Command(c) if *c == 'y' => s.redo(),
        Key::Command(c) if *c == 's' => {
            s.save(false);
            true
        }
        _ => false,
    }
}

/// Keys the open saved-drawings picker takes: move, load, delete, close.
fn picker_key(s: &mut EditorState, ev: &rune::KeyEvent) -> bool {
    match &ev.key {
        Key::Up => {
            s.library.move_sel(-1);
            true
        }
        Key::Down => {
            s.library.move_sel(1);
            true
        }
        Key::Enter => {
            s.load_selected();
            true
        }
        Key::Delete | Key::Backspace => {
            s.delete_selected();
            true
        }
        Key::Escape => {
            s.library.open = false;
            true
        }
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
    fn bracket_shrinks_then_floors_the_brush() {
        let mut s = EditorState::new();
        s.brush_size = theme::MIN_BRUSH_SIZE;
        press(&mut s, "[");
        assert_eq!(s.brush_size, theme::MIN_BRUSH_SIZE);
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
    fn s_saves_and_o_opens_the_picker() {
        let mut s = EditorState::new();
        s.library.base =
            Some(std::env::temp_dir().join(format!("battle-draw-keys-{}", std::process::id())));
        assert!(press(&mut s, "s"), "s must be handled");
        assert!(press(&mut s, "o"), "o must be handled");
        assert!(s.library.open);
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

    #[test]
    fn the_picker_arrow_keys_move_and_escape_closes() {
        let mut s = EditorState::new();
        s.library.base =
            Some(std::env::temp_dir().join(format!("battle-draw-picker-{}", std::process::id())));
        s.library.names = vec!["a".into(), "b".into()];
        s.library.open = true;
        s.library.sel = Some(0);
        let down = KeyEvent {
            key: Key::Down,
            mods: Mods::default(),
        };
        assert!(press_ev(&mut s, &down));
        assert_eq!(s.library.sel, Some(1));
        let esc = KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        };
        assert!(press_ev(&mut s, &esc));
        assert!(!s.library.open);
    }
}
