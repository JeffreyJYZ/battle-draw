//! Rendered view-tree dumps: the structure the brief names, read from a real frame.

use super::dump::{chips_of, dump, keys_of, rect_of, row_with_key};
use super::theme as t;
use crate::app::AppState;

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

#[test]
fn top_bar_has_title_and_four_buttons() {
    let rows = dump(AppState::new(), SIZE);
    assert!(row_with_key(&rows, "title").is_some());
    for name in ["erase", "clear", "bars", "sound"] {
        assert!(
            row_with_key(&rows, &format!("icon-{name}")).is_some(),
            "missing icon-{name}:\n{rows:#?}"
        );
    }
    let icons = keys_of(&rows)
        .into_iter()
        .filter(|k| k.starts_with("icon-") && k != "icon-glyph")
        .count();
    assert_eq!(icons, t::ICON_BTN_COUNT);
}

#[test]
fn title_text_is_centred_on_the_drawing_area() {
    let rows = dump(AppState::new(), SIZE);
    let content = crate::ui::layout::content_rect(SIZE);
    let [x, _, w, _] = rect_of(row_with_key(&rows, "title-text").unwrap());
    let left = x - content[0];
    let right = (content[0] + content[2]) - (x + w);
    assert!(
        (left - right).abs() <= 1.0,
        "left {left} right {right} in content {content:?}"
    );
}

#[test]
fn the_last_icon_ends_flush_with_the_drawing_area() {
    let rows = dump(AppState::new(), SIZE);
    let content = crate::ui::layout::content_rect(SIZE);
    let [x, _, w, _] = rect_of(row_with_key(&rows, "icon-sound").unwrap());
    assert!(
        ((content[0] + content[2]) - (x + w)).abs() <= 1.0,
        "icon ends at {} but the drawing area ends at {}",
        x + w,
        content[0] + content[2]
    );
}

#[test]
fn palette_renders_four_tabs_and_the_army_chip_row() {
    let rows = dump(AppState::new(), SIZE);
    assert!(row_with_key(&rows, "palette").is_some(), "{rows:#?}");
    for i in 0..4 {
        assert!(
            row_with_key(&rows, &format!("tab-{i}")).is_some(),
            "missing tab-{i}"
        );
    }
    let chips = chips_of(&rows).len();
    assert_eq!(chips, 8, "Army row draws eight chips:\n{rows:#?}");
}

#[test]
fn the_four_tab_labels_are_the_reference_strings_exactly() {
    let rows = dump(AppState::new(), SIZE);
    let labels: Vec<&str> = rows
        .iter()
        .filter(|r| r.trim_start().starts_with("tab-label "))
        .map(|r| super::dump::text_of(r))
        .collect();
    assert_eq!(
        labels,
        ["Army", "Animals", "Mythical", "Terrain"],
        "the drawn tab labels drifted from the reference:\n{rows:#?}"
    );
}

#[test]
fn palette_is_406_by_83_and_flush_with_the_content_bottom() {
    let rows = dump(AppState::new(), SIZE);
    let content = crate::ui::layout::content_rect(SIZE);
    let [x, y, w, h] = rect_of(row_with_key(&rows, "palette").unwrap());
    assert!((w - 406.0).abs() <= 0.5, "panel width {w}");
    assert!((h - 83.0).abs() <= 0.5, "panel height {h}");
    assert!(
        ((y + h) - (content[1] + content[3])).abs() <= 1.0,
        "panel bottom {} vs content bottom {}",
        y + h,
        content[1] + content[3]
    );
    let left = x - content[0];
    let right = (content[0] + content[2]) - (x + w);
    assert!(
        (left - right).abs() <= 1.0,
        "panel not centred: {left} {right}"
    );
}

#[test]
fn chips_sit_inside_the_panel() {
    let rows = dump(AppState::new(), SIZE);
    let [px, py, pw, ph] = rect_of(row_with_key(&rows, "palette").unwrap());
    for i in 0..8u32 {
        let [x, y, w, h] = rect_of(row_with_key(&rows, &format!("chip-{i}")).unwrap());
        assert!(
            x >= px - 0.5 && x + w <= px + pw + 0.5,
            "chip {i} outside x"
        );
        assert!(
            y >= py - 0.5 && y + h <= py + ph + 0.5,
            "chip {i} outside y"
        );
    }
}

#[test]
fn chips_are_42_by_38_on_a_50_pitch() {
    let rows = dump(AppState::new(), SIZE);
    let rects: Vec<[f32; 4]> = (0..8u32)
        .map(|i| rect_of(row_with_key(&rows, &format!("chip-{i}")).unwrap()))
        .collect();
    for r in &rects {
        assert!((r[2] - 42.0).abs() <= 0.5, "chip width {}", r[2]);
        assert!((r[3] - 38.0).abs() <= 0.5, "chip height {}", r[3]);
    }
    for w in rects.windows(2) {
        assert!(
            (w[1][0] - w[0][0] - 50.0).abs() <= 0.5,
            "pitch {}",
            w[1][0] - w[0][0]
        );
    }
}

#[test]
fn both_pills_sit_at_their_reference_bottom_edges() {
    // The reference shows the unit pill when units exist, so draw one.
    let rows = dump(super::dump::app_with_units(), SIZE);
    let content = crate::ui::layout::content_rect(SIZE);
    let content_bottom = content[1] + content[3];
    for key in ["counts", "team-toggle"] {
        let [x, y, w, h] = rect_of(row_with_key(&rows, key).unwrap());
        assert!(w > 0.0, "{key} has no width");
        assert!(
            x >= content[0] - 1.0,
            "{key} starts left of the drawing area"
        );
        // The counts panel is `position:fixed` at `bottom:14px` in the reference
        // (`#counts`, `1ba73cf.js`), so it is measured from the window; the team toggle
        // sits flush on the drawing area's bottom line.
        let expected = if key == "counts" {
            SIZE.1 - crate::battle::hud::PANEL_INSET
        } else {
            content_bottom
        };
        assert!(
            (y + h - expected).abs() <= 0.5,
            "{key} bottom {} vs {expected}",
            y + h
        );
    }
    let [tx, _, tw, _] = rect_of(row_with_key(&rows, "team-toggle").unwrap());
    assert!((tw - 121.0).abs() <= 1.0, "toggle width {tw}");
    assert!(
        ((content[0] + content[2]) - (tx + tw)).abs() <= 1.0,
        "toggle is not flush with the content right edge"
    );
}

/// Prints the whole tree when `DUMP_TREE=1`, so a human can read the structure without a
/// window; asserts the tree is never empty.
#[test]
fn tree_dump_is_available_on_demand() {
    let rows = dump(AppState::new(), SIZE);
    assert!(!rows.is_empty());
    if std::env::var("DUMP_TREE").as_deref() == Ok("1") {
        for row in &rows {
            eprintln!("{row}");
        }
    }
}

#[test]
fn the_hint_bar_is_drawn_with_the_reference_text() {
    let rows = dump(AppState::new(), SIZE);
    let hint = row_with_key(&rows, "hint").expect("no hint line drawn");
    assert!(
        hint.contains("Drag to draw") && hint.contains("C to clear"),
        "hint text is wrong: {hint}"
    );
    let [_, y, _, _] = rect_of(hint);
    assert!((y - t::HINT_Y).abs() <= 1.0, "hint sits at {y}, not 46");
}

#[test]
fn no_saved_drawings_panel_or_menu_button_exists() {
    let rows = dump(AppState::new(), SIZE);
    for gone in ["library", "icon-menu", "library-save", "library-close"] {
        assert!(
            row_with_key(&rows, gone).is_none(),
            "invented {gone} is still drawn:\n{rows:#?}"
        );
    }
}
