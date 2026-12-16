//! Headless helpers for the result screen's tests: one frame, no window, no focus.

use crate::ui::result::{Outcome, Report, view_with_at};
use rune::{Cx, El, ElementInfo, Env, Runtime};

/// The state a headless frame of the result screen renders from.
#[derive(Clone)]
pub struct Screen {
    pub outcome: Outcome,
    pub report: Report,
    pub viewport: (f32, f32),
}

fn render(s: &Screen, _cx: &mut Cx<Screen>) -> El {
    view_with_at(&s.outcome, &s.report, s.viewport)
}

/// One settled frame of the screen, as the renderer sees it.
pub fn frame(outcome: Outcome, report: Report) -> Vec<ElementInfo> {
    frame_at(outcome, report, (1280.0, 720.0))
}

/// One settled frame at an explicit size.
pub fn frame_at(outcome: Outcome, report: Report, size: (f32, f32)) -> Vec<ElementInfo> {
    let mut rt = Runtime::new(
        Screen {
            outcome,
            report,
            viewport: size,
        },
        render,
        size,
        Env::default(),
    );
    rt.frame(0.0);
    rt.elements()
}

/// One settled frame at an explicit size with the card's scroll viewport moved to
/// `y`. Rune's public `Tx::scroll_to_instant` is the request a wheel notch or a
/// trackpad glide resolves to (`crates/rune/src/el/tx/scroll.rs:301-306`), so this
/// drives the same live scroll path a player drives, headlessly and without focus.
/// `ElementInfo::visible` is the part of each rect its ancestors' clips leave on
/// screen, so a reached tile's visible height equals its laid-out height again.
pub fn frame_at_scrolled(
    outcome: Outcome,
    report: Report,
    size: (f32, f32),
    y: f32,
) -> Vec<ElementInfo> {
    let mut rt = Runtime::new(
        Screen {
            outcome,
            report,
            viewport: size,
        },
        render,
        size,
        Env::default(),
    );
    rt.frame(0.0);
    rt.update(|_, tx| tx.scroll_to_instant("report-card", 0.0, y));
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
