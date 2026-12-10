//! The leap at crowd size: 1000 Dragons, long enough for most of them to leap
//! and land several times, so the per-tick cost is measured on the real path.

use crate::sim::fmath::Det;
use crate::sim::{battle, world};
use crate::types::{Drawing, Vec2};
use std::time::Instant;

#[test]
#[ignore]
fn bench_dragon_1000() {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 1);
    let dragon = crate::sim::defs::index_of("Dragon");
    for i in 0..1000u32 {
        let mut u = world::mk_unit(
            i,
            if i % 2 == 0 { 0 } else { 1 },
            dragon,
            Vec2 {
                x: ((i as f32) * 0.61).det_fmod(1280.0),
                y: ((i as f32) * 0.37).det_fmod(720.0),
            },
        );
        u.id = i;
        b.world.units.push(u);
    }
    let t = Instant::now();
    for _ in 0..300 {
        b.tick_force(1.0 / 60.0);
    }
    println!("BENCH DRAGON 1000x300: {:?}", t.elapsed());
}
