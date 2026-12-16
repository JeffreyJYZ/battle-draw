//! Raised slots and the remaining-meat factor the falling body paints with.
//!
//! Two bundle rules that the effects pipeline used to miss: `writeBody` is gated by
//! `0 === d.raised[s]` (`c3e6031.pretty.js:27206`), and its alpha carries `(0.3 + 0.7*H)` with
//! `H` falling as ants feed (`:27633-27636`).

use super::*;

fn duel() -> crate::sim::world::World {
    let mut w = crate::sim::world::World::new(1280.0, 720.0, 1);
    let mut a = crate::sim::world::mk_unit(0, 0, 0, crate::types::Vec2 { x: 300.0, y: 300.0 });
    a.max_hp = 100.0;
    a.hp = 100.0;
    w.units.push(a);
    w.units.push(a);
    w.units[1].id = 1;
    w
}

/// A risen unit that later dies paints no body and no ghost: the bundle's `raised` gate sits in
/// front of both (`:27206`, `:27208`). A normal death beside it still paints one.
#[test]
fn a_raised_unit_that_dies_leaves_no_death_effect() {
    let mut e = Effects::new();
    let mut w = duel();
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime

    w.units[0].corpse.raised = true;
    w.units[0].alive = false;
    w.units[0].hp = 0.0;
    w.units[1].alive = false;
    w.units[1].hp = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    assert_eq!(e.pops.len(), 1, "the raised slot painted a body or a ghost");
    assert_eq!(
        e.pops.iter().next().expect("the normal death").corpse,
        Some(1),
        "the pop came from the wrong slot"
    );
}

/// The death pop carries the corpse's remaining meat fraction and follows it as haulers bank the
/// body, so the painted alpha is the bundle's product rather than the timing factor alone.
#[test]
fn a_death_publishes_and_refreshes_the_meat_fraction() {
    let mut e = Effects::new();
    let mut w = duel();
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime

    w.units[1].corpse.meat = 0.5;
    w.units[1].alive = false;
    w.units[1].hp = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    let pop = e.pops.iter().next().expect("a death left no pop");
    assert_eq!(pop.meat, 0.5, "a half-eaten corpse was published as fresh");
    let faded_half = super::body::fade(pop.age, pop.meat);

    w.units[1].corpse.eaten = true;
    w.units[1].corpse.meat = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    let pop = e.pops.iter().next().expect("the pop expired");
    assert_eq!(pop.meat, 0.0, "the banked corpse kept its meat fraction");
    let faded_eaten = super::body::fade(pop.age, pop.meat);
    assert!(
        faded_eaten < faded_half,
        "an eaten corpse painted as bright as a half-eaten one"
    );
}
