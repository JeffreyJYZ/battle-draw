//! The nine brush-conditional arms of the reference sound switch
//! (`c3e6031.pretty.js:7489-7661`), each with its citations.

use super::super::presets::Preset;
use super::super::source::{Brush, Who};
use super::super::voice::Voice;
use super::{Route, pick};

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
        pick(&[Voice::Cough], who)
    } else {
        Route::silent(Preset::Voice)
    }
}

/// `:7491-7494`: `slime-hop` for a Slime, nothing else.
pub(super) fn hop(who: Who) -> Route {
    if who.slime() || !who.known() {
        pick(&[Voice::SlimeHop], who)
    } else {
        Route::silent(Preset::Slime)
    }
}

/// `:7499-7515`: `grunt` for people, `slime-hit`, then Boar/Cheetah/Giant `-hit`
/// unless undead; every other brush names no voice. The size/random gate is not
/// reproduced: the ring carries size but not the reference's random draw.
pub(super) fn hurt(who: Who) -> Route {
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
    pick(&[voice], who)
}

/// `:7516-7524`: `gator-hiss` for an Alligator; `roman-charge` only for a Roman
/// with `n >= 3`, plus the crowd layer at `n >= 11`; otherwise nothing.
pub(super) fn charge(who: Who, size: f32) -> Route {
    if who.brush == Brush::Alligator || !who.known() {
        return pick(&[Voice::GatorHiss], who);
    }
    if who.brush == Brush::Roman && size >= 3.0 {
        if size >= 11.0 {
            return pick(&[Voice::RomanCharge, Voice::RomanChargeCrowd], who);
        }
        return pick(&[Voice::RomanCharge], who);
    }
    Route::silent(Preset::Charge)
}

/// `:7536-7541`: `dragon-breath` for a Dragon, nothing for a Flamethrower (its
/// loop is a bed), and `flame` for anyone else, which is empty upstream.
pub(super) fn flame(who: Who) -> Route {
    match who.brush {
        Brush::Dragon => pick(&[Voice::DragonBreath], who),
        Brush::Flamethrower => Route::silent(Preset::Fire),
        _ if !who.known() => pick(&[Voice::DragonBreath], who),
        _ => pick(&[Voice::Flame], who),
    }
}

/// `:7542-7549`: `ignite`, plus `boar-hit` for a Boar or `scream` for a person.
/// The base `ignite` is empty, so only the added voice is audible. The
/// `o < 1/3` random gate is not reproduced.
pub(super) fn ignite(who: Who) -> Route {
    if who.brush == Brush::Boar && !who.is_undead() {
        pick(&[Voice::Ignite, Voice::BoarHit], who)
    } else if who.people() || !who.known() {
        pick(&[Voice::Ignite, Voice::Scream], who)
    } else {
        pick(&[Voice::Ignite], who)
    }
}

/// `:7560-7619`: one arm per brush. A list is silent when every named voice is
/// empty: Knight (`blade`), Ant/SoldierAnt/Frog (`bite-small`), Slime (`slime`),
/// Dragon (`bite-big` + `smash`) and the default (`punch`). The `zombie` extra
/// and every other layered voice are dropped: one preset per event.
pub(super) fn strike(who: Who) -> Route {
    let b = who.brush;
    if who.is_undead() && (b == Brush::Zombie || who.people()) {
        return pick(&[Voice::ZombieBite], who);
    }
    match b {
        Brush::Roman | Brush::Cavalry => pick(&[Voice::Spear], who),
        Brush::Knight => pick(&[Voice::Blade], who),
        Brush::Ninja => pick(&[Voice::Spear], who),
        Brush::Cheetah => pick(&[Voice::CheetahBite], who),
        Brush::Giant => pick(&[Voice::ApeSmash, Voice::Club, Voice::Giant], who),
        Brush::Ape => pick(&[Voice::ApeSmash, Voice::Gorilla], who),
        Brush::Boar => pick(&[Voice::Punch, Voice::Boar], who),
        Brush::Rat => pick(&[Voice::RatBite, Voice::Rat], who),
        Brush::Ant | Brush::SoldierAnt => pick(&[Voice::BiteSmall], who),
        Brush::Alligator => pick(&[Voice::GatorBite, Voice::Gator], who),
        Brush::Piranha => pick(&[Voice::PiranhaBite], who),
        Brush::Snake => pick(&[Voice::SnakeBite, Voice::SnakeSnap], who),
        Brush::Frog => pick(&[Voice::BiteSmall], who),
        Brush::Slime => pick(&[Voice::Slime], who),
        Brush::Dragon => pick(&[Voice::BiteBig, Voice::Smash], who),
        _ => pick(&[Voice::Punch], who),
    }
}

/// `:7622-7632`: a Dragon's trample is `dragon-tail` + `smash` (both empty);
/// everyone else gets `trample`, plus `boar` or `horse` by brush.
pub(super) fn trample(who: Who) -> Route {
    if who.brush == Brush::Dragon {
        pick(&[Voice::DragonTail, Voice::Smash], who)
    } else {
        pick(&[Voice::Trample, Voice::Boar, Voice::Horse], who)
    }
}

/// `:7634-7661`: props name nothing; Giant (`smash` + `giant`) and Slime
/// (`slime`) name only empty voices, so both are silent; everyone else gets
/// `death`, with an optional animal call. The second voice is dropped.
pub(super) fn death(who: Who) -> Route {
    if who.prop {
        return Route::silent(Preset::Thud);
    }
    match who.brush {
        Brush::Giant => pick(&[Voice::Smash, Voice::Giant], who),
        Brush::Slime => pick(&[Voice::Slime], who),
        Brush::Boar => pick(&[Voice::Death, Voice::Boar], who),
        Brush::Ape => pick(&[Voice::Death, Voice::Gorilla], who),
        Brush::Cavalry | Brush::Horse | Brush::ApeCavalry => {
            pick(&[Voice::Death, Voice::Horse], who)
        }
        Brush::Alligator => pick(&[Voice::Death, Voice::Gator], who),
        Brush::Rat | Brush::Piranha | Brush::Ant => pick(&[Voice::Death], who),
        _ => pick(&[Voice::Death, Voice::Zombie], who),
    }
}
