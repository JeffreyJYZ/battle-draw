//! The counts panel's `+N more`: a button that unfolds the rest, not dead text.
//!
//! The reference's `UnitCounts` renders `button.count-more` with `click: expanded = !expanded`
//! and `listed: expanded ? order : order.slice(0, 7)` (`1ba73cf.js`). This clicks it through the
//! same headless runtime the rest of the matrix uses, so it is judged by what it draws and
//! what a press reaches.

use super::support::*;
use crate::app::AppState;
use crate::battle::hud;
use crate::types::Stroke;
use crate::types::Vec2;
use rune::Runtime;

/// Eight distinct brush types, spread vertically so every stroke spawns units.
fn eight_brushes() -> AppState {
    let mut s = AppState::headless();
    for brush in 0..8u32 {
        let y = 260.0 + brush as f32 * 24.0;
        s.editor.drawing.strokes.push(Stroke {
            points: vec![Vec2 { x: 120.0, y }, Vec2 { x: 520.0, y }],
            width: 20.0,
            brush,
        });
    }
    s
}

fn shown_text(rt: &Runtime<AppState>, key: &str) -> Option<String> {
    info(&rt.elements(), key).text.clone()
}

#[test]
fn the_battle_hud_draws_the_same_toggle() {
    hud::set_expanded(false);
    let mut state = eight_brushes();
    let expected = state.unit_counts();
    assert!(expected.len() >= 8, "fixture: {expected:?}");
    state.start_battle();
    let mut rt = runtime(state, REF);
    let els = rt.elements();
    let more = info(&els, "count-more");
    assert_eq!(more.role, "button", "the battle HUD lost the control");
    assert_eq!(
        more.text.as_deref(),
        Some(format!("+{} more", expected.len() - hud::MAX_ROWS).as_str())
    );
    click_key(&mut rt, "count-more");
    for (id, _) in &expected {
        assert!(
            present(&rt, &format!("count-{id}")),
            "battle HUD did not expand row {id}"
        );
    }
    hud::set_expanded(false);
}

#[test]
fn count_more_unfolds_every_brush_and_folds_back() {
    hud::set_expanded(false);
    let state = eight_brushes();
    let expected = state.unit_counts();
    assert!(
        expected.len() >= 8,
        "the fixture must spawn eight brush types, got {expected:?}"
    );
    let surplus = expected.len() - hud::MAX_ROWS;
    let folded_label = format!("+{surplus} more");
    let mut rt = runtime(state, REF);

    for (id, _) in expected.iter().take(hud::MAX_ROWS) {
        assert!(present(&rt, &format!("count-{id}")), "row {id} is missing");
    }
    let folded = expected[hud::MAX_ROWS].0;
    assert!(
        !present(&rt, &format!("count-{folded}")),
        "the eighth brush must start folded away"
    );

    let els = rt.elements();
    let more = info(&els, "count-more");
    assert_eq!(more.role, "button", "it must announce as a control");
    assert_eq!(more.text.as_deref(), Some(folded_label.as_str()));

    // A hit target exactly like the other controls.
    let (x, y) = center(rect(&rt, "count-more"));
    assert_eq!(target(&rt, x, y).as_deref(), Some("count-more"));

    click_key(&mut rt, "count-more");
    for (id, _) in &expected {
        assert!(
            present(&rt, &format!("count-{id}")),
            "expanded panel lost row {id}"
        );
    }
    assert_eq!(shown_text(&rt, "count-more").as_deref(), Some("Show less"));

    click_key(&mut rt, "count-more");
    assert!(
        !present(&rt, &format!("count-{folded}")),
        "a second press must fold the surplus row away again"
    );
    assert_eq!(
        shown_text(&rt, "count-more").as_deref(),
        Some(folded_label.as_str())
    );
    hud::set_expanded(false);
}
