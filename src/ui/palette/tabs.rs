//! Palette tab row: the four categories, their labels, and the brushes each one lists.

use crate::data::BRUSHES;
use crate::editor::EditorState;
use crate::types::{Brush, BrushCategory};
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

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

/// The tab row across the top of the panel: one tab per category, the chosen one filled.
pub(super) fn tab_row(rect: layout::Rect, tab: usize) -> El {
    let p = t::palette();
    let tabs = layout::tab_rects(rect, &TAB_LABELS);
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
    tab_row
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
}
