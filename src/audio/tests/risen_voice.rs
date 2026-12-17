//! A raised unit's Strike and Death resolve through `risenFrom` to the corpse
//! brush (`c3e6031.pretty.js:7446`), while the undead branch stays with the
//! risen unit. These drive `sim::voices::who()` into the real mixer route.

use super::catalog::Event;
use super::mixer::Mixer;
use super::source::{Brush, Who};
use super::voice::Voice;
use crate::sim::defs::index_of;
use crate::sim::voices::who;
use crate::sim::world::mk_unit;
use crate::types::Vec2;

/// A template risen unit: its `def` is Zombie, its base is `base`.
fn risen_who(base: &str) -> Who {
    let mut u = mk_unit(0, 0, index_of("Zombie"), Vec2 { x: 0.0, y: 0.0 });
    u.risen_from = Some(index_of(base));
    u.undead = true;
    who(&u)
}

/// A keep-kind risen unit: its `def` already is the base brush.
fn kept_who(base: &str) -> Who {
    let mut u = mk_unit(0, 0, index_of(base), Vec2 { x: 0.0, y: 0.0 });
    u.risen_from = Some(index_of(base));
    u.undead = true;
    who(&u)
}

fn plain_who(def: &str) -> Who {
    who(&mk_unit(0, 0, index_of(def), Vec2 { x: 0.0, y: 0.0 }))
}

/// Play one routed event and return the named voices the mixer started.
fn routed(event: Event, who: Who, size: f32, random: f32) -> Vec<Voice> {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, who, size, 0.0, 1280.0, random);
    m.started_voices()
        .iter()
        .map(|v| v.voice.expect("a named voice"))
        .collect()
}

/// The loud gap from the audit: a raised template Giant used to strike and die
/// with the zombie voices because `who()` read its Zombie `def` (`:7446`).
#[test]
fn raised_template_giant_strikes_and_dies_as_a_giant() {
    let risen = risen_who("Giant");
    assert_eq!(
        risen.brush,
        Brush::Giant,
        "who() must resolve risenFrom for the sound arms"
    );
    assert!(risen.undead, "the undead flag stays with the risen unit");
    assert_eq!(
        routed(Event::Strike, risen, 1.0, 0.5),
        vec![Voice::ApeSmash, Voice::Club],
        "a raised Giant's strike is ape-smash + club, not zombie-bite"
    );
    assert!(
        routed(Event::Death, risen, 1.0, 0.0).is_empty(),
        "Giant death is smash + giant, both empty banks, not a zombie call"
    );
}

/// The unraised Zombie is the contrast case: it still uses the zombie rows.
#[test]
fn unraised_zombie_keeps_zombie_voices() {
    let z = plain_who("Zombie");
    assert_eq!(z.brush, Brush::Zombie);
    assert_eq!(routed(Event::Strike, z, 1.0, 0.5), vec![Voice::ZombieBite]);
    // The mixer starts voices by priority, so compare membership, not order.
    let death = routed(Event::Death, z, 1.0, 0.0);
    assert_eq!(death.len(), 2, "zombie death is the base plus its call");
    assert!(death.contains(&Voice::Death));
    assert!(
        death.contains(&Voice::Zombie),
        "the zombie call is the audible contrast to a Giant death"
    );
}

/// A keep-kind risen Boar already carries the base as its def, so resolving
/// through risenFrom cannot change its voice.
#[test]
fn kept_boar_is_unchanged_by_the_risen_resolution() {
    let b = kept_who("Boar");
    assert_eq!(b.brush, Brush::Boar);
    // The risen Boar is undead, so draw 0.3 clears the zombie extra (0.2)
    // while staying under the boar call (0.45).
    assert_eq!(routed(Event::Strike, b, 1.0, 0.3), vec![Voice::Boar]);
}
