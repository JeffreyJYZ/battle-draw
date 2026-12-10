//! Movable palette panel: hit targets follow the moved rect.

use crate::app::AppState;
use crate::ui::layout;
use crate::ui::palette;
use crate::ui::theme as t;
use rune::{ElementInfo, Env, Pick, Runtime};

fn runtime(state: AppState, size: (f32, f32)) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, crate::app::view, size, Env::default());
    rt.frame(0.0);
    rt
}

fn target(rt: &Runtime<AppState>, x: f32, y: f32) -> Option<String> {
    rt.element_at_with(x, y, Pick::new().interactive(true))
        .and_then(|p| p.key().map(str::to_string))
}

#[test]
fn dragging_the_tab_strip_moves_the_panel_and_chips_follow() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = runtime(AppState::headless(), size);
    let before = layout::panel_rect(size);
    let start = (before[0] + 4.0, before[1] + 4.0);
    let end = (before[0] + 150.0, before[1] + 60.0);
    rt.pointer_move(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(end.0, end.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(end.0, end.1);
    rt.frame(1.0 / 60.0);

    let pos = rt.state.editor.palette_pos.expect("panel did not move");
    let after = layout::panel_rect_at(pos);
    assert!((after[0] - before[0]).abs() > 10.0 || (after[1] - before[1]).abs() > 10.0);

    let brushes = palette::brushes_for_tab(0);
    let chips = layout::chip_rects(after, brushes.len());
    let (cx, cy) = (
        chips[0][0] + chips[0][2] * 0.5,
        chips[0][1] + chips[0][3] * 0.5,
    );
    let key = format!("chip-{}", brushes[0].id.0);

    assert_eq!(target(&rt, cx, cy).as_deref(), Some(key.as_str()));

    let old_chips = layout::chip_rects(before, brushes.len());
    let (ox, oy) = (
        old_chips[0][0] + old_chips[0][2] * 0.5,
        old_chips[0][1] + old_chips[0][3] * 0.5,
    );
    let old_hit = target(&rt, ox, oy);
    assert!(
        old_hit.is_none() || !old_hit.unwrap().starts_with("chip-"),
        "old chip position still hit after the move"
    );
}

#[test]
fn a_drag_starting_on_a_chip_selects_it_and_does_not_move_the_panel() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = runtime(AppState::headless(), size);
    let panel = layout::panel_rect(size);
    let brushes = palette::brushes_for_tab(0);
    let chips = layout::chip_rects(panel, brushes.len());
    let start = (chips[1][0] + 5.0, chips[1][1] + 5.0);
    let end = (chips[1][0] + 6.0, chips[1][1] + 6.0);
    rt.pointer_move(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(end.0, end.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(end.0, end.1);
    rt.frame(1.0 / 60.0);

    assert!(
        rt.state.editor.palette_pos.is_none(),
        "a chip drag moved the panel"
    );
    assert_eq!(
        rt.state.editor.selected_brush, brushes[1].id.0 as usize,
        "the chip was not selected"
    );
}

#[test]
fn the_panel_cannot_be_dragged_outside_the_window() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut rt = runtime(AppState::headless(), size);
    let before = layout::panel_rect(size);
    let start = (before[0] + 4.0, before[1] + 4.0);
    let end = (-1000.0, -1000.0);
    rt.pointer_move(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(start.0, start.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(end.0, end.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(end.0, end.1);
    rt.frame(1.0 / 60.0);

    let pos = rt.state.editor.palette_pos.expect("panel did not move");
    assert!(pos.0 >= 0.0 && pos.1 >= 0.0);
    assert!(pos.0 + t::PANEL_W <= size.0 && pos.1 + t::PANEL_H <= size.1);
}
