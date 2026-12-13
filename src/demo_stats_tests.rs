//! The stats capture scene: its `draw` line must report the instances of the frame
//! the capture actually draws, not of a pre-render taken without the block.

use super::*;
use rune::{Env, Runtime};

/// One frame of `state` on a fresh runtime at the snap capture's scale and viewport:
/// the instance count it drew and the text its `draw` line printed while drawing it.
fn capture_frame(state: AppState) -> (usize, String) {
    let mut rt = Runtime::new(state, app::view, (W, H), Env::new(true, SNAP_CAPTURE_SCALE));
    rt.frame(1.0 / 60.0);
    let line = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("stats-line-2"))
        .map(|e| {
            e.text
                .clone()
                .or_else(|| e.label.clone())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    (rt.instances.len(), line)
}

/// The same battle with the stats block closed, at capture scale: the count the old
/// pre-render (block still closed, scale 1) reported belongs to this frame, not the
/// visible one.
fn closed_count() -> usize {
    let mut s = AppState::headless();
    scene_paused(&mut s);
    s.paused = false;
    capture_frame(s).0
}

#[test]
fn the_stats_draw_line_reports_the_frame_the_capture_draws() {
    let closed = closed_count();
    let mut s = AppState::headless();
    scene_stats(&mut s);
    assert!(s.editor.debug_stats.open(), "the scene closed the block");
    let (visible, line) = capture_frame(s);
    // The two frames genuinely differ (the block's own glyphs), so equality below
    // cannot be a coincidence between the pre-render and the visible frame.
    assert_ne!(visible, closed, "stats glyphs did not change the count");
    let printed: usize = line
        .rsplit("draw ")
        .next()
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("no draw figure in {line:?}"));
    assert_eq!(
        printed, visible,
        "draw line prints {printed}, the capture frame drew {visible} instances \
         (closed-block frame drew {closed})"
    );
    assert_ne!(
        printed, closed,
        "draw line still reports the closed-block frame"
    );
}
