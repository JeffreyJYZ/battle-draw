//! Headless helpers for the result screen's tests: one frame, no window, no focus.

use crate::ui::result::{Outcome, Report, view_with};
use rune::{Cx, El, ElementInfo, Env, Runtime};

/// The state a headless frame of the result screen renders from.
#[derive(Clone)]
pub struct Screen {
    pub outcome: Outcome,
    pub report: Report,
}

fn render(s: &Screen, _cx: &mut Cx<Screen>) -> El {
    view_with(&s.outcome, &s.report)
}

/// One settled frame of the screen, as the renderer sees it.
pub fn frame(outcome: Outcome, report: Report) -> Vec<ElementInfo> {
    let mut rt = Runtime::new(
        Screen { outcome, report },
        render,
        (1280.0, 720.0),
        Env::default(),
    );
    rt.frame(0.0);
    rt.elements()
}

/// Every `text` the screen draws, in paint order.
pub fn screen_texts(outcome: Outcome, report: Report) -> Vec<String> {
    frame(outcome, report)
        .into_iter()
        .filter_map(|e| e.text)
        .collect()
}

/// Every element's key, in paint order.
pub fn screen_keys(outcome: Outcome, report: Report) -> Vec<String> {
    frame(outcome, report)
        .into_iter()
        .filter_map(|e| e.key)
        .collect()
}
