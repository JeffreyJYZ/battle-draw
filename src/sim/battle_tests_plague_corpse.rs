//! Corpse side effects through `Battle::tick`: the extracted `se` bank also
//! hands the colony a plague window and sets the hauler alight when the body it
//! ate was sick and burning (`c3e6031.pretty.js:4419-4428`).

use crate::sim::battle;
use crate::sim::defs;
use crate::sim::world::mk_unit;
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

#[test]
fn a_plague_corpse_infects_the_colony_and_ignites_the_hauler() {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), 29);
    b.started = true;
    let hill = b.colonies[0].hill;
    let corpse = b.world.units.len();
    let mut body = mk_unit(
        corpse as u32,
        1,
        defs::index_of("Boar"),
        Vec2 {
            x: hill.x + 80.0,
            y: hill.y,
        },
    );
    body.alive = false;
    body.hp = 0.0;
    // The extracted `status & Sick` and `status & Burning` bits.
    body.plague = 10.0;
    body.burning = 5.0;
    b.world.units.push(body);

    let mut hauler = None;
    let mut eaten = false;
    for _ in 0..1800 {
        if let Some(&(_, a)) = b.colonies[0].hauls.first() {
            hauler = Some(a);
        }
        b.tick(1.0 / 60.0);
        if b.world.units[corpse].corpse.eaten {
            eaten = true;
            break;
        }
    }
    assert!(eaten, "no ant ever banked the corpse");
    let ant = hauler.expect("no hauler was ever recorded");
    assert!(
        b.colonies[0].plague > 0.0,
        "a sick corpse did not set the colony's plague window"
    );
    assert!(
        b.world.units[ant].burning > 0.0,
        "the hauler of a burning corpse was not ignited"
    );
}
