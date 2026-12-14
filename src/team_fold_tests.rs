//! The team counts panel folds both columns together, not one at a time.

use super::*;
use crate::battle::hud::{MAX_ROWS, PANEL_INSET, set_expanded};
use crate::types::Screen;
use rune::{Env, Runtime};
use std::collections::BTreeSet;

#[test]
fn team_many_scene_is_a_paused_team_round_with_more_than_max_rows_per_side() {
    assert_eq!(SnapState::from_str("team-many"), Some(SnapState::TeamMany));
    assert_eq!(
        SnapState::from_str("team-many-expanded"),
        Some(SnapState::TeamManyExpanded)
    );
    let state = snap_state(SnapState::TeamMany);
    assert!(state.paused, "the scene did not pause");
    let b = state.battle.as_ref().expect("no battle in the scene");
    assert!(matches!(b.mode, Mode::Team), "not a team round");
    assert!(b.started, "still holding, not mid-fight");
    assert!(!b.done, "the round already finished");

    let mid = app::MIDLINE_X;
    for left in [true, false] {
        let brushes: BTreeSet<u32> = state
            .editor
            .drawing
            .strokes
            .iter()
            .filter(|st| {
                let cx = st.points.iter().map(|p| p.x).sum::<f32>() / st.points.len().max(1) as f32;
                (cx < mid) == left
            })
            .map(|st| st.brush)
            .collect();
        assert!(
            brushes.len() > MAX_ROWS,
            "side left={left} has only {} distinct brushes",
            brushes.len()
        );
    }

    set_expanded(false);
    let rows = crate::ui::dump::dump(state, (W, H));
    assert!(
        crate::ui::dump::row_with_key(&rows, "count-more").is_some(),
        "folded team panel has no +N more control:\n{rows:#?}"
    );
    for side in ["red", "blue"] {
        let n = rows
            .iter()
            .filter_map(|r| r.trim_start().split(' ').next())
            .filter(|k| k.starts_with(&format!("count-{side}-")))
            .count();
        assert_eq!(
            n, MAX_ROWS,
            "folded {side} column has {n} rows, expected {MAX_ROWS}"
        );
    }

    let state = snap_state(SnapState::TeamManyExpanded);
    set_expanded(true);
    let side_brushes_all: Vec<(String, BTreeSet<u32>)> = [("red", true), ("blue", false)]
        .iter()
        .map(|(side, left)| {
            let brushes: BTreeSet<u32> = state
                .editor
                .drawing
                .strokes
                .iter()
                .filter(|st| {
                    let cx =
                        st.points.iter().map(|p| p.x).sum::<f32>() / st.points.len().max(1) as f32;
                    (cx < app::MIDLINE_X) == *left
                })
                .map(|st| st.brush)
                .collect();
            (side.to_string(), brushes)
        })
        .collect();
    let rows = crate::ui::dump::dump(state, (W, H));
    assert!(
        crate::ui::dump::row_with_key(&rows, "count-more").is_some(),
        "expanded team panel has no Show less control:\n{rows:#?}"
    );
    for (side, side_brushes) in &side_brushes_all {
        let row_brushes: BTreeSet<u32> = rows
            .iter()
            .filter_map(|r| r.trim_start().split(' ').next())
            .filter_map(|k| k.strip_prefix(&format!("count-{side}-")))
            .filter_map(|rest| rest.parse::<u32>().ok())
            .collect();
        assert_eq!(
            row_brushes, *side_brushes,
            "{side} column does not list exactly the side's brushes"
        );
    }
    let _ = Screen::Battle;
}

#[test]
fn team_many_expanded_panel_fits_the_viewport_with_margin() {
    set_expanded(true);
    let state = snap_state(SnapState::TeamManyExpanded);
    let mut rt = Runtime::new(state, app::view, (W, H), Env::default());
    rt.frame(0.0);
    let els = rt.elements();
    let panel = els
        .iter()
        .find(|e| e.key.as_deref() == Some("counts"))
        .expect("the panel drew");
    let [_, py, _, ph] = panel.rect;
    assert!(
        py >= PANEL_INSET - 0.5,
        "panel top {py} is closer than {PANEL_INSET} to the top"
    );
    assert!(
        (H - (py + ph)) >= PANEL_INSET - 0.5,
        "panel bottom margin {} is less than {PANEL_INSET}",
        H - (py + ph)
    );
    set_expanded(false);
}
