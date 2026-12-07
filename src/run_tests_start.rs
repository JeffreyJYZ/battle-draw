//! The Start pill: only a held (team) round draws it, and pressing it releases the round.

use super::*;
use crate::ui::dump::{dump, label_of, rect_of, row_with_key, text_of};
use crate::ui::theme as t;
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

/// The button is the shell's trigger: pressing it calls `start_round` and no more.
#[test]
fn clicking_start_releases_the_round() {
    let mut rt = Runtime::new(held(), crate::app::view, SIZE, Env::default());
    rt.frame(0.0);
    let btn = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("start"))
        .expect("no Start button while held");
    let (x, y) = (
        btn.rect[0] + btn.rect[2] * 0.5,
        btn.rect[1] + btn.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "the click did not start it"
    );
}

/// The control is drawn only while held: the reference renders it under
/// `v-if="t.holding"`, and it must not linger once the round runs.
#[test]
fn the_start_button_shows_only_while_held() {
    let rows = dump(held(), SIZE);
    assert!(
        row_with_key(&rows, "start").is_some(),
        "no Start button while held"
    );

    let mut s = held();
    s.start_round();
    let rows = dump(s, SIZE);
    assert!(
        row_with_key(&rows, "start").is_none(),
        "Start outlived the hold"
    );
}

/// Label, size and place from `#start` and `.big-button` (`1ba73cf.js`): 133 × 44,
/// centred, 120 pt above the bottom, reading `START`.
#[test]
fn the_start_button_is_the_reference_big_red_one() {
    let rows = dump(held(), SIZE);
    let row = row_with_key(&rows, "start").expect("no Start button");
    let [x, y, w, h] = rect_of(row);
    assert_eq!((w, h), (133.0, 44.0), "wrong size: {row}");
    assert!(
        (x + w * 0.5 - SIZE.0 * 0.5).abs() < 0.5,
        "not centred: {row}"
    );
    assert!(
        (y + h - (SIZE.1 - 120.0)).abs() < 0.5,
        "not 120 pt up: {row}"
    );
    let label = row_with_key(&rows, "start-text").expect("no Start label");
    assert_eq!(text_of(label).trim(), "START", "wrong label: {label}");
    assert_eq!(label_of(row), "Start (Enter)", "title must match: {row}");
}
