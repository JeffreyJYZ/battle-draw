//! Production pins for the Flamethrower's spawn init
//! (`c3e6031.pretty.js:4808-4811`): `0.3 * rng.next()` per Flamethrower in
//! spawn order, appended after every other brush's draws.

use super::flame_init;
use crate::sim::battle::Battle;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::rng::Rng;
use crate::sim::world::{World, mk_unit};
use crate::types::{Drawing, Stroke, Vec2};

#[test]
fn flamethrower_init_draws_point_three_times_next_in_spawn_order() {
    let seed = 0x5eed_1234;
    let mut w = World::new(600.0, 400.0, seed);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        0,
        index_of("Soldier"),
        Vec2 { x: 150.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        2,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 200.0, y: 100.0 },
    ));
    flame_init(&mut w);
    let mut expect = Rng::new(seed);
    let first = 0.3 * expect.next_f32();
    let second = 0.3 * expect.next_f32();
    assert_eq!(w.units[0].cooldown, first, "first Flamethrower draw");
    assert_eq!(w.units[1].cooldown, 0.0, "a Soldier drew an init");
    assert_eq!(w.units[2].cooldown, second, "second Flamethrower draw");
    assert!((0.0..0.3).contains(&first), "0.3 * next() is in [0, 0.3)");
    assert_eq!(w.rng.next_f32(), expect.next_f32(), "more than two draws");
}

#[test]
fn a_spawned_flamethrower_starts_with_its_init_cooldown() {
    let left = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 200.0, y: 300.0 }, Vec2 { x: 200.0, y: 360.0 }],
            width: 10.0,
            brush: index_of("Flamethrower") as u32,
        }],
    };
    let b = Battle::new_normal(&left, &Drawing::default(), 9);
    let mut seen = 0;
    for u in &b.world.units {
        if UNIT_DEFS[u.def].name == "Flamethrower" {
            seen += 1;
            assert!(
                u.cooldown > 0.0 && u.cooldown < 0.3,
                "spawn cooldown {}",
                u.cooldown
            );
        }
    }
    assert!(seen > 0, "the drawing spawned no Flamethrower");
}
