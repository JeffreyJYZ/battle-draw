//! Shared harness for the hit-test matrix: build a headless runtime, read a control's painted
//! box, ask what a point would press, and click it.

use crate::app::AppState;
use crate::types::Screen;
use crate::ui::theme as t;
use rune::{ElementInfo, Env, Pick, Runtime};

pub const REF: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);
pub const SIZES: [(f32, f32); 3] = [REF, (1024.0, 640.0), (1600.0, 900.0)];

pub fn runtime(state: AppState, size: (f32, f32)) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, crate::app::view, size, Env::default());
    rt.frame(0.0);
    rt
}

/// A runtime with the app's own frame poll, so a click's editor side effects land as they do live.
pub fn live(state: AppState, size: (f32, f32)) -> Runtime<AppState> {
    let mut rt = runtime(state, size);
    rt.poll = Some(crate::run::poll);
    rt
}

pub fn info<'a>(els: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    els.iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

pub fn rect(rt: &Runtime<AppState>, key: &str) -> [f32; 4] {
    info(&rt.elements(), key).rect
}

pub fn target(rt: &Runtime<AppState>, x: f32, y: f32) -> Option<String> {
    rt.element_at_with(x, y, Pick::new().interactive(true))
        .and_then(|p| p.key().map(str::to_string))
}

pub fn center(r: [f32; 4]) -> (f32, f32) {
    (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
}

pub fn click(rt: &mut Runtime<AppState>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

pub fn click_key(rt: &mut Runtime<AppState>, key: &str) {
    let (x, y) = center(rect(rt, key));
    click(rt, x, y);
}

/// Runs frames until a click's transitions have finished, so a colour or an exiting element is
/// read in its settled state rather than mid-animation.
pub fn settle(rt: &mut Runtime<AppState>) {
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

/// Whether a key is drawn and not on its way out.
pub fn present(rt: &Runtime<AppState>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

pub fn close(a: [f32; 4], b: [f32; 4]) -> bool {
    (0..4).all(|i| (a[i] - b[i]).abs() <= 0.05)
}

pub fn is_chip(e: &ElementInfo) -> bool {
    e.key
        .as_deref()
        .is_some_and(|k| k.starts_with("chip-") && k != "chip-art" && k != "chip-silhouette")
}

pub fn stroke() -> crate::types::Stroke {
    crate::app::stroke(0, 200.0, 420.0, 320.0)
}

pub fn battle_state(team: bool) -> AppState {
    let mut s = AppState::headless();
    s.editor.team_battle = team;
    s.editor.drawing.strokes.push(stroke());
    s.editor
        .drawing
        .strokes
        .push(crate::app::stroke(0, 860.0, 1080.0, 320.0));
    s.start_battle();
    s
}

pub fn result_state() -> AppState {
    let mut s = AppState::headless();
    s.screen = Screen::Result;
    s.outcome = Some(crate::ui::result::Outcome {
        winner: Some(crate::ui::result::TeamId::Red),
        series: vec![(0.0, 9, 7), (1.0, 4, 0)],
        duration: 1.0,
        band: crate::sim::battle::Band::Decisive,
        kills: vec![],
    });
    s.report = Some(crate::ui::result::Report::from_counts(
        vec![(0, 6, 4)],
        vec![(0, 4, 0)],
    ));
    s
}
