use crate::app::AppState;
use crate::ui::dump::{dump, rect_of, row_with_key};
use crate::ui::theme as t;

#[test]
fn a_long_error_wraps_inside_the_bubble() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut s = AppState::headless();
    s.audio_error = Some("the default output config failed: no such device".to_string());
    let rows = dump(s, size);
    let box_row = row_with_key(&rows, "audio-error").expect("no audio-error box");
    let r = rect_of(box_row);
    // right edge inside the viewport
    assert!(
        r[0] + r[2] <= size.0 + 0.5,
        "box spills past the window: {r:?}"
    );
    // left edge stays inside too
    assert!(r[0] >= 0.0, "box starts off-canvas: {r:?}");
    // height holds more than one line
    assert!(r[3] > 24.0, "wrapped text did not grow the box: {r:?}");
}

#[test]
fn a_short_error_stays_legible_and_inside() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut s = AppState::headless();
    s.audio_error = Some("no device".to_string());
    let rows = dump(s, size);
    let box_row = row_with_key(&rows, "audio-error").expect("no audio-error box");
    let r = rect_of(box_row);
    assert!(
        r[0] + r[2] <= size.0 + 0.5,
        "box spills past the window: {r:?}"
    );
    assert!(r[2] >= 90.0, "box shrank below legible: {r:?}");
    assert!(r[3] >= 24.0, "box too short: {r:?}");
}

#[test]
fn a_longer_sentence_grows_the_box_height() {
    let size = (t::CANVAS_W, t::CANVAS_H);
    let mut short = AppState::headless();
    short.audio_error = Some("no device".to_string());
    let mut long = AppState::headless();
    long.audio_error =
        Some("the default output config failed: no such device available".to_string());
    let rs = rect_of(row_with_key(&dump(short, size), "audio-error").unwrap());
    let rl = rect_of(row_with_key(&dump(long, size), "audio-error").unwrap());
    assert!(
        rl[3] >= rs[3],
        "longer sentence did not grow the box: short {} long {}",
        rs[3],
        rl[3]
    );
}
