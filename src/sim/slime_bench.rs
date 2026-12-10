//! The leap at crowd size: 2000 Slimes, long enough for every one to hop several
//! times, so the per-tick cost is measured on the real path.

use super::*;
use crate::sim::fmath::Det;
use crate::sim::{battle, world};
use crate::types::{Drawing, Vec2};
use std::time::Instant;

#[test]
#[ignore]
fn bench_slime_2000() {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 1);
    let slime = crate::sim::defs::index_of("Slime");
    for i in 0..2000u32 {
        let mut u = world::mk_unit(
            i,
            if i % 2 == 0 { 0 } else { 1 },
            slime,
            Vec2 {
                x: ((i as f32) * 0.61).det_fmod(1280.0),
                y: ((i as f32) * 0.37).det_fmod(720.0),
            },
        );
        u.id = i;
        b.world.units.push(u);
    }
    let t = Instant::now();
    for _ in 0..900 {
        b.tick_force(1.0 / 60.0);
    }
    println!("BENCH SLIME 2000x900: {:?}", t.elapsed());
}
