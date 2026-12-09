//! Per-tab brush memory: each tab remembers the brush last picked in it
//! (`1ba73cf.js` `lastPicked`, read by `openTab`).

use super::EditorState;
use crate::ui::palette;

#[test]
fn first_visit_to_a_tab_selects_its_first_chip() {
    let mut e = EditorState::new();
    for tab in 0..4 {
        let mut e = EditorState::new();
        e.open_tab(tab);
        let first = palette::brushes_for_tab(tab)[0].id.0 as usize;
        assert_eq!(e.selected_brush, first, "tab {tab}");
        assert_eq!(e.tab_index, tab);
    }
}

#[test]
fn picking_in_one_tab_survives_a_switch_away_and_back() {
    let mut e = EditorState::new();
    // Army: pick the third chip.
    let army = palette::brushes_for_tab(0)[2].id.0 as usize;
    e.select_slot(2);
    assert_eq!(e.selected_brush, army);

    // Terrain: open, pick its second chip.
    e.open_tab(3);
    let terrain = palette::brushes_for_tab(3)[1].id.0 as usize;
    e.select_slot(1);
    assert_eq!(e.selected_brush, terrain);

    // Back to Army: the archer (third chip) is still selected.
    e.open_tab(0);
    assert_eq!(e.selected_brush, army, "Army forgot its brush");

    // And Terrain remembers too.
    e.open_tab(3);
    assert_eq!(e.selected_brush, terrain, "Terrain forgot its brush");
}

#[test]
fn a_digit_pick_is_remembered_for_its_tab() {
    let mut e = EditorState::new();
    e.open_tab(1); // Animals
    let before = e.selected_brush;
    // pick chip 3 (digit "3")
    e.select_slot(2);
    let picked = e.selected_brush;
    assert_ne!(picked, before);
    // leave and come back
    e.open_tab(0);
    e.open_tab(1);
    assert_eq!(e.selected_brush, picked);
}

#[test]
fn cycling_tabs_all_the_way_round_restores_each_brush() {
    let mut e = EditorState::new();
    let army = palette::brushes_for_tab(0)[2].id.0 as usize;
    e.select_slot(2);
    assert_eq!(e.selected_brush, army);

    e.cycle_category(); // Animals
    let animals = palette::brushes_for_tab(1)[1].id.0 as usize;
    e.select_slot(1);
    assert_eq!(e.selected_brush, animals);

    e.cycle_category(); // Mythical
    e.cycle_category(); // Terrain
    e.cycle_category(); // Army again
    assert_eq!(e.tab_index, 0);
    assert_eq!(
        e.selected_brush, army,
        "Army lost its brush after a full cycle"
    );

    // Terrain still remembered after the round trip.
    e.open_tab(3);
    // Terrain was never picked, so it falls back to its first chip.
    let terrain_first = palette::brushes_for_tab(3)[0].id.0 as usize;
    assert_eq!(e.selected_brush, terrain_first);
}

#[test]
fn remember_pick_updates_the_open_tab_only() {
    let mut e = EditorState::new();
    e.open_tab(2);
    let brush = palette::brushes_for_tab(2)[0].id.0 as usize;
    e.remember_pick(brush);
    assert_eq!(e.last_picked[2], Some(brush));
    assert_eq!(e.last_picked[0], None);
}
