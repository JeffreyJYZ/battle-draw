//! Editor chrome hit tests and the conditional Start pill, split from `chrome.rs` for the
//! 200-line cap.

use crate::editor::EditorState;
use crate::ui::{hit, layout, palette, theme as t};

const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

/// The chip rects the panel paints for `tab`.
fn chip_rects(tab: usize) -> Vec<layout::Rect> {
    let n = palette::brushes_for_tab(tab).len();
    layout::chip_rects(layout::panel_rect(V), n)
}

/// The tab rects the panel paints.
fn tab_rects() -> Vec<layout::Rect> {
    layout::tab_rects(layout::panel_rect(V), &palette::TAB_LABELS)
}

#[test]
fn every_chip_hit_lands_on_its_own_index() {
    for tab in 0..4 {
        let rects = chip_rects(tab);
        for (i, r) in rects.iter().enumerate() {
            let (x, y) = layout::center(*r);
            assert_eq!(hit::hit_chip(&rects, x, y), Some(i), "tab {tab} chip {i}");
        }
    }
}

#[test]
fn tab_hit_lands_on_its_own_index() {
    let rects = tab_rects();
    for (i, r) in rects.iter().enumerate() {
        let (x, y) = layout::center(*r);
        assert_eq!(hit::hit_tab(&rects, x, y), Some(i));
    }
}

#[test]
fn a_press_outside_the_panel_hits_nothing() {
    let rects = chip_rects(0);
    assert_eq!(hit::hit_chip(&rects, 8.0, 8.0), None);
    let tabs = tab_rects();
    assert_eq!(hit::hit_tab(&tabs, 8.0, 8.0), None);
}

#[test]
fn the_unit_pill_is_conditional_on_the_spawn_rule() {
    let mut s = EditorState::new();
    assert!(!s.has_units(), "an empty drawing must show no pill");
    s.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    assert!(s.has_units(), "a real stroke must show the pill");
}

#[test]
fn a_click_too_small_to_spawn_shows_no_pill() {
    // One point under the brush radius: the sim floors this to zero units.
    let mut s = EditorState::new();
    s.drawing.strokes.push(crate::types::Stroke {
        points: vec![crate::types::Vec2 { x: 100.0, y: 400.0 }],
        width: 1.0,
        brush: 0,
    });
    assert_eq!(s.unit_count(), 0);
    assert!(!s.has_units());
}

#[test]
fn the_editor_offers_start_once_there_is_something_to_fight() {
    use crate::ui::dump::{dump, row_with_key};
    let s = EditorState::new();
    let rows = dump(s, V);
    assert!(
        row_with_key(&rows, "start").is_none(),
        "empty drawing must not offer Start"
    );

    let mut s = EditorState::new();
    s.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    let rows = dump(s, V);
    let start_row = row_with_key(&rows, "start").expect("a drawn army must offer Start");
    let [sx, sy, sw, sh] = crate::ui::dump::rect_of(start_row);
    let panel = layout::panel_rect(V);
    // The pill's bottom edge must clear the palette panel's top edge, shadow included.
    assert!(
        sy + sh + 4.0 <= panel[1],
        "start pill overlaps the palette panel: start bottom {} panel top {}",
        sy + sh,
        panel[1]
    );
    let _ = (sx, sw);
}
