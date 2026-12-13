//! The editor's chrome layer: top bar, hint line, palette, bottom pills. No debug text.

use super::EditorState;
use crate::battle::hud;
use crate::ui::theme as t;
use crate::ui::{palette, pills, topbar};
use rune::{Color, El, el, text};

/// Everything drawn over the canvas, in paint order.
///
/// The top bar sits first, then the hint line under it. The unit-count pill is conditional: a
/// click with no stroke under the brush radius spawns no units, and the reference shows no pill
/// in that state.
pub fn layer(s: &EditorState, viewport: (f32, f32)) -> El {
    let mut root = rune::el()
        .key("chrome")
        .w_full()
        .h_full()
        .child(topbar::bar(
            viewport,
            s.muted,
            s.erase_mode,
            s.audio_error.as_deref(),
        ))
        .child(super::hint::hint_bar(viewport))
        .child(palette::panel(
            viewport,
            s.tab_index,
            s.selected_brush as u32,
            s.hovered_chip,
            s.history.can_undo(),
            s.history.can_redo(),
            s.palette_pos,
        ));
    if s.has_units() {
        root = root.child(hud::counts_panel_with(s.unit_counts().as_slice(), viewport));
        // A drawn army needs a visible way to begin: the reference only offers Enter on this
        // screen, which a player cannot discover, so we keep a red Start pill whenever there is
        // something to fight. Deliberate divergence; see docs/reports/2026-12-13-start-button-gate.md.
        root = root.child(start_button(viewport));
    }
    root.child(pills::team_toggle(viewport, s.team_battle, s.brush_size))
}

/// The editor's red Start control: the same big red pill as the battle's held round, but it
/// begins a battle from the current drawing (`AppState::start_battle`) instead of releasing a
/// held one.
pub fn start_button(viewport: (f32, f32)) -> El {
    let ink = rune::color::hex("#1d1a22").unwrap_or(Color::BLACK);
    let fill = rune::color::hex("#f74444").unwrap_or(Color::WHITE);
    el().key("start")
        .role("button")
        .label("Start (Enter)")
        .size(
            crate::battle::chrome::START_W,
            crate::battle::chrome::START_H,
        )
        .absolute(
            viewport.0 * 0.5 - crate::battle::chrome::START_W * 0.5,
            viewport.1 - crate::battle::chrome::START_BOTTOM - crate::battle::chrome::START_H,
        )
        .center()
        .radius(crate::battle::chrome::START_H * 0.5)
        .fill(fill)
        .border(2.5, ink)
        .shadow(3.5, 0.0, ink)
        .cursor(rune::Cursor::Pointer)
        .on_press(|s: &mut crate::app::AppState| s.start_battle())
        .child(
            text("START")
                .key("start-text")
                .font(t::title(24.0).tracking(0.7))
                .color(Color::WHITE)
                .text_shadow(0.0, 1.7, 0.0, ink),
        )
}

#[cfg(test)]
mod tests {
    use super::EditorState;
    use crate::ui::{dump, hit, layout, palette, theme as t};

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
}
