//! The two group helpers the Archer's Engage branch calls after it faces its
//! aim: `m.c` (`c3e6031.pretty.js:22355`, module 492 `z`, `:12974-12995`) and
//! `y.b` (`:22356`, module 495 `A`, `:13134-13156`).
//!
//! Both write goal velocity, not position: the bundle's steering system applies
//! it after the brain, so [`super`] applies the summed goal once.

use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::morale;
use crate::sim::world::World;
use crate::types::Vec2;

/// `z`'s standoff backoff factor (`D = 0.5`, `:12975`).
const BACK: f32 = 0.5;
/// `z`'s charge-sidestep gates (`:12974`, `:12981`): target inside 70 px,
/// target speed over 60, and a closing ratio over 0.8.
const SIDESTEP_RANGE: f32 = 70.0;
const SIDESTEP_SPEED: f32 = 60.0;
const SIDESTEP_CLOSING: f32 = 0.8;
/// `A`'s odds band (`:13122-13126`) and push scales.
const ODDS_LO: f32 = 0.8;
const ODDS_HI: f32 = 1.25;
const ODDS_MAX: f32 = 1.9;
const ODDS_MID: f32 = 0.45;
const PUSH_BACK: f32 = 0.4;
const PUSH_FORWARD: f32 = 0.35;
/// `A`'s extra standoff before the odds push: `minDistance + 30` (`:13128`).
const STANDOFF_PAD: f32 = 30.0;

/// `m.c` (`:12976-12995`): the charge sidestep, else back off inside
/// `minDistance`. It assigns the goal, so it returns the goal rather than
/// adding to one.
pub(super) fn backoff(w: &World, i: usize, t: usize, dx: f32, dy: f32, c: f32) -> Vec2 {
    let def = &UNIT_DEFS[w.units[i].def];
    let walk = def.walk_speed.unwrap_or(60.0);
    let tv = w.units[t].vel;
    let speed = tv.x.det_hypot(tv.y);
    // A charging target that is also closing head-on is sidestepped.
    if w.units[t].state == crate::sim::state::CHARGE
        && c < SIDESTEP_RANGE
        && speed > SIDESTEP_SPEED
        && -(tv.x * dx + tv.y * dy) / (speed * c) > SIDESTEP_CLOSING
    {
        let cross = tv.y * dx - tv.x * dy;
        let (gx, gy) = if cross >= 0.0 {
            (-tv.y, tv.x)
        } else {
            (tv.y, -tv.x)
        };
        let run = def.run_speed.unwrap_or(100.0);
        return Vec2 {
            x: gx / speed * run,
            y: gy / speed * run,
        };
    }
    if c < def.min_distance {
        Vec2 {
            x: -dx / c * walk * BACK,
            y: -dy / c * walk * BACK,
        }
    } else {
        Vec2 { x: 0.0, y: 0.0 }
    }
}

/// `y.b` (`:13134-13156`): a morale-weighted push away from bad odds and into
/// good ones, added to the goal. The Archer is never melee, so the standoff
/// skip always applies.
pub(super) fn odds_push(w: &World, i: usize, t: usize, dx: f32, dy: f32, c: f32, goal: &mut Vec2) {
    let def = &UNIT_DEFS[w.units[i].def];
    let walk = def.walk_speed.unwrap_or(60.0);
    let odds = if w.units[i].odds > 0.0 {
        w.units[i].odds
    } else {
        cohort_odds(w, i, t)
    };
    let ux = dx / c;
    let uy = dy / c;
    if odds < ODDS_LO {
        if c < def.min_distance + STANDOFF_PAD {
            return;
        }
        let k = ((ODDS_LO - odds) / (ODDS_LO - ODDS_MID)).min(1.0) * PUSH_BACK * walk;
        goal.x += ux * k;
        goal.y += uy * k;
    } else if odds > ODDS_HI && morale::for_unit(&def.name).can_break {
        let k = ((odds - ODDS_HI) / (ODDS_MAX - ODDS_HI)).min(1.0) * PUSH_FORWARD * walk;
        goal.x -= ux * k;
        goal.y -= uy * k;
    }
}

/// `A`'s fallback when `odds[i]` is unset (`:13136-13145`): live cohort sizes
/// times def strength, target over own, 1 when either side is ungrouped.
fn cohort_odds(w: &World, i: usize, t: usize) -> f32 {
    let g = w.units[i].cohort;
    let r = w.units[t].cohort;
    if g < 0 || r < 0 {
        return 1.0;
    }
    let (Some(own), Some(foe)) = (w.cohorts.get(g as usize), w.cohorts.get(r as usize)) else {
        return 1.0;
    };
    if own.size == 0 {
        return 1.0;
    }
    let mine = own.size as f32 * UNIT_DEFS[w.units[i].def].strength.unwrap_or(1.0);
    let theirs = foe.size as f32 * UNIT_DEFS[w.units[t].def].strength.unwrap_or(1.0);
    theirs / mine
}
