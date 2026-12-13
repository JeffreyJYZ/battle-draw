//! Palette panel drag: moving the panel by its padding or tab strip, clamped to the window.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;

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
