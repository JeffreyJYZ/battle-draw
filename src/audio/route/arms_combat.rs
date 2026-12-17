//! The sound switch's combat arms: Strike (`c3e6031.pretty.js:7560-7619`) and
//! Trample (`:7622-7632`). Each returns every named voice, so a strike plus its
//! animal call is two presets in one event. Death lives in `death`.

use super::super::presets::Preset;
use super::super::source::{Brush, Who};
use super::super::voice::Voice;
use super::layer::size_rate;
use super::{Layer, Named, Route};

/// `:7560-7619`: one arm per brush, each animal call gated by the event draw
/// `n` (`:8159-8160`), not size; Snake/Slime gains still read size `e`
/// (`:7607`, `:7613`). Params stay the arm table's own, e.g. `ape-smash` 1.2/0.75.
pub(super) fn strike(who: Who, size: f32, random: f32) -> Route {
    let undead = who.is_undead();
    let extra = undead && random < 0.2;
    if undead && (who.brush == Brush::Zombie || who.people()) {
        let mut n = Named::new(Layer::new(Voice::ZombieBite));
        if extra {
            n.push(&[Layer::new(Voice::Zombie).gain(0.8).delay(0.05)]);
        }
        return n.route(who);
    }
    let mut n = match who.brush {
        Brush::Roman | Brush::Cavalry => Named::new(Layer::new(Voice::Spear)),
        Brush::Ninja => Named::new(Layer::new(Voice::Spear).gain(0.9).rate(1.1)),
        Brush::Knight => Named::new(Layer::new(Voice::Blade)),
        Brush::Cheetah => {
            return Named::new(Layer::new(Voice::CheetahBite)).route(who);
        }
        Brush::Giant => {
            let mut n = Named::new(Layer::new(Voice::ApeSmash).gain(1.2).rate(0.75));
            n.push(&[Layer::new(Voice::Club)]);
            if random < 0.15 {
                n.push(&[Layer::new(Voice::Giant).gain(0.8).delay(0.1)]);
            }
            return n.route(who);
        }
        Brush::Ape => {
            let mut n = Named::new(Layer::new(Voice::ApeSmash));
            if random < 0.3 {
                n.push(&[Layer::new(Voice::Gorilla).gain(0.8).delay(0.05)]);
            }
            n
        }
        Brush::Boar => {
            let mut n = Named::new(Layer::new(Voice::Punch).rate(0.85));
            if random < 0.45 {
                n.push(&[Layer::new(Voice::Boar)]);
            }
            n
        }
        Brush::Rat => {
            let mut n = Named::new(Layer::new(Voice::RatBite));
            if random < 0.5 {
                n.push(&[Layer::new(Voice::Rat)]);
            }
            return n.route(who);
        }
        Brush::Ant | Brush::SoldierAnt => {
            return Named::new(Layer::new(Voice::BiteSmall).gain(0.7).rate(1.4)).route(who);
        }
        Brush::Alligator => {
            let mut n = Named::new(Layer::new(Voice::GatorBite).delay(0.13));
            if random < 0.25 {
                n.push(&[Layer::new(Voice::Gator).gain(0.7).delay(0.1)]);
            }
            return n.route(who);
        }
        Brush::Piranha => {
            return Named::new(Layer::new(Voice::PiranhaBite)).route(who);
        }
        Brush::Snake => {
            let gain = (0.8 + 0.2 * size).min(1.3);
            let rate = size_rate(size);
            let mut n = Named::new(Layer::new(Voice::SnakeBite).gain(gain).rate(rate));
            n.push(&[Layer::new(Voice::SnakeSnap)
                .gain(gain)
                .rate(rate)
                .delay(0.09)]);
            return n.route(who);
        }
        Brush::Frog => {
            return Named::new(Layer::new(Voice::BiteSmall).gain(0.7).rate(1.2)).route(who);
        }
        Brush::Slime => {
            let layer = Layer::new(Voice::Slime)
                .gain((0.6 + 0.4 * size).min(1.3))
                .rate(size_rate(size));
            return Named::new(layer).route(who);
        }
        Brush::Dragon => {
            let mut n = Named::new(Layer::new(Voice::BiteBig).gain(1.3).rate(0.7));
            n.push(&[Layer::new(Voice::Smash).gain(0.7).rate(0.8)]);
            return n.route(who);
        }
        _ => Named::new(Layer::new(Voice::Punch)),
    };
    if extra {
        n.push(&[Layer::new(Voice::Zombie).gain(0.8).delay(0.05)]);
    }
    n.route(who)
}

/// `:7622-7632`: a Dragon's trample is `dragon-tail` + `smash` under `n < 2.8`;
/// everyone else gets `trample`, plus `boar` on `o < 0.4` or `horse` on
/// `o < 0.15` by brush, each layer with its own gain and rate.
pub(super) fn trample(who: Who, size: f32, random: f32) -> Route {
    if who.brush == Brush::Dragon {
        if size >= 2.8 {
            return Route::silent(Preset::Heavy);
        }
        let mut n = Named::new(Layer::new(Voice::DragonTail));
        n.push(&[Layer::new(Voice::Smash).gain(0.8).rate(0.8)]);
        return n.route(who);
    }
    let mut n = Named::new(
        Layer::new(Voice::Trample)
            .gain((0.5 + 0.5 * size).min(1.4))
            .rate(size_rate(size)),
    );
    if who.brush == Brush::Boar && random < 0.4 {
        n.push(&[Layer::new(Voice::Boar).gain(0.9)]);
    }
    if matches!(who.brush, Brush::Cavalry | Brush::Horse | Brush::ApeCavalry) && random < 0.15 {
        n.push(&[Layer::new(Voice::Horse).gain(0.8)]);
    }
    n.route(who)
}
