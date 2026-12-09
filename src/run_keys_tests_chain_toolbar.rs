//! The toolbar half of the chain: clear, eraser, mute, stats, the tab and the slot digits, on
//! every screen.

use super::screens::{all_screens, chord, only_on, shift};
use super::*;

/// `C` clears the drawing from every screen, and the round keeps its units: our clear is the
/// editor's ink, not the reference's live sim field.
#[test]
fn c_clears_from_every_screen() {
    for (where_, mut rt) in all_screens() {
        if rt.state.editor.drawing.strokes.is_empty() {
            draw_two_squads(&mut rt);
        }
        assert!(
            rt.state.editor.drawing.strokes.len() >= 2,
            "{where_}: no ink"
        );
        let before = snap(&rt);
        text(&mut rt, "c");
        only_on(where_, &before, &snap(&rt), &["strokes"]);
        assert_eq!(rt.state.editor.drawing.strokes.len(), 0, "{where_}");
    }
}

/// `E` toggles the eraser from every screen.
#[test]
fn e_toggles_the_eraser_from_every_screen() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "e");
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
    }
}

/// `M` mutes from every screen, with exactly one preference write per press.
#[test]
fn m_mutes_from_every_screen_with_one_write() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "m");
        only_on(where_, &before, &snap(&rt), &["muted", "prefs"]);
        assert!(rt.state.muted, "{where_}: M must mute");
        assert_eq!(
            rt.state.mute_pref.writes(),
            before.prefs + 1,
            "{where_}: one toggle, one write"
        );
    }
}

/// `Backquote` toggles the stats block from every screen.
#[test]
fn backquote_toggles_stats_from_every_screen() {
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "`");
        only_on(where_, &before, &snap(&rt), &["stats"]);
        assert!(
            rt.state.editor.debug_stats.open(),
            "{where_}: no stats block"
        );
        let open = snap(&rt);
        text(&mut rt, "`");
        only_on(where_, &open, &snap(&rt), &["stats"]);
        assert!(!rt.state.editor.debug_stats.open(), "{where_}: still open");
    }
}

/// `Tab` cycles the rows from every screen, and Shift walks them back. Opening a row also selects
/// that row's remembered chip, or its first, as `openTab` does (`1ba73cf.js`).
#[test]
fn tab_cycles_and_shift_tab_reverses_on_every_screen() {
    let rows = crate::ui::palette::TAB_LABELS.len();
    for (where_, mut rt) in all_screens() {
        let before = snap(&rt);
        text(&mut rt, "\t");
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

/// A digit selects that slot of the open row from every screen.
#[test]
fn digits_select_the_open_rows_slot_on_every_screen() {
    for (where_, mut rt) in all_screens() {
        let row = crate::ui::palette::brushes_for_tab(rt.state.editor.tab_index);
        assert!(
            row.len() >= 3,
            "{where_}: the open row has fewer than three chips"
        );
        let want = row[2].id.0 as usize;
        let before = snap(&rt);
        text(&mut rt, "3");
        only_on(where_, &before, &snap(&rt), &["selected"]);
        assert_eq!(
            rt.state.editor.selected_brush, want,
            "{where_}: 3 must pick chip 3"
        );
    }
}
