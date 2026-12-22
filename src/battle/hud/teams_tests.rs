use super::*;
use crate::battle::hud::test_support::{text_under, unit_on};
use crate::battle::hud::{counts_panel_snapshot, set_expanded};
use crate::sim::snapshot::Snapshot;
use crate::ui::theme as t;

thread_local! {
    static TEAM_ROWS: std::cell::RefCell<Vec<(u32, u32, u32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn team_rows_host(_s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
    let rows = TEAM_ROWS.with(|r| r.borrow().clone());
    col()
        .key("counts-host")
        .w_full()
        .h_full()
        .child(counts_panel_teams(&rows, cx.window_size()))
}

fn render_team_panel(rows: &[(u32, u32, u32)]) -> Vec<rune::ElementInfo> {
    TEAM_ROWS.with(|r| *r.borrow_mut() = rows.to_vec());
    let mut rt = rune::Runtime::new(
        crate::app::AppState::headless(),
        team_rows_host,
        (1280.0, 720.0),
        rune::Env::default(),
    );
    rt.frame(0.0);
    rt.elements()
}

#[test]
fn the_team_panel_lists_each_brush_under_both_teams_with_its_own_number() {
    let els = render_team_panel(&[(2, 3, 1), (0, 0, 2)]);
    let row_keys: Vec<&str> = els
        .iter()
        .filter_map(|e| e.key.as_deref())
        .filter(|k| k.starts_with("count-red-") || k.starts_with("count-blue-"))
        .collect();
    assert_eq!(
        row_keys,
        vec!["count-red-2", "count-red-0", "count-blue-2", "count-blue-0"]
    );
    assert_eq!(text_under(&els, "count-red-2", "count-n"), Some("3"));
    assert_eq!(text_under(&els, "count-blue-2", "count-n"), Some("1"));
    assert_eq!(text_under(&els, "count-red-0", "count-n"), Some("0"));
    assert_eq!(text_under(&els, "count-blue-0", "count-n"), Some("2"));
    for (side, want) in [("red", t::TEAM_RED), ("blue", t::TEAM_BLUE)] {
        let dot = els
            .iter()
            .find(|e| e.key.as_deref() == Some(format!("count-team-dot-{side}").as_str()))
            .expect("team dot drew");
        assert_eq!(
            dot.fill,
            t::color(want),
            "{side} dot is not the label colour"
        );
    }
    assert_eq!(
        text_under(&els, "count-team-red", "count-team-name-red"),
        Some("Red team")
    );
    assert_eq!(
        text_under(&els, "count-team-blue", "count-team-name-blue"),
        Some("Blue team")
    );
}

#[test]
fn a_wiped_out_team_still_shows_zero_rows_and_the_panel_keeps_its_height() {
    let alive = render_team_panel(&[(0, 5, 3), (2, 2, 1)]);
    let wiped = render_team_panel(&[(0, 5, 0), (2, 2, 0)]);
    assert_eq!(text_under(&wiped, "count-blue-0", "count-n"), Some("0"));
    assert_eq!(text_under(&wiped, "count-blue-2", "count-n"), Some("0"));
    let rect = |els: &[rune::ElementInfo]| {
        els.iter()
            .find(|e| e.key.as_deref() == Some("counts"))
            .expect("panel drew")
            .rect
    };
    let (a, w) = (rect(&alive), rect(&wiped));
    assert!(
        (a[3] - w[3]).abs() <= 0.5 && (a[1] - w[1]).abs() <= 0.5,
        "wiping blue changed the panel rect: alive {a:?} wiped {w:?}"
    );
}
#[test]
fn the_team_panel_at_1280x720_clears_the_palette_and_the_start_pill() {
    set_expanded(false);
    let els = render_team_panel(&[(0, 14, 14), (2, 9, 9)]);
    let panel = els
        .iter()
        .find(|e| e.key.as_deref() == Some("counts"))
        .expect("panel drew")
        .rect;
    let palette = crate::ui::layout::panel_rect((1280.0, 720.0));
    let start = [
        1280.0 * 0.5 - crate::battle::chrome::START_W * 0.5,
        720.0 - crate::battle::chrome::START_BOTTOM - crate::battle::chrome::START_H,
        crate::battle::chrome::START_W,
        crate::battle::chrome::START_H,
    ];
    let overlaps = |a: [f32; 4], b: [f32; 4]| {
        a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
    };
    assert!(
        !overlaps(panel, palette),
        "team panel {panel:?} overlaps palette {palette:?}"
    );
    assert!(
        !overlaps(panel, start),
        "team panel {panel:?} overlaps START pill {start:?}"
    );
}

#[test]
fn the_snapshot_panel_splits_only_when_teams_is_set() {
    fn dispatch_host(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
        let _ = s;
        let host_snap = Snapshot {
            units: vec![unit_on(2, true, 0), unit_on(2, true, 1)],
            ..Default::default()
        };
        col()
            .key("counts-host")
            .w_full()
            .h_full()
            .child(counts_panel_snapshot(&host_snap, true, cx.window_size()))
    }
    let mut rt = rune::Runtime::new(
        crate::app::AppState::headless(),
        dispatch_host,
        (1280.0, 720.0),
        rune::Env::default(),
    );
    rt.frame(0.0);
    let els = rt.elements();
    assert!(els.iter().any(|e| e.key.as_deref() == Some("count-red-2")));
    assert!(els.iter().any(|e| e.key.as_deref() == Some("count-blue-2")));
}
