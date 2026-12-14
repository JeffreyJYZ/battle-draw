use super::*;
use crate::battle::hud::test_support::text_under;
use crate::battle::hud::{PANEL_INSET, set_expanded};

#[test]
fn the_panel_grows_with_rows_and_stops_at_the_cap() {
    assert!(panel_height(2) < panel_height(5));
    assert_eq!(panel_height(MAX_ROWS), panel_height(MAX_ROWS + 9));
}
/// A state whose drawing spawns eight distinct brush types, so the panel lists seven
/// rows and a `+N more` control without it.
fn eight_brush_state() -> crate::app::AppState {
    let mut s = crate::app::AppState::headless();
    for brush in 0..8u32 {
        let y = 260.0 + brush as f32 * 24.0;
        let mut stroke = crate::app::stroke(brush, 120.0, 520.0, y);
        stroke.width = 20.0;
        s.editor.drawing.strokes.push(stroke);
    }
    assert_eq!(s.unit_counts().len(), 8, "fixture must spawn eight types");
    s
}

/// The counts panel alone in a full-size parent, as the app renders it, so the rects read
/// back below are the panel's and not the chrome's around it. The runtime sizes a view's
/// root to the window, so the panel must be a child or the root stretch would mask its
/// own sizing.
fn counts_only(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
    let counts = s.unit_counts();
    col()
        .key("counts-host")
        .w_full()
        .h_full()
        .child(counts_panel_with(counts.as_slice(), cx.window_size()))
}

/// The bottom edge is the reference's fixed 14 points (`#counts{bottom:14px}`), so the
/// panel must grow upward and stay inside the window however many rows it lists. The
/// element rect is the border box, so `y + h` includes the bottom border.
#[test]
fn the_panel_bottom_stays_inside_the_window_folded_and_expanded() {
    for (w, h) in [(1280.0, 720.0), (1024.0, 640.0), (1600.0, 900.0)] {
        for open in [false, true] {
            set_expanded(open);
            let mut rt = rune::Runtime::new(
                eight_brush_state(),
                counts_only,
                (w, h),
                rune::Env::default(),
            );
            rt.frame(0.0);
            let els = rt.elements();
            let panel = els
                .iter()
                .find(|e| e.key.as_deref() == Some("counts"))
                .expect("the panel drew");
            let [_, py, _, ph] = panel.rect;
            assert!(
                (py + ph - (h - PANEL_INSET)).abs() <= 0.5,
                "{}x{} expanded {open}: panel bottom {} not the {} inset",
                w,
                h,
                py + ph,
                h - PANEL_INSET
            );
            for e in &els {
                let [x, y, ew, eh] = e.rect;
                assert!(
                    x >= -0.5 && y >= -0.5 && x + ew <= w + 0.5 && y + eh <= h + 0.5,
                    "{}x{} expanded {open}: {:?} rect {:?} leaves the window",
                    w,
                    h,
                    e.key,
                    e.rect
                );
            }
        }
    }
    set_expanded(false);
}

/// Stated minimum margin the expanded panel keeps from every viewport edge: the panel's
/// own inset, so the bottom-pinned panel never sits closer to an edge than it does to
/// the side it is pinned to.
const STATED_MARGIN: f32 = PANEL_INSET;

fn worst_merged_host(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
    let _ = s;
    let counts: [(u32, u32); 8] = [
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 1),
        (5, 1),
        (6, 1),
        (7, 1),
    ];
    col()
        .key("counts-host")
        .w_full()
        .h_full()
        .child(counts_panel_with(&counts, cx.window_size()))
}

fn worst_team_host(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
    let _ = s;
    let rows: Vec<(u32, u32, u32)> = (0..29).map(|b| (b, 1, 1)).collect();
    col()
        .key("counts-host")
        .w_full()
        .h_full()
        .child(crate::battle::hud::counts_panel_teams(
            rows.as_slice(),
            cx.window_size(),
        ))
}

fn assert_expanded_fits(rt: &rune::Runtime<crate::app::AppState>, w: f32, h: f32) {
    let els = rt.elements();
    let panel = els
        .iter()
        .find(|e| e.key.as_deref() == Some("counts"))
        .expect("the panel drew");
    let [px, py, pw, ph] = panel.rect;
    assert!(
        py >= STATED_MARGIN - 0.5,
        "{w}x{h}: panel top {py} is closer than {STATED_MARGIN} to the top"
    );
    assert!(
        h - (py + ph) >= STATED_MARGIN - 0.5,
        "{w}x{h}: panel bottom margin {} is less than {STATED_MARGIN}",
        h - (py + ph)
    );
    for e in &els {
        let [x, y, ew, eh] = e.rect;
        if x < px - 0.5 || y < py - 0.5 || x + ew > px + pw + 0.5 || y + eh > py + ph + 0.5 {
            // Only count rows and the fold as "inside the panel"; the host fills the window.
            if e.key.as_deref() == Some("counts-host") {
                continue;
            }
            assert!(
                x >= px - 0.5
                    && y >= py - 0.5
                    && x + ew <= px + pw + 0.5
                    && y + eh <= py + ph + 0.5,
                "{w}x{h}: {:?} rect {:?} is not inside the panel {:?}",
                e.key,
                e.rect,
                panel.rect
            );
        }
    }
    assert!(
        els.iter().any(|e| e.key.as_deref() == Some("count-more")),
        "{w}x{h}: the fold is missing"
    );
    let _ = (pw,);
}

#[test]
fn the_expanded_panel_fits_with_margin_for_the_largest_category() {
    for (w, h) in [(1280.0, 720.0), (1024.0, 640.0)] {
        set_expanded(true);
        let mut rt = rune::Runtime::new(
            crate::app::AppState::headless(),
            worst_merged_host,
            (w, h),
            rune::Env::default(),
        );
        rt.frame(0.0);
        assert_expanded_fits(&rt, w, h);
    }
    set_expanded(false);
}

#[test]
fn the_expanded_team_panel_fits_with_margin_for_the_union_of_both_teams() {
    for (w, h) in [(1280.0, 720.0)] {
        set_expanded(true);
        let mut rt = rune::Runtime::new(
            crate::app::AppState::headless(),
            worst_team_host,
            (w, h),
            rune::Env::default(),
        );
        rt.frame(0.0);
        assert_expanded_fits(&rt, w, h);
    }
    set_expanded(false);
}
#[test]
fn the_normal_panel_is_unchanged_by_the_team_split() {
    fn normal_host(s: &crate::app::AppState, cx: &mut rune::Cx<crate::app::AppState>) -> El {
        let _ = s;
        col()
            .key("counts-host")
            .w_full()
            .h_full()
            .child(counts_panel_with(&[(2, 28), (0, 18)], cx.window_size()))
    }
    let mut rt = rune::Runtime::new(
        crate::app::AppState::headless(),
        normal_host,
        (1280.0, 720.0),
        rune::Env::default(),
    );
    rt.frame(0.0);
    let els = rt.elements();
    let rows: Vec<&str> = els
        .iter()
        .filter_map(|e| e.key.as_deref())
        .filter(|k| {
            k.strip_prefix("count-")
                .map(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
        })
        .collect();
    assert_eq!(rows, vec!["count-2", "count-0"]);
    assert_eq!(text_under(&els, "count-2", "count-n"), Some("28"));
    assert_eq!(text_under(&els, "count-0", "count-n"), Some("18"));
    assert!(
        els.iter().all(|e| e
            .key
            .as_deref()
            .map(|k| !k.starts_with("count-team"))
            .unwrap_or(true)),
        "normal panel grew team chrome"
    );
    let panel = els
        .iter()
        .find(|e| e.key.as_deref() == Some("counts"))
        .expect("panel drew");
    let [x, y, w, h] = panel.rect;
    assert_eq!(x, PANEL_INSET, "normal panel left edge moved: {panel:?}");
    assert!(
        (y + h - (720.0 - PANEL_INSET)).abs() <= 0.5,
        "normal panel bottom moved: {panel:?}"
    );
    let _ = (w, h);
}
