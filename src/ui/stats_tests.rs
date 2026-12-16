//! The `#stats` block: its lines, its metres, and its toggle.

use super::*;
use crate::app::AppState;
use crate::demo;
use crate::types::{Drawing, Stroke, Vec2};

fn stroke(x0: f32, x1: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y: 300.0 }, Vec2 { x: x1, y: 300.0 }],
        width: 12.0,
        brush: 0,
    }
}

fn battle() -> Battle {
    let d = Drawing {
        strokes: vec![stroke(200.0, 460.0)],
    };
    Battle::new_normal(&d, &Drawing::default(), 3)
}

#[test]
fn the_block_prints_the_reference_lines_it_can_measure() {
    let b = battle();
    let mut st = Stats::new();
    st.sample_frame(1.0 / 60.0);
    let lines = lines(&b, &st);
    assert_eq!(lines.len(), 5, "five measured lines");
    assert!(lines[0].contains(" fps  tick "), "{}", lines[0]);
    assert!(lines[0].ends_with(" ms"), "{}", lines[0]);
    assert!(lines[1].starts_with("units "), "{}", lines[1]);
    assert!(lines[1].contains("soldiers "), "{}", lines[1]);
    assert!(lines[2].starts_with("bullets 0  draw "), "{}", lines[2]);
    // The old "three lines" comment was stale: the block prints five, as the bundle does
    // (`c3:10481-10497`). Pin both trailing prefixes (2026-12-16).
    assert!(lines[3].starts_with("shots "), "{}", lines[3]);
    assert!(lines[4].starts_with("infected "), "{}", lines[4]);
}

#[test]
fn the_unit_line_counts_the_living() {
    let mut b = battle();
    let alive = b.world.units.iter().filter(|u| u.alive).count();
    let st = Stats::new();
    let units = lines(&b, &st)[1].clone();
    assert!(units.starts_with(&format!("units {alive}  (")), "{units}");
    for u in b.world.units.iter_mut() {
        u.alive = false;
    }
    assert!(
        lines(&b, &st)[1].starts_with("units 0  ("),
        "an empty field"
    );
}

#[test]
fn the_toggle_flips_the_block_both_ways() {
    let mut st = Stats::new();
    assert!(!st.open(), "the block starts hidden, as `statsText` does");
    st.toggle();
    assert!(st.open());
    st.toggle();
    assert!(!st.open());
}

#[test]
fn the_frame_metre_smooths_with_the_reference_weight() {
    let mut st = Stats::new();
    // At rest the reference names 59.88 fps (1e3 / 16.7).
    assert!((st.frame_ms() - 16.7).abs() < 1e-3, "16.7 ms at rest");
    assert!(
        (st.fps() - 59.880239520958085).abs() < 1e-3,
        "got {}",
        st.fps()
    );
    st.sample_frame(0.020);
    let want = 16.7 + 0.05 * (20.0 - 16.7);
    assert!((st.frame_ms() - want).abs() < 1e-4, "got {}", st.frame_ms());
    // Independent of fps()'s own definition: 1e3 / 16.8665.
    assert!(
        (st.fps() - 59.29439667951379).abs() < 1e-3,
        "got {}",
        st.fps()
    );
}

#[test]
fn the_tick_metre_is_the_same_average() {
    let mut st = Stats::new();
    assert_eq!(st.tick_ms(), 0.0, "no tick has run yet");
    st.sample_tick(4.0);
    assert!((st.tick_ms() - 0.2).abs() < 1e-4, "got {}", st.tick_ms());
    st.sample_tick(4.0);
    assert!(st.tick_ms() > 0.2 && st.tick_ms() < 4.0);
}

#[test]
fn the_stats_block_draws_the_frame_instance_count() {
    let mut state = AppState::headless();
    demo::scene_stats(&mut state);
    let battle = state.battle.as_ref().expect("scene_stats made a battle");
    let drawn = state.editor.debug_stats.drawn();
    assert!(drawn > 0, "drawn must come from the render path");
    let units = battle.world.units.len();
    assert!(
        drawn > units,
        "drawn {drawn} must exceed the unit count {units}"
    );
    let lines = lines(battle, &state.editor.debug_stats);
    assert!(lines[2].starts_with("bullets "), "{}", lines[2]);
    assert!(
        lines[2].contains(&format!("draw {drawn}")),
        "line and value drifted: {} vs {drawn}",
        lines[2]
    );
}
