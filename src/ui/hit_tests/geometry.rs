//! Where controls sit, where their edges fall, and what a click on the space around them does.

use super::support::*;
use crate::app::AppState;
use crate::ui::layout;
use crate::ui::palette::TAB_LABELS;

/// Every control's painted box is the box the layout gives it, at every size.
#[test]
fn every_control_paints_its_laid_out_box() {
    for size in SIZES {
        let rt = runtime(AppState::headless(), size);
        let panel = layout::panel_rect(size);
        assert!(close(rect(&rt, "palette"), panel));
        for (i, r) in layout::tab_rects(panel, &TAB_LABELS).iter().enumerate() {
            assert!(
                close(rect(&rt, &format!("tab-{i}")), *r),
                "tab {i} at {size:?}"
            );
        }
        for (i, r) in layout::chip_rects(panel, 8).iter().enumerate() {
            assert!(
                close(rect(&rt, &format!("chip-{i}")), *r),
                "chip {i} at {size:?}"
            );
        }
        assert!(close(rect(&rt, "team-toggle"), layout::toggle_rect(size)));
        for (i, name) in ["erase", "clear", "bars", "sound"].iter().enumerate() {
            assert!(close(
                rect(&rt, &format!("icon-{name}")),
                layout::icon_rects(size)[i]
            ));
        }
    }
}

/// Half-open edges: the last pixel inside hits, the exact trailing edge does not, and the gap
/// beside a control is never its neighbour.
#[test]
fn a_boundary_click_stays_on_its_own_side() {
    for size in SIZES {
        let rt = runtime(AppState::headless(), size);
        let (c0, c1) = (rect(&rt, "chip-0"), rect(&rt, "chip-1"));
        let y = c0[1] + c0[3] * 0.5;
        assert_eq!(target(&rt, c0[0], y).as_deref(), Some("chip-0"));
        assert_eq!(
            target(&rt, c0[0] + c0[2] - 0.01, y).as_deref(),
            Some("chip-0")
        );
        assert!(
            !target(&rt, c0[0] + c0[2], y).is_some_and(|k| k.starts_with("chip-")),
            "trailing edge belongs to no chip"
        );
        assert!(
            !target(&rt, c0[0] + c0[2] + 4.0, y).is_some_and(|k| k.starts_with("chip-")),
            "the gap is not the neighbour"
        );
        assert_eq!(target(&rt, c1[0], y).as_deref(), Some("chip-1"));

        let (t0, t1) = (rect(&rt, "tab-0"), rect(&rt, "tab-1"));
        let y = t0[1] + t0[3] * 0.5;
        assert_eq!(
            target(&rt, t0[0] + t0[2] - 0.01, y).as_deref(),
            Some("tab-0")
        );
        assert!(!target(&rt, t0[0] + t0[2], y).is_some_and(|k| k.starts_with("tab-")));
        assert_eq!(target(&rt, t1[0], y).as_deref(), Some("tab-1"));

        let g = rect(&rt, "team-toggle");
        let (x, y) = center(g);
        assert_eq!(target(&rt, g[0], y).as_deref(), Some("team-toggle"));
        assert_eq!(
            target(&rt, g[0] + g[2] - 0.01, y).as_deref(),
            Some("team-toggle")
        );
        assert_ne!(target(&rt, g[0] + g[2], y).as_deref(), Some("team-toggle"));
        assert_eq!(target(&rt, x, g[1]).as_deref(), Some("team-toggle"));
        assert_ne!(target(&rt, x, g[1] - 0.01).as_deref(), Some("team-toggle"));
        assert_ne!(target(&rt, x, g[1] + g[3]).as_deref(), Some("team-toggle"));

        let e = rect(&rt, "icon-erase");
        assert_eq!(
            target(&rt, e[0] + e[2], e[1] + 1.0).as_deref(),
            Some("topbar")
        );
    }
}

/// Anything floating over the canvas takes its own click before the canvas does.
#[test]
fn floating_controls_take_the_click_before_the_canvas() {
    for size in SIZES {
        let editor = runtime(AppState::headless(), size);
        for key in [
            "chip-0",
            "chip-7",
            "tab-0",
            "tab-3",
            "team-toggle",
            "icon-erase",
            "icon-clear",
        ] {
            let (x, y) = center(rect(&editor, key));
            assert_eq!(
                target(&editor, x, y).as_deref(),
                Some(key),
                "{key} at {size:?}"
            );
        }
        let battle = runtime(battle_state(true), size);
        for key in ["start", "icon-pause", "icon-sound"] {
            let (x, y) = center(rect(&battle, key));
            assert_eq!(
                target(&battle, x, y).as_deref(),
                Some(key),
                "{key} at {size:?}"
            );
        }
        let result = runtime(result_state(), size);
        for key in ["result-action-New battle", "result-action-Close"] {
            let (x, y) = center(rect(&result, key));
            assert_eq!(
                target(&result, x, y).as_deref(),
                Some(key),
                "{key} at {size:?}"
            );
        }
    }
}

/// A click on bare canvas draws (its own job) but selects nothing and toggles nothing.
#[test]
fn empty_canvas_neither_selects_nor_toggles() {
    let mut rt = runtime(AppState::headless(), REF);
    assert_eq!(target(&rt, 640.0, 300.0).as_deref(), Some("canvas"));
    click(&mut rt, 640.0, 300.0);
    let e = &rt.state.editor;
    assert_eq!(
        (e.selected_brush, e.tab_index, e.team_battle, e.erase_mode),
        (0, 0, false, false)
    );
    assert_eq!(
        e.drawing.strokes.len(),
        1,
        "the canvas itself draws one stroke"
    );
}

/// The opaque palette panel stops presses: its padding and the gaps between chips are not
/// canvas.
#[test]
fn the_palette_panel_is_opaque_to_the_canvas() {
    let mut rt = runtime(AppState::headless(), REF);
    let p = layout::panel_rect(REF);
    for (x, y) in [
        (p[0] + 3.0, p[1] + p[3] - 3.0),
        (p[0] + 7.0 + 42.0 + 4.0, p[1] + 8.0 + 20.0 + 9.0 + 19.0),
    ] {
        assert_eq!(
            target(&rt, x, y).as_deref(),
            Some("palette"),
            "({x},{y}) falls through"
        );
        click(&mut rt, x, y);
        assert!(
            rt.state.editor.drawing.strokes.is_empty(),
            "a panel click drew under it"
        );
    }
}
