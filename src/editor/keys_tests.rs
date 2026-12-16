//! Editor bindings after the 2026-12-16 dead-arm removal: `editor::on_key` keeps only the
//! app-side T/U/R and Command chords; the reference's Tab, digits, E and C are live through
//! `run_keys::chain`, which takes them first. The tests below drive whichever path owns each key.

use super::*;
use crate::data::BRUSHES;
use rune::{Key, KeyEvent, Mods, Tx};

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

/// The direct handler, for keys that actually belong to it.
fn press(s: &mut EditorState, text: &str) -> bool {
    let ev = key(text);
    let mut tx = Tx::default();
    on_key(s, &ev, &mut tx)
}

fn press_ev(s: &mut EditorState, ev: &KeyEvent) -> bool {
    let mut tx = Tx::default();
    on_key(s, ev, &mut tx)
}

/// The real router, for keys the reference's chain claims before `editor::on_key` is reached.
fn press_live(s: &mut EditorState, text: &str) -> bool {
    let ev = key(text);
    let mut tx = Tx::default();
    crate::run::on_key(s, &ev, &mut tx)
}

#[test]
fn tab_cycles_the_category() {
    let mut s = EditorState::new();
    press_live(&mut s, "\t");
    assert_eq!(s.tab_index, 1);
}

#[test]
fn e_toggles_erase_mode_both_ways() {
    let mut s = EditorState::new();
    assert!(!s.erase_mode);
    assert!(press_live(&mut s, "e"), "E must be handled");
    assert!(s.erase_mode);
    assert!(s.shows_erase_ring(), "erase mode must tint the ring");
    press_live(&mut s, "e");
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
    let mut tx = Tx::default();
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

#[test]
fn a_digit_picks_that_slot_of_the_open_tab() {
    let mut s = EditorState::new();
    let row = crate::ui::palette::brushes_for_tab(s.tab_index);
    assert!(row.len() >= 3, "the first tab needs three chips to index");
    for (slot, brush) in row.iter().enumerate() {
        let digit = (b'1' + slot as u8) as char;
        assert!(
            press_live(&mut s, &digit.to_string()),
            "{digit} must be handled"
        );
        assert_eq!(
            s.selected_brush, brush.id.0 as usize,
            "{digit} must pick slot {slot} of the open tab"
        );
        assert_eq!(s.brush_name(), brush.name);
    }
}

#[test]
fn the_slot_is_counted_inside_the_tab_not_in_the_catalogue() {
    let mut s = EditorState::new();
    press_live(&mut s, "\t"); // Animals
    let row = crate::ui::palette::brushes_for_tab(s.tab_index);
    press_live(&mut s, "1");
    assert_eq!(s.selected_brush, row[0].id.0 as usize);
    assert!(
        s.selected_brush > 0,
        "slot 1 of a later tab is not brush 0 of the catalogue"
    );
    assert_eq!(s.tab_for_selected(), s.tab_index, "the tab must not move");
    assert_eq!(BRUSHES[s.selected_brush].name, row[0].name);
}

#[test]
fn a_slot_the_row_does_not_have_selects_nothing() {
    let mut s = EditorState::new();
    let was = s.selected_brush;
    let row = crate::ui::palette::brushes_for_tab(s.tab_index);
    let too_far = (b'1' + row.len() as u8) as char;
    assert!(
        press_live(&mut s, &too_far.to_string()),
        "the key is still consumed"
    );
    assert_eq!(s.selected_brush, was, "no such chip, so nothing changed");
}

#[test]
fn zero_is_not_a_slot_key() {
    let mut s = EditorState::new();
    assert!(
        !press_live(&mut s, "0"),
        "the reference matches only Digit1-9"
    );
}
