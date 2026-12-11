//! The editor's chrome layer: top bar, hint line, palette, bottom pills. No debug text.

use super::EditorState;
use crate::battle::hud;
use crate::ui::{palette, pills, topbar};
use rune::El;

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
            s.palette_pos,
        ));
    if s.has_units() {
        root = root.child(hud::counts_panel_with(s.unit_counts().as_slice(), viewport));
    }
    root.child(pills::team_toggle(viewport, s.team_battle))
}

#[cfg(test)]
mod tests {
    use super::EditorState;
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
}
