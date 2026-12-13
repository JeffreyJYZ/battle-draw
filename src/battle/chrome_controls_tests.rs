//! Back and step controls on the battle chrome.

use super::*;
use crate::app::AppState;
use crate::ui::dump::{dump, rect_of, row_with_key};
use crate::ui::theme as t;
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

fn running_battle() -> AppState {
    let mut s = AppState::headless();
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    s.start_battle();
    s
}

fn held_battle() -> AppState {
    let mut s = AppState::headless();
    s.editor.team_battle = true;
    s.editor.drawing.strokes.push(crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    });
    s.start_battle();
    s
}

fn paused_battle() -> AppState {
    let mut s = running_battle();
    s.paused = true;
    s
}

#[test]
fn back_exists_on_running_and_held() {
    for s in [running_battle(), held_battle()] {
        let rows = dump(s, SIZE);
        assert!(row_with_key(&rows, "back").is_some(), "no back control");
    }
}

#[test]
fn step_exists_only_while_paused() {
    let rows = dump(running_battle(), SIZE);
    assert!(
        row_with_key(&rows, "step").is_none(),
        "step leaked onto running round"
    );
    let rows = dump(paused_battle(), SIZE);
    assert!(
        row_with_key(&rows, "step").is_some(),
        "no step control while paused"
    );
}

#[test]
fn back_dispatches_escape_path() {
    let mut rt = Runtime::new(running_battle(), crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("back"))
        .expect("no back button");
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.state.screen,
        crate::types::Screen::Editor,
        "back did not leave the round"
    );
}

#[test]
fn step_dispatches_one_tick() {
    let mut s = paused_battle();
    let before = s.ticks;
    let mut rt = Runtime::new(s, crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("step"))
        .expect("no step button");
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.ticks, before + 1, "step did not advance one tick");
}

#[test]
fn back_press_does_not_reach_canvas() {
    // A press on back must not start a stroke on the underlying field.
    let mut rt = Runtime::new(running_battle(), crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("back"))
        .unwrap();
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    // screen changed to editor: the press was consumed by the control, not the canvas.
    assert_eq!(rt.state.screen, crate::types::Screen::Editor);
}

#[test]
fn step_press_does_not_reach_canvas() {
    let mut s = paused_battle();
    let ticks_before = s.ticks;
    let mut rt = Runtime::new(s, crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("step"))
        .unwrap();
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.ticks, ticks_before + 1);
}
