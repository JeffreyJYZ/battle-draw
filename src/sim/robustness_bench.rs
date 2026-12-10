//! Cost of the crowded round the deterministic shims are judged on.
//!
//! `cargo test --release --lib termination_bench -- --ignored --nocapture`
//! prints one line: milliseconds per simulation frame at the seed-0 field of
//! `battles_terminate`, 3204 units, which is the crowd the shim's per-tick cost
//! matters at.

use super::harness::{DT, Rush, drawing};
use crate::sim::battle::Battle;

/// Warm-up ticks before timing, so the grid and the target slots are settled.
const WARMUP: u32 = 30;
/// Frames measured. Seed 0 ends at about 2725 ticks, so this stays inside the
/// fight on every platform rather than timing a finished round.
const FRAMES: u32 = 600;

#[test]
#[ignore]
fn termination_bench() {
    use std::time::Instant;
    let mut r = Rush(0x7e12);
    let left = drawing(&mut r, 12, 120.0, 0);
    let right = drawing(&mut r, 12, 120.0, 0);
    let mut b = Battle::new_normal(&left, &right, 0);
    b.started = true;
    let units = b.world.units.len();
    for _ in 0..WARMUP {
        b.tick(DT);
    }
    let t = Instant::now();
    for _ in 0..FRAMES {
        b.tick(DT);
    }
    let ms = t.elapsed().as_secs_f64() * 1e3 / f64::from(FRAMES);
    println!(
        "ROUND BENCH {units} units, {FRAMES} frames: {ms:.3} ms per frame · {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
}
