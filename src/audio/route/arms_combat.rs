//! The sound switch's combat arms: Strike (`c3e6031.pretty.js:7560-7619`),
//! Trample (`:7622-7632`) and Death (`:7634-7661`). Each returns every named
//! voice, so a strike plus its animal call is two presets in one event.

use super::super::presets::Preset;
use super::super::source::{Brush, Who};
use super::super::voice::Voice;
use super::{Named, Route};

/// `:7560-7619`: one arm per brush, with the `zombie` extra `t && n < 0.2`
/// (`:7562`) and each arm's own size-gated call.
pub(super) fn strike(who: Who, size: f32) -> Route {
    let undead = who.is_undead();
    let extra = undead && size < 0.2;
    if undead && (who.brush == Brush::Zombie || who.people()) {
        let mut n = Named::new(Voice::ZombieBite);
        if extra {
            n.push(&[Voice::Zombie]);
        }
        return n.route(who);
    }
    let mut n = match who.brush {
        Brush::Roman | Brush::Cavalry | Brush::Ninja => Named::new(Voice::Spear),
        Brush::Knight => Named::new(Voice::Blade),
        Brush::Cheetah => Named::new(Voice::CheetahBite),
        Brush::Giant => {
            let mut n = Named::new(Voice::ApeSmash);
            n.push(&[Voice::Club]);
            // `n < 0.15` (`:7579`).
            if size < 0.15 {
                n.push(&[Voice::Giant]);
            }
            return n.route(who);
        }
        Brush::Ape => {
            let mut n = Named::new(Voice::ApeSmash);
            if size < 0.3 {
                n.push(&[Voice::Gorilla]);
            }
            n
        }
        Brush::Boar => {
            let mut n = Named::new(Voice::Punch);
            if size < 0.45 {
                n.push(&[Voice::Boar]);
            }
            n
        }
        Brush::Rat => {
            let mut n = Named::new(Voice::RatBite);
            if size < 0.5 {
                n.push(&[Voice::Rat]);
            }
            n
        }
        Brush::Ant | Brush::SoldierAnt => Named::new(Voice::BiteSmall),
        Brush::Alligator => {
            let mut n = Named::new(Voice::GatorBite);
            if size < 0.25 {
                n.push(&[Voice::Gator]);
            }
            n
        }
        Brush::Piranha => Named::new(Voice::PiranhaBite),
        Brush::Snake => {
            let mut n = Named::new(Voice::SnakeBite);
            n.push(&[Voice::SnakeSnap]);
            n
        }
        Brush::Frog => Named::new(Voice::BiteSmall),
        Brush::Slime => Named::new(Voice::Slime),
        Brush::Dragon => {
            let mut n = Named::new(Voice::BiteBig);
            n.push(&[Voice::Smash]);
            n
        }
        _ => Named::new(Voice::Punch),
    };
    if extra {
        n.push(&[Voice::Zombie]);
    }
    n.route(who)
}

/// `:7622-7632`: a Dragon's trample is `dragon-tail` + `smash` under `n < 2.8`;
/// everyone else gets `trample`, plus `boar` on `o < 0.4` or `horse` on
/// `o < 0.15` by brush.
pub(super) fn trample(who: Who, size: f32, random: f32) -> Route {
    if who.brush == Brush::Dragon {
        if size >= 2.8 {
            return Route::silent(Preset::Heavy);
        }
        let mut n = Named::new(Voice::DragonTail);
        n.push(&[Voice::Smash]);
        return n.route(who);
    }
    let mut n = Named::new(Voice::Trample);
    if who.brush == Brush::Boar && random < 0.4 {
        n.push(&[Voice::Boar]);
    }
    if matches!(who.brush, Brush::Cavalry | Brush::Horse | Brush::ApeCavalry) && random < 0.15 {
        n.push(&[Voice::Horse]);
    }
    n.route(who)
}

/// `:7634-7661`: props name nothing; Giant (`smash` + `giant`) and Slime
/// (`slime`) name only empty voices, so both are silent; everyone else gets
/// `death`, with an animal call on the arm's own random gate.
pub(super) fn death(who: Who, random: f32) -> Route {
    if who.prop {
        return Route::silent(Preset::Thud);
    }
    match who.brush {
        Brush::Giant => {
            let mut n = Named::new(Voice::Smash);
            n.push(&[Voice::Giant]);
            n.route(who)
        }
        Brush::Slime => Named::new(Voice::Slime).route(who),
        Brush::Boar => call(who, random, 0.5, Voice::Boar),
        Brush::Ape => call(who, random, 0.4, Voice::Gorilla),
        Brush::Cavalry | Brush::Horse | Brush::ApeCavalry => call(who, random, 0.3, Voice::Horse),
        Brush::Alligator => call(who, random, 0.3, Voice::Gator),
        Brush::Rat | Brush::Piranha | Brush::Ant => Named::new(Voice::Death).route(who),
        // The default arm: `t && n < 0.25` adds the zombie call (`:7660`).
        _ if who.is_undead() => call(who, random, 0.25, Voice::Zombie),
        _ => Named::new(Voice::Death).route(who),
    }
}

/// `death` plus its animal call when the random draw is under `gate`.
fn call(who: Who, random: f32, gate: f32, voice: Voice) -> Route {
    let mut n = Named::new(Voice::Death);
    if random < gate {
        n.push(&[voice]);
    }
    n.route(who)
}
