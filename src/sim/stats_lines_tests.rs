//! Stats-line counters: the `#stats` block's last two lines.

use crate::sim::battle::Battle;
use crate::types::{Drawing, Stroke, Vec2};
use crate::ui::stats::Stats;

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
fn an_infection_increments_only_the_matching_counter() {
    use super::plague;
    use super::world::World;
    let mut w = World::new(1280.0, 720.0, 11);
    let i = {
        let def = crate::sim::defs::index_of("Soldier");
        let u = crate::sim::world::mk_unit(
            w.units.len() as u32,
            0,
            def,
            crate::types::Vec2 { x: 100.0, y: 100.0 },
        );
        w.units.push(u);
        w.units.len() - 1
    };
    let before_infections = w.stats.infections;
    let before_shots = w.stats.shots;
    assert!(plague::infect(&mut w, i), "the soldier is infectable");
    assert_eq!(
        w.stats.infections,
        before_infections + 1,
        "infection counted"
    );
    assert_eq!(w.stats.shots, before_shots, "shots untouched");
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
