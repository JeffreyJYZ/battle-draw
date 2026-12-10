//! The toolbar half of the chain, each key on the screen whose state it can change: the editor
//! owns the drawing and palette keys, the battle owns the stats block, and the card owns nothing
//! but its own two actions.

use super::screens::{all_screens, chord, only_on, shift, unchanged_on};
use super::*;

/// `C` clears the drawing on the editor and is refused behind a field or a card: hidden ink is
/// still the ink the next round is built from (`docs/reports/2026-12-10-battle-screen-audit.md`, F4).
#[test]
fn c_clears_the_drawing_only_where_it_is_visible() {
    for (where_, mut rt) in all_screens() {
        if rt.state.editor.drawing.strokes.is_empty() {
            draw_two_squads(&mut rt);
        }
        let ink = rt.state.editor.drawing.strokes.len();
        assert!(ink >= 2, "{where_}: no ink to protect");
        let before = snap(&rt);
        text(&mut rt, "c");
        if where_ == "editor" {
            only_on(where_, &before, &snap(&rt), &["strokes"]);
            assert_eq!(rt.state.editor.drawing.strokes.len(), 0, "{where_}");
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert_eq!(
                rt.state.editor.drawing.strokes.len(),
                ink,
                "{where_}: C must not empty ink the player cannot see"
            );
        }
    }
}

/// `E` arms the editor's eraser and is refused everywhere else: the battle's field accepts only
/// the secondary-button sweep, so an erase mode there would arm nothing and change nothing.
#[test]
fn e_toggles_the_eraser_only_on_the_editor() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "e");
        if where_ == "editor" {
            only_on(where_, &before, &snap(&rt), &["erase_mode", "erasing"]);
            assert!(
                rt.state.editor.erase_mode,
                "{where_}: E must arm the eraser"
            );
            let armed = snap(&rt);
            text(&mut rt, "e");
            only_on(where_, &armed, &snap(&rt), &["erase_mode", "erasing"]);
            assert!(
                !rt.state.editor.erase_mode,
                "{where_}: the second E disarms it"
            );
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert!(
                !rt.state.editor.erase_mode,
                "{where_}: E must not arm a hidden eraser"
            );
        }
    }
}

/// `M` mutes on the editor and on a live battle, one preference write per press. The card has
/// no speaker and no sound of its own, so it is gated there.
#[test]
fn m_mutes_on_the_screens_that_can_hear_it() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "m");
        if where_ == "result" {
            unchanged_on(where_, &before, &snap(&rt));
            assert_eq!(
                rt.state.mute_pref.writes(),
                before.prefs,
                "{where_}: a gated M must not write the preference"
            );
        } else {
            only_on(where_, &before, &snap(&rt), &["muted", "prefs"]);
            assert!(rt.state.muted, "{where_}: M must mute");
            assert_eq!(
                rt.state.mute_pref.writes(),
                before.prefs + 1,
                "{where_}: one toggle, one write"
            );
        }
    }
}

/// `Backquote` toggles the stats block on the battle, the only screen that draws it.
#[test]
fn backquote_toggles_stats_only_where_the_block_draws() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "`");
        if where_ == "held battle" || where_ == "running battle" {
            only_on(where_, &before, &snap(&rt), &["stats"]);
            assert!(
                rt.state.editor.debug_stats.open(),
                "{where_}: no stats block"
            );
            let open = snap(&rt);
            text(&mut rt, "`");
            only_on(where_, &open, &snap(&rt), &["stats"]);
            assert!(!rt.state.editor.debug_stats.open(), "{where_}: still open");
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert!(
                !rt.state.editor.debug_stats.open(),
                "{where_}: nothing draws the block on this screen"
            );
        }
    }
}

/// `Tab` cycles the palette rows on the editor, and Shift walks them back. Neither the battle nor
/// the card draws a palette, so the same key is refused there.
#[test]
fn tab_cycles_and_shift_tab_reverses_on_the_editor() {
    let rows = crate::ui::palette::TAB_LABELS.len();
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "\t");
        if where_ == "editor" {
            only_on(where_, &before, &snap(&rt), &["tab", "selected"]);
            assert_eq!(
                rt.state.editor.tab_index,
                (before.tab + 1) % rows,
                "{where_}: Tab must go forward"
            );
            assert!(
                on_open_row(&rt),
                "{where_}: the open row must hold the pick"
            );
            let forward = snap(&rt);
            chord(&mut rt, Key::Text("\t".into()), shift());
            only_on(where_, &forward, &snap(&rt), &["tab", "selected"]);
            assert_eq!(
                rt.state.editor.tab_index, before.tab,
                "{where_}: Shift+Tab must go back"
            );
            assert!(
                on_open_row(&rt),
                "{where_}: the pick must follow the row back"
            );
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert_eq!(
                rt.state.editor.tab_index, before.tab,
                "{where_}: Tab must not move a hidden palette"
            );
        }
    }
}

/// Whether the selected brush is one of the open row's chips.
fn on_open_row(rt: &Runtime<AppState>) -> bool {
    crate::ui::palette::brushes_for_tab(rt.state.editor.tab_index)
        .iter()
        .any(|b| b.id.0 as usize == rt.state.editor.selected_brush)
}

/// The host sends Tab as its own key, not as text, so the binding must read both.
#[test]
fn the_hosts_tab_key_cycles_the_rows() {
    let mut rt = editor();
    let before = snap(&rt);
    chord(&mut rt, Key::Tab, Mods::default());
    only_on("editor", &before, &snap(&rt), &["tab", "selected"]);
    assert_eq!(rt.state.editor.tab_index, 1, "the host's Tab must cycle");
    assert!(on_open_row(&rt));
}

/// A digit selects that slot of the open row on the editor, and is refused where no row is drawn.
#[test]
fn digits_select_the_open_rows_slot_on_the_editor() {
    for (where_, mut rt) in all_screens() {
        let row = crate::ui::palette::brushes_for_tab(rt.state.editor.tab_index);
        assert!(
            row.len() >= 3,
            "{where_}: the open row has fewer than three chips"
        );
        let want = row[2].id.0 as usize;
        let before = snap(&rt);
        text(&mut rt, "3");
        if where_ == "editor" {
            only_on(where_, &before, &snap(&rt), &["selected"]);
            assert_eq!(
                rt.state.editor.selected_brush, want,
                "{where_}: 3 must pick chip 3"
            );
        } else {
            unchanged_on(where_, &before, &snap(&rt));
            assert_eq!(
                rt.state.editor.selected_brush, before.selected,
                "{where_}: a digit must not change a hidden selection"
            );
        }
    }
}
