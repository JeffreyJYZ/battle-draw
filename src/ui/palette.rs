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
use rune::{Color, Cursor, El, LineCap, Shape, canvas, col, el, row, text};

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
pub fn panel(
    viewport: (f32, f32),
    tab: usize,
    selected_brush: u32,
    hovered_brush: Option<u32>,
    can_undo: bool,
    can_redo: bool,
    pos: Option<(f32, f32)>,
) -> El {
    let p = t::palette();
    let rect = match pos {
        Some(p) => layout::panel_rect_at(layout::clamp_panel_pos(viewport, p)),
        None => layout::panel_rect(viewport),
    };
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
        .on_press(|_: &mut EditorState| {})
        // Dragging the panel's padding (or any non-chip, non-tab surface) moves it. Chips and
        // tabs carry their own `on_drag` (a no-op) so a press that starts on them never moves
        // the panel: a chip drag still selects the chip.
        .on_drag(on_palette_drag);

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
    root = root
        .child(history_button(rect, false, can_undo))
        .child(history_button(rect, true, can_redo));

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
                .on_hover_change(move |s: &mut EditorState, inside, tx| {
                    if inside {
                        s.hovered_chip = Some(id);
                    } else if s.hovered_chip == Some(id) {
                        s.hovered_chip = None;
                    }
                    tx.request_urgent_frame();
                })
                .on_press(move |s: &mut EditorState| {
                    s.selected_brush = id as usize;
                    s.remember_pick(id as usize);
                })
                // A chip owns its own (empty) drag so a press that starts on it never
                // propagates to the panel's move handler: the chip still selects.
                .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
                .child(chip_interior(brush, r)),
        );
    }
    root = root.child(chip_row);

    // Hover tooltip: chip name, plus the digit that selects its slot when it is 1..9.
    let hb_opt = hovered_brush;
    if let Some(hb) = hb_opt {
        if let Some(idx) = brushes.iter().position(|b| b.id.0 == hb) {
            let r = chips[idx];
            let digit = if idx + 1 <= 9 {
                Some((idx + 1).to_string())
            } else {
                None
            };
            let name = brushes[idx].name;
            let tooltip_h = 24.0;
            let chip_cx = r[0] + r[2] * 0.5;
            let chip_top = r[1];
            let p = t::palette();
            let muted = p.ink_muted;
            let ink = p.ink;
            let line = p.hairline;
            let shadow = Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.08,
            };
            // Wrapper centres the tooltip on the chip's centre and lifts it 7 above the chip top.
            let mut tooltip = el()
                .key("tool-tip")
                .role("tooltip")
                .size(t::PANEL_W, tooltip_h)
                .absolute(
                    chip_cx - rect[0] - t::PANEL_W * 0.5,
                    chip_top - rect[1] - 7.0 - tooltip_h,
                )
                .items_center()
                .justify_center();
            let mut inner = el()
                .h(tooltip_h)
                .radius(8.0)
                .fill(Color::WHITE)
                .border(1.0, line)
                .shadow(2.0, 8.0, shadow)
                .py(4.0)
                .px(9.0)
                .items_center()
                .justify_center();
            let mut row_el = row().items_center();
            row_el = row_el.child(text(name).font(t::display(13.0, 600.0)).color(ink));
            if let Some(d) = digit {
                row_el = row_el.child(
                    text(format!(" {d}"))
                        .font(t::display(12.0, 500.0))
                        .color(muted)
                        .ml(6.0),
                );
            }
            inner = inner.child(row_el);
            tooltip = tooltip.child(inner);
            root = root.child(tooltip);
        }
    }
    root
}

/// The undo/redo buttons' rects, `[undo, redo]` in window points: at the right end of the
/// tab row, inside the panel padding, on the tab row's centre line. The centred tab row ends
/// well before them, so they never overlap a tab or a chip, and the panel rect is unchanged.
pub fn history_rects(panel_rect: layout::Rect) -> [layout::Rect; 2] {
    let size = t::HISTORY_BTN_SIZE;
    let y = panel_rect[1] + t::PANEL_PAD_Y + (t::TAB_H - size) * 0.5;
    let redo_x = panel_rect[0] + panel_rect[2] - t::PANEL_PAD_X - size;
    let undo_x = redo_x - t::HISTORY_BTN_GAP - size;
    [[undo_x, y, size, size], [redo_x, y, size, size]]
}

/// The ink a history button's arrow is drawn in: full for a live one, the muted grey for a
/// disabled one, the same cue the top strip uses so a dead button reads as dead.
pub fn history_ink(enabled: bool) -> Color {
    let p = t::palette();
    if enabled { p.icon } else { p.ink_muted }
}

const UNDO_HEAD: &str = "M6.6 3.6 L3.0 7.2 L6.6 10.8";
const UNDO_SHAFT: &str = "M3.6 7.2 H9.2 C11.6 7.2 13.2 9.0 13.2 11.6";
const REDO_HEAD: &str = "M9.4 3.6 L13.0 7.2 L9.4 10.8";
const REDO_SHAFT: &str = "M12.4 7.2 H6.8 C4.4 7.2 2.8 9.0 2.8 11.6";

/// One curved-arrow glyph in the history icon box: undo points left, redo is its mirror.
pub fn history_shape(redo: bool, ink: Color) -> Shape {
    let sh = Shape::new().view_box(t::HISTORY_ICON_SIZE, t::HISTORY_ICON_SIZE);
    let (head, shaft) = if redo {
        (REDO_HEAD, REDO_SHAFT)
    } else {
        (UNDO_HEAD, UNDO_SHAFT)
    };
    sh.stroke_svg(head, 1.6, LineCap::Round, ink)
        .stroke_svg(shaft, 1.6, LineCap::Round, ink)
}

/// One history button inside the panel header. A live one presses through to the same
/// `EditorState::undo`/`redo` the keys call; a disabled one takes no press, the top strip's
/// inert treatment. Either way it owns an empty drag, like a chip, so a press that starts
/// here selects history instead of moving the panel. The keys are `history-*`, not
/// `icon-*`: the `icon-` prefix is the top strip's, and its tests count that prefix.
fn history_button(panel_rect: layout::Rect, redo: bool, enabled: bool) -> El {
    let p = t::palette();
    let rects = history_rects(panel_rect);
    let r = if redo { rects[1] } else { rects[0] };
    let (key, label) = if redo {
        ("history-redo", "Redo (R)")
    } else {
        ("history-undo", "Undo (U)")
    };
    let mut b = el()
        .key(key)
        .role("button")
        .label(label)
        .size(r[2], r[3])
        .absolute(r[0] - panel_rect[0], r[1] - panel_rect[1])
        .center()
        .radius(t::HISTORY_BTN_SIZE * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(if enabled {
            Cursor::Pointer
        } else {
            Cursor::Default
        })
        .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
        .child(
            canvas(history_shape(redo, history_ink(enabled)))
                .key(format!("{key}-glyph"))
                .size(t::HISTORY_ICON_SIZE, t::HISTORY_ICON_SIZE),
        );
    if enabled {
        b = if redo {
            b.on_press(|s: &mut EditorState| {
                s.redo();
            })
        } else {
            b.on_press(|s: &mut EditorState| {
                s.undo();
            })
        };
    }
    b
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

/// Drag handler for the palette panel: moves it by its padding or tab strip, never by a chip.
/// Chips carry their own (empty) `on_drag`, so a press that starts on one never reaches here.
pub fn on_palette_drag(st: &mut EditorState, d: &mut rune::Drag, _tx: &mut rune::Tx) {
    let viewport = (t::CANVAS_W, t::CANVAS_H);
    match d.phase {
        rune::Phase::Down => {
            let origin = st.palette_pos.unwrap_or_else(|| {
                let r = layout::panel_rect(viewport);
                (r[0], r[1])
            });
            d.set_data_xy([
                d.window_point()[0] - origin.0,
                d.window_point()[1] - origin.1,
            ]);
        }
        rune::Phase::Move => {
            let grab = d.data_xy();
            let new_x = d.window_point()[0] - grab[0];
            let new_y = d.window_point()[1] - grab[1];
            let (cx, cy) = layout::clamp_panel_pos(viewport, (new_x, new_y));
            st.palette_pos = Some((cx, cy));
        }
        rune::Phase::Up => {}
    }
}

#[cfg(test)]
#[path = "palette_move_tests.rs"]
mod palette_move_tests;

#[cfg(test)]
#[path = "palette_history_tests.rs"]
mod palette_history_tests;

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
    fn hovering_a_chip_shows_its_name_and_digit() {
        use crate::app::AppState;
        use crate::ui::layout;
        use crate::ui::theme as t;
        use rune::{Env, Pick, Runtime};
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
        rt.frame(0.0);
        let panel = layout::panel_rect(size);
        let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
        let (x, y) = (
            chips[0][0] + chips[0][2] * 0.5,
            chips[0][1] + chips[0][3] * 0.5,
        );
        rt.pointer_move(x, y);
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        let els = rt.elements();
        assert!(
            els.iter().any(|e| e.key.as_deref() == Some("tool-tip")),
            "no tooltip"
        );
        assert!(
            els.iter().any(|e| e.text.as_deref() == Some("Soldier")),
            "name missing"
        );
        assert!(
            els.iter()
                .any(|e| e.text.as_deref().map(|s| s.contains('1')).unwrap_or(false)),
            "digit missing"
        );
        // tooltip takes no pointer
        let tip = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tool-tip"))
            .unwrap();
        let (cx, cy) = (
            tip.rect[0] + tip.rect[2] * 0.5,
            tip.rect[1] + tip.rect[3] * 0.5,
        );
        let hit = rt.element_at_with(cx, cy, Pick::new().interactive(true));
        assert!(
            hit.is_none() || hit.unwrap().key().map(|k| k != "tool-tip").unwrap_or(true),
            "tooltip takes pointer"
        );
    }

    #[test]
    fn leaving_a_chip_hides_its_tooltip() {
        use crate::app::AppState;
        use crate::ui::layout;
        use crate::ui::theme as t;
        use rune::{Env, Runtime};
        let size = (t::CANVAS_W, t::CANVAS_H);
        let mut rt = Runtime::new(AppState::headless(), crate::app::view, size, Env::default());
        rt.frame(0.0);
        let panel = layout::panel_rect(size);
        let chips = layout::chip_rects(panel, brushes_for_tab(0).len());
        let (x, y) = (
            chips[0][0] + chips[0][2] * 0.5,
            chips[0][1] + chips[0][3] * 0.5,
        );
        rt.pointer_move(x, y);
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        // move away
        rt.pointer_move(1000.0, 10.0);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        let els = rt.elements();
        assert!(
            !els.iter()
                .any(|e| e.key.as_deref() == Some("tool-tip") && !e.exiting),
            "tooltip stayed"
        );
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
