//! The allocation gate: after warmup a frame must not allocate, counting or quiet.

use super::Effects;
use crate::sim::world::World;
use crate::test_alloc;

#[test]
fn a_frame_allocates_nothing_after_warmup() {
    let mut e = Effects::new();
    let mut w = World::new(1280.0, 720.0, 1);
    let sounds = crate::audio::Events::new();
    // Warm every pool so the measurement is steady state, not first touch.
    for _ in 0..4 {
        e.update(&w, &sounds);
        e.particles
            .spawn(10.0, 10.0, 0.0, 0.0, 2.0, 0.4, super::Puff::Dust);
    }
    let before = test_alloc::count();
    test_alloc::arm(true);
    for _ in 0..10 {
        w.time += 1.0 / 60.0;
        e.update(&w, &sounds);
    }
    // A hit frame: the ring has an event and a unit's health drops.
    let mut loud = crate::audio::Events::new();
    for _ in 0..5 {
        loud.emit(crate::audio::Sfx::MeleeHit, 1.0);
        w.time += 1.0 / 60.0;
        e.update(&w, &loud);
    }
    test_alloc::arm(false);
    assert_eq!(test_alloc::count() - before, 0, "a frame allocated");
}
