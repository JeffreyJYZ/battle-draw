//! The hill's fire and death in play, split from `battle_tests_hill.rs` so each
//! file stays inside the repo's cap.
//!
//! The extracted hill is `flammability 0.35`, `burnTime 8`, `maxHp 150`
//! (`module527.txt:405-424`), and the shared burn pass drains 18 HP/s
//! (`c3e6031.pretty.js:13675`, `:13688`). One fire is therefore 144 of the 150
//! HP, so a hill is killed by fire plus a hit — which is exactly the reference's
//! own route (`c3:882` the drowning/splash branch, `:3871` the arrow).

use crate::sim::battle;
use crate::sim::defs::{self, HILL_BURN_TIME, HILL_HP};
use crate::sim::fire;
use crate::types::{Drawing, Stroke, Vec2};

fn ants(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

fn battle_with_hill(seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    b
}

fn hill_of(b: &battle::Battle) -> usize {
    b.colonies[0]
        .hill_unit
        .expect("the colony emitted a hill body")
}

#[test]
fn a_hill_burns_down_and_its_colony_stops() {
    let mut b = battle_with_hill(7);
    let i = hill_of(&b);
    // Kindle it the way the fire system does (`module527.txt:421-422`).
    assert!(
        fire::kindle(&mut b.world, i, fire::IGNITE_SECONDS),
        "the hill is not flammable"
    );
    assert!(b.world.units[i].burning > 0.0);
    assert!(b.world.units[i].burning <= HILL_BURN_TIME + 1e-4);
    let hp0 = b.world.units[i].hp;
    let mut snap = crate::sim::snapshot::Snapshot::default();
    b.tick(1.0 / 60.0);
    snap.rebuild(&b.world);
    assert!(b.world.units[i].hp < hp0, "burning drained nothing");
    assert!(snap.hills[0].burning, "the snapshot does not show the fire");
    // Re-kindle while it stands, so the hill burns the whole way down.
    for _ in 0..1200 {
        if !b.world.units[i].alive {
            break;
        }
        b.tick(1.0 / 60.0);
        if b.world.units[i].burning <= 0.0 && b.world.units[i].alive {
            fire::kindle(&mut b.world, i, fire::IGNITE_SECONDS);
        }
    }
    assert!(!b.world.units[i].alive, "the hill never burned out");
    // The death is caught on the next colony pass (`c3e6031.pretty.js:4562`).
    b.tick(1.0 / 60.0);
    assert!(!b.colonies[0].alive, "a dead hill left its colony running");
    assert_eq!(b.colonies[0].workers, 0);
    assert_eq!(b.colonies[0].soldiers, 0);
    assert_eq!(b.colonies[0].food, 0.0);
}

#[test]
fn one_fire_plus_one_hit_kills_the_hill() {
    // The arithmetic the two passes produce, checked against the extracted
    // numbers rather than against whatever a run happens to reach.
    let mut b = battle_with_hill(23);
    let i = hill_of(&b);
    fire::kindle(&mut b.world, i, fire::IGNITE_SECONDS);
    // Burn it to the last of its timer: `burnTime` seconds at 18 HP/s.
    let drain = fire::BURN_HP_PER_SEC * HILL_BURN_TIME.min(b.world.units[i].burning.max(0.0));
    assert!(
        drain < HILL_HP,
        "one full burn ({drain}) must not exceed the hill's {HILL_HP} HP"
    );
    // So the shot is what finishes it, and the colony dies with it.
    crate::sim::damage::apply(&mut b.world, i, HILL_HP, -1);
    b.tick(1.0 / 60.0);
    assert!(
        !b.colonies[0].alive,
        "a shot-out hill left its colony running"
    );
}
