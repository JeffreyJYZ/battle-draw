//! Bundle `fields.decay(w.a)` runs after every registered system
//! (`c3e6031.pretty.js:6843-6844`), so a splat raised during the tick is
//! decayed once at that tick's end. `Battle::tick` calls it after all systems,
//! not before perception.

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

fn panicking_battle() -> (Battle, Vec2) {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 1);
    let at = Vec2 { x: 200.0, y: 300.0 };
    let i = b.world.units.len();
    let mut u = mk_unit(i as u32, 0, index_of("Soldier"), at);
    u.morale = 0.0;
    u.bravery = 1.0;
    u.next_think = 999;
    u.state = state::IDLE;
    b.world.units.push(u);
    b.started = true;
    (b, at)
}

#[test]
fn a_panic_splat_is_decayed_at_the_end_of_its_own_tick() {
    // dt = 0 leaves the same tick's panic splat undecayed, giving the splat
    // field itself without depending on its amount.
    let (mut reference, at) = panicking_battle();
    reference.tick(0.0);
    assert_eq!(
        reference.world.units[0].state,
        state::FLEE,
        "unit did not break"
    );
    let raw = reference.world.records.fear.sample(0, at.x, at.y);
    assert!(raw > 0.0, "the panic splat never landed");
    let dt = 1.0f32;
    let mut expected = reference.world.records.fear.clone();
    expected.decay(dt);
    let (mut b, _) = panicking_battle();
    b.tick(dt);
    assert_eq!(b.world.units[0].state, state::FLEE);
    let got = b.world.records.fear.sample(0, at.x, at.y);
    let want = expected.sample(0, at.x, at.y);
    assert!(
        (got - want).abs() < 1e-6,
        "the tick's splat was not decayed before the tick ended: got {got}, want {want}"
    );
}
