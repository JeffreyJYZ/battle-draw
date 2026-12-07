//! The sound switch's Death arm (`c3e6031.pretty.js:7634-7661`): a base `death`
//! layer plus the arm's animal call.

use super::super::presets::Preset;
use super::super::source::{Brush, Who};
use super::super::voice::Voice;
use super::layer::size_rate;
use super::{Layer, Named, Route};

/// `:7634-7661`: props name nothing; Giant (`smash` + `giant`) and Slime
/// (`slime`) name only empty voices, so both are silent; everyone else gets
/// `death`, with an animal call on the arm's own random gate.
pub(super) fn death(who: Who, size: f32, random: f32) -> Route {
    if who.prop {
        return Route::silent(Preset::Thud);
    }
    match who.brush {
        Brush::Giant => {
            let mut n = Named::new(Layer::new(Voice::Smash).gain(1.1).rate(0.6));
            n.push(&[Layer::new(Voice::Giant).gain(0.8).rate(0.85)]);
            n.route(who)
        }
        Brush::Slime => Named::new(Layer::new(Voice::Slime).rate(0.9 * size_rate(size))).route(who),
        Brush::Boar => call(
            who,
            size,
            random,
            0.5,
            Layer::new(Voice::Boar).gain(0.8).rate(1.05),
        ),
        Brush::Ape => call(
            who,
            size,
            random,
            0.4,
            Layer::new(Voice::Gorilla).gain(0.7).rate(0.95),
        ),
        Brush::Cavalry | Brush::Horse | Brush::ApeCavalry => call(
            who,
            size,
            random,
            0.3,
            Layer::new(Voice::Horse).gain(0.7).rate(0.95),
        ),
        Brush::Alligator => call(
            who,
            size,
            random,
            0.3,
            Layer::new(Voice::Gator).gain(0.7).rate(1.05),
        ),
        Brush::Rat | Brush::Piranha | Brush::Ant => {
            Named::new(Layer::new(Voice::Death).gain(0.35).rate(1.25)).route(who)
        }
        // The default arm: `t && n < 0.25` adds the zombie call (`:7660`).
        _ if who.is_undead() => call(
            who,
            size,
            random,
            0.25,
            Layer::new(Voice::Zombie).gain(0.6).rate(0.9),
        ),
        _ => Named::new(base_death(size)).route(who),
    }
}

/// The arm's shared `death` layer: gain `min(1.1, 0.4 + 0.3n)`, rate `R(n)`.
fn base_death(size: f32) -> Layer {
    Layer::new(Voice::Death)
        .gain((0.4 + 0.3 * size).min(1.1))
        .rate(size_rate(size))
}

/// `death` plus its animal call when the random draw is under `gate`.
fn call(who: Who, size: f32, random: f32, gate: f32, voice: Layer) -> Route {
    let mut n = Named::new(base_death(size));
    if random < gate {
        n.push(&[voice]);
    }
    n.route(who)
}
