//! The ant's colony sub-states as the extracted brain walks them
//! (`module527.txt:262-355`): walk out to a forage point, linger a beat, walk
//! home, bank the food, and be absorbed back into the reserve.
//!
//! The extracted absorb (`module527.txt:342-352`) frees the ant on arrival and
//! adds one back indoors; the colony then spends that worker on a fresh forager
//! (`:4710-4742`). This port keeps the same loop and reuses the freed slot
//! (`ant::spawn_ant`), which is the extracted free list
//! (`c3e6031.pretty.js:6907`), so the unit count stays bounded and an absorbed
//! ant is replaced inside the same tick rather than reading as a corpse.

use super::colony::Colony;
use super::colony_consts::{
    FORAGE_ARRIVED, FORAGE_BUDGET, FORAGE_MIN, FORAGE_NEAR, FORAGE_PAUSE, FORAGE_SPAN, HOME_EPS,
};
use super::motion;
use super::state;
use super::step_move;
use super::world::{Unit, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// What one ant did this tick, for the colony loop to act on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Done {
    /// Nothing happened.
    None,
    /// The ant reached the hill carrying `food`.
    Home { food: f32 },
}

/// Step one ant's colony sub-state and move it. `hill` is its colony's hill.
pub fn step(w: &mut World, i: usize, hill: Vec2, dt: f32) -> Done {
    match w.units[i].sub_state {
        state::ANT_FORAGING => forage(w, i, dt),
        state::ANT_RETURNING | state::ANT_HOME => walk_home(w, i, hill, dt),
        _ => Done::None,
    }
}

/// Extracted `Foraging` (`module527.txt:267-302`): walk to `aim`, hold there for
/// `_` = 1.4 s once inside 8 px, then turn home — `Returning` when it actually
/// arrived, `Home` when it gave up short or ran out of its 14 s budget
/// (`:274-278`).
fn forage(w: &mut World, i: usize, dt: f32) -> Done {
    let now = w.time;
    let aim = w.units[i].aim;
    let (dx, dy) = (aim.x - w.units[i].pos.x, aim.y - w.units[i].pos.y);
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < FORAGE_ARRIVED {
        // At the patch. A budget still well over one pause re-arms the linger
        // (`:274-276`), so the ant does not leave the instant it arrives.
        let u = &mut w.units[i];
        if u.forage_timer - now > 1.5 * FORAGE_PAUSE {
            u.forage_timer = now + FORAGE_PAUSE;
        }
        if now >= u.forage_timer {
            u.sub_state = if dist < FORAGE_NEAR {
                state::ANT_RETURNING
            } else {
                state::ANT_HOME
            };
        }
        step_move::integrate(w, i, dt);
        return Done::None;
    }
    if now >= w.units[i].forage_timer {
        // Out of budget: walk home empty (`:277-278`).
        w.units[i].sub_state = state::ANT_HOME;
        return Done::None;
    }
    let speed = walk_speed(&w.units[i]);
    let want = Vec2 {
        x: dx / dist.max(1e-6) * speed,
        y: dy / dist.max(1e-6) * speed,
    };
    motion::apply(w, i, want, dt);
    step_move::integrate(w, i, dt);
    Done::None
}

/// Extracted walk home (`module527.txt:331-354`): head for the hill, and on
/// arrival (`E < 5`) report what is carried. Only a `Returning` ant has food.
fn walk_home(w: &mut World, i: usize, hill: Vec2, dt: f32) -> Done {
    let (dx, dy) = (hill.x - w.units[i].pos.x, hill.y - w.units[i].pos.y);
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < HOME_EPS {
        let carried = w.units[i].sub_state == state::ANT_RETURNING;
        return Done::Home {
            food: if carried { Colony::RETURN_FOOD } else { 0.0 },
        };
    }
    let speed = walk_speed(&w.units[i]);
    let want = Vec2 {
        x: dx / dist.max(1e-6) * speed,
        y: dy / dist.max(1e-6) * speed,
    };
    motion::apply(w, i, want, dt);
    step_move::integrate(w, i, dt);
    Done::None
}

/// Extracted `R.walkSpeed` out and `1.3 * R.walkSpeed` home
/// (`module527.txt:354`), read off the ant's own definition.
fn walk_speed(u: &Unit) -> f32 {
    match u.sub_state {
        state::ANT_FORAGING => base_walk_speed(u),
        _ => 1.3 * base_walk_speed(u),
    }
}

/// `R.walkSpeed` for the ant's own brush, the speed the Digging arm and a
/// forager's outward walk both read (`module527.txt:287`, `:309`).
pub(super) fn base_walk_speed(u: &Unit) -> f32 {
    let d = &super::defs::UNIT_DEFS[u.def];
    d.walk_speed.unwrap_or(d.run_speed.unwrap_or(60.0) * 0.6)
}

/// Pick a forage point, the extracted `c = 60 + 240 * sqrt(rng.next())` around
/// the hill (`c3e6031.pretty.js:4688`).
pub fn pick_point(w: &mut World, hill: Vec2) -> Vec2 {
    let a = w.rng.next_f32() * std::f32::consts::TAU;
    let c = FORAGE_MIN + FORAGE_SPAN * w.rng.next_f32().sqrt();
    Vec2 {
        x: (hill.x + a.det_cos() * c).clamp(10.0, w.w - 10.0),
        y: (hill.y + a.det_sin() * c).clamp(10.0, w.h - 10.0),
    }
}

/// Step every ant this colony has out and absorb the ones that come home.
///
/// The extracted absorb (`module527.txt:342-352`) frees the ant and adds one back
/// to the reserve, and the pour then spends that worker on a fresh forager
/// (`c3e6031.pretty.js:4713-4730`). This port frees the slot the same way; the
/// next pour reuses it (`ant::spawn_ant`), which is the extracted free list
/// (`:6907`). The food rate is therefore one `0.3` per round trip (`:4577`) and
/// the forager population is bounded by [`FORAGE_OUT_CAP`], as in the bundle.
pub(super) fn step_ants(w: &mut World, colony: &mut Colony) {
    let mut banked = 0.0;
    let mut home: Vec<(usize, bool)> = Vec::new();
    let hill = colony.hill;
    // Indexed on purpose: `step` takes `&mut World`, so no borrow of the unit
    // list may be held across it.
    for i in 0..w.units.len() {
        if !w.units[i].alive || !super::ant::owns(&w.units[i], colony) {
            continue;
        }
        // A Digging ant runs its own arm (`module527.txt:303-330`) and feeds
        // `col.dug`; on timer expiry it drops to Home and is walked home in the
        // same tick, the bundle's fallthrough at `:331-354`.
        if w.units[i].sub_state == state::ANT_DIGGING
            && super::colony_dig::step(w, i, hill, &mut colony.dug, 1.0 / 60.0)
        {
            continue;
        }
        if let Done::Home { food } = step(w, i, hill, 1.0 / 60.0) {
            banked += food;
            home.push((i, w.units[i].kind == super::world::UnitKind::SoldierAnt));
        }
    }
    bank(colony, banked);
    for (i, soldier) in home {
        // The extracted absorb: the body rejoins the reserve and the unit frees.
        // `u.free(i)` (`module527.txt:351`) leaves nothing behind, so the slot is
        // recyclable and is not a corpse.
        w.units[i].alive = false;
        w.units[i].corpse.gone = true;
        colony.absorb(soldier);
    }
}

/// True when an enemy is inside the colony's arming reach. The extracted test
/// (`c3e6031.pretty.js:14818-14819`) is
/// `dist(foe, hill) - foe.radius < M + (settled ? hill.radius : 40)` with
/// `M = 110` (`module527.txt:63`); [`super::colony_defend::near_hill`] is the
/// one home of that formula, shared with the ant brain's own arm.
pub(super) fn enemy_near(w: &World, colony: &Colony) -> bool {
    let enemy = if colony.team == 0 { 1 } else { 0 };
    w.units
        .iter()
        .any(|u| u.alive && u.team == enemy && super::colony_defend::near_hill(w, colony, u))
}

/// Send one forager to `point`, the extracted `le(Foraging)` (`:4693-4695`):
/// the point as its aim and the 14 s travel budget as its deadline.
pub fn send_out(ant: &mut Unit, point: Vec2, now: f32) {
    ant.sub_state = state::ANT_FORAGING;
    ant.aim = point;
    ant.forage_timer = now + FORAGE_BUDGET;
}

/// Bank one forager's food, the extracted
/// `u.subState[i] === O.Returning && (col.food[e] += 0.3)`
/// (`module527.txt:348`, `c3e6031.pretty.js:4577`).
pub fn bank(colony: &mut Colony, food: f32) {
    colony.food += food;
}
