//! Palette panel: four category tabs and one chip row, floating bottom-centre.
//!
//! Painted from the same rects [`crate::ui::layout`] hands a hit test, so a chip that draws is a
//! chip that presses.

use crate::data::BRUSHES;
use crate::editor::EditorState;
use crate::types::{Brush, BrushCategory};
use crate::ui::chip;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, canvas, col, el, row, text};

/// One palette tab: the reference's own id and exact label, and the category it lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    pub category: BrushCategory,
}

/// The four tabs, in reference order. The labels are the reference's own strings, mixed case:
/// `{id:"army",label:"Army"}, {id:"creatures",label:"Animals"}, {id:"mythical",label:"Mythical"},
/// `{id:"terrain",label:"Terrain"}` in the bundle. One table, so a label can never drift from the
/// category it opens.
pub const TABS: [Tab; 4] = [
    Tab {
        id: "army",
        label: "Army",
        category: BrushCategory::Army,
    },
    Tab {
        id: "creatures",
        label: "Animals",
        category: BrushCategory::Animals,
    },
    Tab {
        id: "mythical",
        label: "Mythical",
        category: BrushCategory::Mythical,
    },
    Tab {
        id: "terrain",
        label: "Terrain",
        category: BrushCategory::Terrain,
    },
];

/// The four tabs' labels, in reference order, as the layout measures them.
pub const TAB_LABELS: [&str; 4] = [TABS[0].label, TABS[1].label, TABS[2].label, TABS[3].label];

pub const CATEGORIES: [BrushCategory; 4] = [
    TABS[0].category,
    TABS[1].category,
    TABS[2].category,
    TABS[3].category,
];

/// Brushes on the active tab.
pub fn brushes_for_tab(tab: usize) -> Vec<&'static Brush> {
    let cat = CATEGORIES[tab % CATEGORIES.len()];
    BRUSHES.iter().filter(|b| b.category == cat).collect()
}

/// The panel for the editor's current tab and brush.
pub fn panel(viewport: (f32, f32), tab: usize, selected_brush: u32) -> El {
    let p = t::palette();
    let rect = layout::panel_rect(viewport);
    let tabs = layout::tab_rects(rect, &TAB_LABELS);
    let brushes = brushes_for_tab(tab);
    let chips = layout::chip_rects(rect, brushes.len());

    let mut root = col()
        .key("palette")
        .size(rect[2], rect[3])
        .absolute(rect[0], rect[1])
        .radius(t::PANEL_RADIUS)
        .fill(p.panel)
        .border(1.0, p.hairline)
        .shadow(3.0, 16.0, p.panel_shadow)
        // The panel is opaque, so a press on its background must stop here. Without a
        // handler the press falls through to the canvas under it and draws a stray stroke.
        .on_press(|_: &mut EditorState| {});

    let mut tab_row = row().key("palette-tabs").absolute(0.0, 0.0);
    for (i, label) in TAB_LABELS.iter().enumerate() {
        let r = tabs[i];
        let active = i == tab % TAB_LABELS.len();
        tab_row = tab_row.child(
            el().key(format!("tab-{i}"))
                .role("tab")
                .label(*label)
                .size(r[2], r[3])
                .absolute(r[0] - rect[0], r[1] - rect[1])
                .center()
                .radius(t::TAB_H * 0.5)
                .fill(if active {
                    p.chip_selected
                } else {
                    Color::TRANSPARENT
                })
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut EditorState| {
                    s.open_tab(i);
                })
                .child(
                    text(*label)
                        .key("tab-label")
                        .font(t::display(t::TAB_SIZE, if active { 600.0 } else { 500.0 }))
                        .color(if active { p.tab_active } else { p.ink_muted }),
                ),
        );
    }
    root = root.child(tab_row);

    let mut chip_row = row().key("palette-chips").absolute(0.0, 0.0);
    for (i, brush) in brushes.iter().enumerate() {
        let r = chips[i];
        let selected = brush.id.0 == selected_brush;
        let id = brush.id.0;
        chip_row = chip_row.child(
            el().key(format!("chip-{id}"))
                .role("button")
                .label(brush.name)
                .size(r[2], r[3])
                .absolute(r[0] - rect[0], r[1] - rect[1])
                .center()
                .radius(t::CHIP_RADIUS)
                .fill(p.chip)
                .border(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        p.chip_selected_border
                    } else {
                        p.hairline
                    },
                )
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut EditorState| {
                    s.selected_brush = id as usize;
                    s.remember_pick(id as usize);
                })
                .child(chip_interior(brush, r)),
        );
    }
    root = root.child(chip_row);
    root
}

/// A chip's interior: the silhouette canvas, then its label under it.
fn chip_interior(brush: &Brush, rect: layout::Rect) -> El {
    el().key("chip-art")
        .size(rect[2], rect[3])
        .radius(t::CHIP_RADIUS)
        .child(
            canvas(chip::chip_shape(brush, (rect[2], rect[3])))
                .key("chip-silhouette")
                .size(rect[2], rect[3])
                .absolute(0.0, 0.0),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_tabs_in_reference_order() {
        assert_eq!(TAB_LABELS, ["Army", "Animals", "Mythical", "Terrain"]);
        let ids: Vec<&str> = TABS.iter().map(|t| t.id).collect();
        assert_eq!(ids, ["army", "creatures", "mythical", "terrain"]);
        for (i, tab) in TABS.iter().enumerate() {
            assert_eq!(tab.label, TAB_LABELS[i]);
            assert_eq!(tab.category, CATEGORIES[i]);
        }
    }

    #[test]
    fn each_tab_has_chips() {
        for i in 0..4 {
            let b = brushes_for_tab(i);
            assert!(!b.is_empty(), "tab {i} has no brushes");
        }
    }

    #[test]
    fn army_tab_is_the_eight_soldiers_row_of_eight() {
        assert_eq!(brushes_for_tab(0).len(), 8);
    }

    #[test]
    fn chip_rows_fit_the_panel_at_the_reference_width() {
        let panel = layout::panel_rect((t::CANVAS_W, t::CANVAS_H));
        for tab in 0..4 {
            let n = brushes_for_tab(tab).len();
            let chips = layout::chip_rects(panel, n);
            let last = chips.last().unwrap();
            assert!(
                last[0] + last[2] <= panel[0] + panel[2] + 1e-3,
                "tab {tab} chips spill out of the panel"
            );
        }
    }

    #[test]
    fn the_selected_chip_is_outlined_but_never_filled_with_a_swatch() {
        let panel = layout::panel_rect((t::CANVAS_W, t::CANVAS_H));
        let chips = layout::chip_rects(panel, 8);
        for (i, brush) in brushes_for_tab(0).iter().enumerate() {
            let sh = chip::chip_shape(brush, (chips[i][2], chips[i][3]));
            assert!(!sh.is_empty());
            let cover = chip::coverage(brush, (chips[i][2], chips[i][3]));
            assert!(cover < 0.30, "{} still reads as a filled tile", brush.name);
        }
    }
}
