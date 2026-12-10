//! The palette and bottom pills: every chip, every tab and the team toggle.

use super::support::*;
use crate::app::AppState;
use crate::ui::palette;
use crate::ui::theme as t;

/// All 29 chips: the click selects that exact brush, exactly one ring follows it, and the
/// slot after the last chip is not a chip.
#[test]
fn every_chip_selects_its_own_brush_and_the_ring_follows() {
    for size in SIZES {
        let mut rt = runtime(AppState::headless(), size);
        let laid_panel = crate::ui::layout::panel_rect(size);
        for tab in 0..4 {
            click_key(&mut rt, &format!("tab-{tab}"));
            let brushes = palette::brushes_for_tab(tab);
            for brush in &brushes {
                let key = format!("chip-{}", brush.id.0);
                let (x, y) = center(rect(&rt, &key));
                assert_eq!(target(&rt, x, y).as_deref(), Some(key.as_str()));
                click(&mut rt, x, y);
                settle(&mut rt);
                assert_eq!(rt.state.editor.selected_brush, brush.id.0 as usize);
                let els = rt.elements();
                let ring: Vec<&str> = els
                    .iter()
                    .filter(|e| {
                        is_chip(e) && e.border_color == Some(t::palette().chip_selected_border)
                    })
                    .filter_map(|e| e.key.as_deref())
                    .collect();
                assert_eq!(ring, vec![key.as_str()], "the ring is not on {key}");
                assert_eq!(info(&els, &key).label.as_deref(), Some(brush.name));
            }
            let laid = crate::ui::layout::chip_rects(laid_panel, brushes.len());
            let after = laid[brushes.len() - 1];
            let (x, y) = (after[0] + after[2] + 4.0, after[1] + after[3] * 0.5);
            assert!(!target(&rt, x, y).is_some_and(|k| k.starts_with("chip-")));
            let before = rt.state.editor.selected_brush;
            click(&mut rt, x, y);
            assert_eq!(
                rt.state.editor.selected_brush, before,
                "an empty slot selected a chip"
            );
        }
    }
}

/// Each tab opens its own row, its own marker lights, and re-clicking the active tab changes
/// nothing.
#[test]
fn each_tab_switches_its_own_panel_and_the_marker_follows() {
    for size in SIZES {
        let mut rt = runtime(AppState::headless(), size);
        for tab in 0..4 {
            let key = format!("tab-{tab}");
            click_key(&mut rt, &key);
            settle(&mut rt);
            assert_eq!(rt.state.editor.tab_index, tab);
            let els = rt.elements();
            let active: Vec<&str> = els
                .iter()
                .filter(|e| {
                    e.key
                        .as_deref()
                        .and_then(|k| k.strip_prefix("tab-"))
                        .is_some_and(|n| n.parse::<usize>().is_ok())
                        && e.fill == t::palette().chip_selected
                })
                .filter_map(|e| e.key.as_deref())
                .collect();
            assert_eq!(active, vec![key.as_str()]);
            let labels: Vec<&str> = els
                .iter()
                .filter(|e| is_chip(e))
                .filter_map(|e| e.label.as_deref())
                .collect();
            let want: Vec<&str> = palette::brushes_for_tab(tab)
                .iter()
                .map(|b| b.name)
                .collect();
            assert_eq!(labels, want, "tab {tab} shows another row");
            let before = (
                rt.state.editor.selected_brush,
                rt.state.editor.team_battle,
                rt.state.editor.erase_mode,
                rt.state.editor.drawing.strokes.len(),
            );
            click_key(&mut rt, &key);
            assert_eq!(rt.state.editor.tab_index, tab);
            assert_eq!(
                before,
                (
                    rt.state.editor.selected_brush,
                    rt.state.editor.team_battle,
                    rt.state.editor.erase_mode,
                    rt.state.editor.drawing.strokes.len(),
                ),
                "re-clicking the active tab changed state"
            );
        }
    }
}

/// The toggle flips once per click both ways and never touches the drawing: the reference
/// clears its sim on entry (`c3:10412`), which spawns again from the same canvas drawing, so a
/// player toggling team mode keeps every stroke they drew.
#[test]
fn team_toggle_flips_once_and_keeps_the_drawing() {
    let mut rt = live(AppState::headless(), REF);
    rt.state.editor.drawing.strokes.push(stroke());
    let (x, y) = center(rect(&rt, "toggle-track"));
    click(&mut rt, x, y);
    settle(&mut rt);
    assert!(rt.state.editor.team_battle);
    assert!(rt.state.team_applied);
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        1,
        "entering team mode kept every stroke"
    );
    let els = rt.elements();
    let track = info(&els, "toggle-track");
    assert_eq!(track.fill, t::palette().track_on);
    let travel = t::TOGGLE_TRACK_W - t::TOGGLE_KNOB - 2.0;
    assert!((info(&els, "toggle-knob").rect[0] - track.rect[0] - travel).abs() < 1e-3);

    rt.state.editor.drawing.strokes.push(stroke());
    let (x, y) = center(rect(&rt, "team-toggle"));
    click(&mut rt, x, y);
    settle(&mut rt);
    assert!(!rt.state.editor.team_battle);
    assert!(!rt.state.team_applied);
    assert_eq!(
        rt.state.editor.drawing.strokes.len(),
        2,
        "leaving team mode keeps the drawing too"
    );
    let els = rt.elements();
    assert_eq!(info(&els, "toggle-track").fill, t::palette().track_off);
    assert!(
        (info(&els, "toggle-knob").rect[0] - info(&els, "toggle-track").rect[0] - 2.0).abs() < 1e-3
    );

    let b = rect(&rt, "team-toggle");
    click(&mut rt, b[0] + b[2] - 0.5, b[1] + b[3] * 0.5);
    assert!(
        rt.state.editor.team_battle,
        "the far edge flipped once, not twice"
    );
}
