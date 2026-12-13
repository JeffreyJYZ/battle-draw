//! The two editor chrome collisions: Start must travel with the palette, and the paused
//! pill must not sit on the hint line.

use super::START_PANEL_GAP;
use crate::app::AppState;
use crate::ui::dump::{dump, rect_of, row_with_key};
use crate::ui::layout;
use crate::ui::theme as t;

const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);
/// The narrowest size the layout sweep covers.
const NARROW: (f32, f32) = (900.0, 600.0);

fn overlaps(a: layout::Rect, b: layout::Rect) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn drawn_state(pos: Option<(f32, f32)>) -> AppState {
    let mut s = AppState::new();
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    s.editor.palette_pos = pos;
    s
}

fn placed_panel(rows: &[String]) -> layout::Rect {
    rect_of(row_with_key(rows, "palette").expect("no palette panel"))
}

#[test]
fn start_travels_with_the_palette_to_each_corner() {
    let (w, h) = V;
    let pw = t::PANEL_W;
    let ph = t::PANEL_H;
    let positions = [
        None,
        Some((0.0, 0.0)),
        Some((w - pw, 0.0)),
        Some((0.0, h - ph)),
        Some((w - pw, h - ph)),
        // The moved-palette scene: dragged near the top-right, clear of the top bar.
        Some((820.0, 90.0)),
    ];
    for pos in positions {
        let rows = dump(drawn_state(pos), V);
        let start = rect_of(row_with_key(&rows, "start").expect("no start pill"));
        let panel = placed_panel(&rows);
        assert!(
            start[0] >= 0.0
                && start[1] >= 0.0
                && start[0] + start[2] <= w
                && start[1] + start[3] <= h,
            "pos {pos:?}: start {start:?} outside the viewport {w}x{h}"
        );
        assert!(
            !overlaps(start, panel),
            "pos {pos:?}: start {start:?} overlaps panel {panel:?}"
        );
        let start_cx = start[0] + start[2] * 0.5;
        let panel_cx = panel[0] + panel[2] * 0.5;
        assert!(
            (start_cx - panel_cx).abs() <= 1.0,
            "pos {pos:?}: start centre {start_cx} is not the panel centre {panel_cx}"
        );
        // Adjacent to the panel, never a pill-height away from it: above by the gap, or
        // below by the gap when there is no room above clear of the hint line.
        let above = (start[1] + start[3] + START_PANEL_GAP - panel[1]).abs() <= 0.15;
        let below = (start[1] - START_PANEL_GAP - (panel[1] + panel[3])).abs() <= 0.15;
        assert!(
            above ^ below,
            "pos {pos:?}: start {start:?} is not one gap from the panel {panel:?}"
        );
    }
}

#[test]
fn paused_pill_replaces_the_hint_line() {
    for size in [V, NARROW] {
        let mut s = drawn_state(None);
        s.paused = true;
        let rows = dump(s, size);
        assert!(
            row_with_key(&rows, "paused").is_some(),
            "{}x{}: paused pill missing",
            size.0,
            size.1
        );
        assert!(
            row_with_key(&rows, "hint").is_none() && row_with_key(&rows, "hint-bar").is_none(),
            "{}x{}: hint line drawn under the paused pill",
            size.0,
            size.1
        );

        let rows = dump(drawn_state(None), size);
        assert!(
            row_with_key(&rows, "hint").is_some(),
            "{}x{}: unpaused editor lost its hint line",
            size.0,
            size.1
        );
        assert!(
            row_with_key(&rows, "paused").is_none(),
            "{}x{}: paused pill drawn while unpaused",
            size.0,
            size.1
        );
    }
}
