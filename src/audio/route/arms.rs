//! The sound switch's brush-conditional arms that are not combat
//! (`c3e6031.pretty.js:7489-7559`), each with its citations. Strike, Trample
//! and Death live in `arms_combat`.

use super::super::presets::Preset;
use super::super::source::{Brush, Who};
use super::super::voice::Voice;
use super::{Named, Route};

/// Extracted `x` (`:7369`): the chance an igniting person also screams.
pub(super) const SCREAM_CHANCE: f32 = 1.0 / 3.0;

/// `:8425-8447`: `wade` in water; `rat-step`, `heavy-step`, `gallop` and
/// `ape-step` by brush; plain `footstep` otherwise.
pub(super) fn step(who: Who) -> Route {
    if who.wet {
        return Route::plays(Preset::StepWade);
    }
    let preset = match who.brush {
        Brush::Rat => Preset::StepRat,
        Brush::Giant | Brush::Boar | Brush::Dragon => Preset::StepHeavy,
        Brush::Cavalry | Brush::Horse | Brush::ApeCavalry => Preset::StepGallop,
        Brush::Ape | Brush::Cheetah => Preset::StepApe,
        _ => Preset::Step,
    };
    Route::plays(preset)
}

/// `:7489-7490`: `cough` only for the people set.
pub(super) fn cough(who: Who) -> Route {
    if who.people() || !who.known() {
        Named::new(Voice::Cough).route(who)
    } else {
        Route::silent(Preset::Voice)
    }
}

/// `:7491-7494`: `slime-hop` for a Slime, nothing else.
pub(super) fn hop(who: Who) -> Route {
    if who.slime() || !who.known() {
        Named::new(Voice::SlimeHop).route(who)
    } else {
        Route::silent(Preset::Slime)
    }
}

/// `:7499-7515`: `grunt` for people, `slime-hit`, then Boar/Cheetah/Giant `-hit`
/// unless undead; every other brush names no voice. A hit under `n = 0.4` is
/// dropped on a random draw (`:7512`): `o >= 0.2 + 0.8 * (1 - r)`.
pub(super) fn hurt(who: Who, size: f32, random: f32, demand: f32) -> Route {
    let voice = if who.people() || !who.known() {
        Voice::Grunt
    } else if who.slime() {
        Voice::SlimeHit
    } else if who.brush == Brush::Boar && !who.is_undead() {
        Voice::BoarHit
    } else if who.brush == Brush::Cheetah && !who.is_undead() {
        Voice::CheetahHit
    } else if who.brush == Brush::Giant && !who.is_undead() {
        Voice::GiantHit
    } else {
        return Route::silent(Preset::Voice);
    };
    if size < 0.4 && random >= 0.2 + 0.8 * (1.0 - demand) {
        return Route::silent(voice.preset());
    }
    Named::new(voice).route(who)
}

/// `:7516-7524`: `gator-hiss` for an Alligator; `roman-charge` only for a Roman
/// with `n >= 3`, plus the crowd layer at `n >= 11`; otherwise nothing.
pub(super) fn charge(who: Who, size: f32) -> Route {
    if who.brush == Brush::Alligator || !who.known() {
        return Named::new(Voice::GatorHiss).route(who);
    }
    if who.brush == Brush::Roman && size >= 3.0 {
        let mut n = Named::new(Voice::RomanCharge);
        if size >= 11.0 {
            n.push(&[Voice::RomanChargeCrowd]);
        }
        return n.route(who);
    }
    Route::silent(Preset::Charge)
}

/// `:7536-7541`: `dragon-breath` for a Dragon, nothing for a Flamethrower (its
/// loop is a bed), and `flame` for anyone else, which is empty upstream.
pub(super) fn flame(who: Who) -> Route {
    match who.brush {
        Brush::Dragon => Named::new(Voice::DragonBreath).route(who),
        Brush::Flamethrower => Route::silent(Preset::Fire),
        _ if !who.known() => Named::new(Voice::DragonBreath).route(who),
        _ => Named::new(Voice::Flame).route(who),
    }
}

/// `:7542-7549`: `ignite`, plus `boar-hit` for a Boar or `scream` for a person
/// on `o < 1/3`. `ignite` is empty upstream, so a person's ignite is audible
/// only when the scream passes its gate.
pub(super) fn ignite(who: Who, random: f32) -> Route {
    if who.brush == Brush::Boar && !who.is_undead() {
        let mut n = Named::new(Voice::Ignite);
        n.push(&[Voice::BoarHit]);
        return n.route(who);
    }
    let mut n = Named::new(Voice::Ignite);
    if who.people() && random < SCREAM_CHANCE {
        n.push(&[Voice::Scream]);
    }
    n.route(who)
}
