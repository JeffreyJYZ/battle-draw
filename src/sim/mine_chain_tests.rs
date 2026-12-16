//! Fail-on-old blast chain-arm tests for the 2026-12-16 Mine change
//! (`c3:11181`, module 615 `T` at `:20104-20108`). All assertions use the old
//! public entry points so the module compiles against the old tree and fails
//! there; the bundle's own numbers are written as literals.

use super::mine_test_util::{CENTRE, body, mine, mine_at, sound_count};
use crate::sim::blasts::apply_mines;
use crate::sim::rng::Rng;
use crate::sim::specials_apply::barrel_death;
use crate::sim::world::World;
use crate::types::Vec2;

#[test]
fn a_blast_arms_a_mine_within_radius_times_1_25_and_it_detonates_later() {
    let mut w = World::new(400.0, 400.0, 1);
    let at = Vec2 {
        x: CENTRE.x + 80.0,
        y: CENTRE.y,
    };
    mine(&mut w, at);
    let i = body(&mut w, "Soldier", at);
    barrel_death(&mut w, CENTRE); // radius 70, chain reach 87.5
    let hp = w.units[i].hp;
    apply_mines(&mut w);
    assert!(
        mine_at(&w, at),
        "the chain-armed mine detonated in one tick"
    );
    assert_eq!(w.units[i].hp, hp, "the chain-armed mine blasted too early");
    assert_eq!(sound_count(&w, "MineArm"), 0, "chain-arm emitted MineArm");
    for _ in 0..20 {
        apply_mines(&mut w);
    }
    assert!(!mine_at(&w, at), "the chain-armed mine never detonated");
    assert!(w.units[i].hp < hp, "the chain-armed mine never blasted");
    assert_eq!(
        sound_count(&w, "MineArm"),
        0,
        "chain-arm emitted MineArm later"
    );
}

#[test]
fn a_mine_beyond_the_chain_radius_is_only_armed_by_contact() {
    let mut w = World::new(400.0, 400.0, 1);
    let at = Vec2 {
        x: CENTRE.x + 95.0,
        y: CENTRE.y,
    };
    mine(&mut w, at);
    let i = body(&mut w, "Soldier", at);
    barrel_death(&mut w, CENTRE); // 95 > 70 * 1.25
    apply_mines(&mut w);
    assert!(
        mine_at(&w, at),
        "a mine outside the chain radius was consumed"
    );
    assert_eq!(
        w.units[i].hp, 1e6,
        "a mine outside the chain radius blasted"
    );
    assert_eq!(
        sound_count(&w, "MineArm"),
        1,
        "contact did not arm the far mine"
    );
    for _ in 0..24 {
        apply_mines(&mut w);
    }
    assert!(!mine_at(&w, at), "the contact-armed mine never detonated");
    assert_eq!(
        sound_count(&w, "MineArm"),
        1,
        "the far mine was armed twice"
    );
}

#[test]
fn chain_arm_rng_order_follows_terrain_order() {
    let (seed, a, b) = (1..10_000u64)
        .find_map(|seed| {
            let mut r = Rng::new(seed);
            let a = r.signed();
            let b = r.signed();
            (a < -0.5 && b > 0.5).then_some((seed, a, b))
        })
        .expect("no seed with a short first draw and a long second draw");
    let short = 0.15 + a * 0.08; // first mine, in [0.07, 0.11)
    let long = 0.15 + b * 0.08; // second mine, in [0.19, 0.23)
    assert!(short < 0.12 && long > 0.18, "seed {seed}: {short} {long}");

    let mut w = World::new(400.0, 400.0, 1);
    let first = Vec2 {
        x: CENTRE.x + 10.0,
        y: CENTRE.y,
    };
    let second = Vec2 {
        x: CENTRE.x + 20.0,
        y: CENTRE.y,
    };
    mine(&mut w, first);
    mine(&mut w, second);
    w.rng = Rng::new(seed);
    barrel_death(&mut w, CENTRE);
    // 8 ticks = 0.133 s: the first draw's short fuse has expired, the second
    // draw's long fuse has not. If the draws were swapped this fails.
    for _ in 0..8 {
        apply_mines(&mut w);
    }
    assert!(
        !mine_at(&w, first),
        "the first mine did not take the short draw"
    );
    assert!(
        mine_at(&w, second),
        "the second mine did not take the long draw"
    );
    for _ in 0..8 {
        apply_mines(&mut w);
    }
    assert!(
        !mine_at(&w, second),
        "the second mine's longer fuse never expired"
    );
}

#[test]
fn chain_arm_delay_uses_the_signed_jitter() {
    for (limit, alpha) in [(4, -0.95), (13, 0.95)] {
        let mut w = World::new(400.0, 400.0, 1);
        let at = Vec2 {
            x: CENTRE.x + 30.0,
            y: CENTRE.y,
        };
        mine(&mut w, at);
        // Find a seed whose first signed draw is near the end we want.
        let seed = (1..10_000u64)
            .find(|&seed| {
                let mut r = Rng::new(seed);
                let s = r.signed();
                if alpha < 0.0 { s < alpha } else { s > alpha }
            })
            .expect("no seed for the jitter bound");
        w.rng = Rng::new(seed);
        barrel_death(&mut w, CENTRE);
        for _ in 0..limit {
            apply_mines(&mut w);
        }
        assert!(
            mine_at(&w, at),
            "the {alpha} jitter detonated before its delay"
        );
        for _ in 0..3 {
            apply_mines(&mut w);
        }
        assert!(!mine_at(&w, at), "the {alpha} jitter never detonated");
    }
}
