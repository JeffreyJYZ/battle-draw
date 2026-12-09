//! Stats-line counters: the `#stats` block's last two lines.

use crate::app::{self, AppState};
use crate::sim::battle::Battle;
use crate::types::{Drawing, Stroke, Vec2};
use crate::ui::stats::Stats;
use rune::{Env, Runtime};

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
fn the_counters_start_at_zero() {
    let b = battle();
    assert_eq!(b.world.stats.shots, 0);
    assert_eq!(b.world.stats.hits, 0);
    assert_eq!(b.world.stats.impacts, 0);
    assert_eq!(b.world.stats.infections, 0);
    assert_eq!(b.world.stats.turned, 0);
    assert_eq!(b.world.stats.ignitions, 0);
}

#[test]
fn the_stats_block_prints_five_lines() {
    use crate::ui::stats::lines;
    let b = battle();
    let st = Stats::new();
    let l = lines(&b, &st);
    assert_eq!(l.len(), 5);
    assert!(l[3].starts_with("shots "), "{}", l[3]);
    assert!(l[4].starts_with("infected "), "{}", l[4]);
}

