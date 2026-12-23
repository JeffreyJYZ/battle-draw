//! Per-state movement: the goal each state asks for, through standoff and flock.
//!
//! Split from `step.rs` so the decision path and the movement path stay separate.

use super::defs::UNIT_DEFS;
use super::motion;
use super::roman_march::reaction;
use super::state;
use super::terrain_cells::TILE;
use super::terrain_mask::WET_LEVEL;
use super::world::{Unit, UnitKind, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub(super) fn move_by_state(
    w: &mut World,
    i: usize,
    target: Option<usize>,
    goal: Option<Vec2>,
    dt: f32,
) {
    // The bundle clears `u.pathing[i]` before the brain each think (`c3:6182`)
    // and only a forced goal (nav route or the grenade dodge run, `:3964`,
    // `:11842`, `:14001`) sets it again.
    w.units[i].pathing = false;
    // The grenade dodge warning overrides the brain's goal for its window
    // (`c3:6185`, `gt` at `:3958-3965`): first wait out `dodgeDelay` while the
    // brain still runs, then run along the recorded escape direction for
    // `dodgeTime`. `pathing = 1` in the bundle bypasses standoff and flock, so
    // the raw goal goes straight to the motion applier here.
    if w.units[i].dodge_time > 0.0 {
        if w.units[i].dodge_delay > 0.0 {
            w.units[i].dodge_delay = (w.units[i].dodge_delay - dt).max(0.0);
        } else {
            w.units[i].dodge_time = (w.units[i].dodge_time - dt).max(0.0);
            w.units[i].pathing = true;
            let speed = step_speed(&w.units[i]);
            let want = Vec2 {
                x: w.units[i].dodge_x * speed,
                y: w.units[i].dodge_y * speed,
            };
            motion::apply(w, i, want, dt);
        }
        integrate(w, i, dt);
        return;
    }
    // The Slime's leap owns the body while airborne: the extracted brain returns
    // before it steers (`c3e6031.pretty.js:18757-18758`).
    if super::slime::steers(w, i, dt) {
        return;
    }
    let st = w.units[i].state;
    // Per-brush group-memory movement helper `m` (`c3e6031.pretty.js:11849-11878`):
    // only the brushes whose own brain calls it, and only at a no-target branch.
    // The blind brain returns before `m` in the bundle (`:21612`), and Charge and
    // Flee have their own branches, so those states keep their current path.
    if target.is_none()
        && !w.units[i].blind
        && matches!(
            st,
            state::IDLE | state::ADVANCE | state::ENGAGE | state::ALERT
        )
    {
        if super::contact_reaction::apply(w, i, dt) {
            return;
        }
        if super::contact_reaction::fallback(w, i, dt) {
            return;
        }
    }
    // A goal produced by the state, before flock and standoff are layered on.
    let seek = |w: &mut World, want: Vec2, dt: f32| {
        // Standoff first: `z()` backoff for holds-ground, `F()` no-goal inside
        // `range` for other ranged defs (`c3:12976-12995`, `:12964-12967`).
        let hold = match target {
            Some(t) => super::ai::standoff_goal(w, i, t, want),
            None => want,
        };
        // Then the flock steer, weighted by this unit's own block.
        let goal = super::ai::steer(w, i, hold);
        motion::apply(w, i, goal, dt);
    };
    // Roman drilled charging branch with no target (`c3e6031.pretty.js:5663-5677`):
    // it sets `Charge`, follows `y` at `runSpeed` (straight here; no nav grid),
    // or stops with no goal when `y` declines. Flee keeps its own branch.
    if target.is_none() && st != state::FLEE && reaction::charging(w, i) {
        reaction::set_state(w, i, state::CHARGE);
        match reaction::charge_goal(w, i) {
            Some(want) => seek(w, want, dt),
            None => brake(w, i, dt),
        }
        integrate(w, i, dt);
        return;
    }
    // Ungrouped Roman fallback (`:5711-5726`): `!y` or a point inside 24 px is
    // `Idle`; otherwise `Advance`, face the point and walk at `walkSpeed`.
    // Grouped Romans and Engage targets keep the generic branches.
    if reaction::ungrouped(w, i) && st != state::FLEE && !(st == state::ENGAGE && target.is_some())
    {
        match reaction::fallback(w, i, target) {
            reaction::Fallback::Idle => {
                reaction::set_state(w, i, state::IDLE);
                brake(w, i, dt);
            }
            reaction::Fallback::Advance { face, want } => {
                reaction::set_state(w, i, state::ADVANCE);
                w.units[i].facing = face;
                seek(w, want, dt);
            }
        }
        integrate(w, i, dt);
        return;
    }
    match st {
        // A hold that has outlived [`HOLD_PATIENCE`] closes on its target
        // instead of standing forever. This is the port's one divergence here:
        // the bundle leaves such a unit with no goal (`:12976-12995`), so two
        // units in the band between weapon reach and sight stand at each other
        // for the rest of the round.
        state::ALERT
            if holds_ground(&w.units[i]) && w.time - w.units[i].fired_at >= HOLD_PATIENCE =>
        {
            match target {
                Some(t) => {
                    let p = w.units[t].pos;
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, p, 1.0, speed);
                    seek(w, want, dt);
                }
                None => brake(w, i, dt),
            }
        }
        // Extracted `holdsGround` (`c3e6031.pretty.js:12898-12901`): a unit that holds its ground
        // does not walk at its target at all. `z()` (`:12976-12995`) gives it no goal unless the
        // target is inside `minDistance`, where it backs off; otherwise it stands and faces its
        // enemy. That standing still is what lets its brain's no-goal gate open.
        // A holds-ground unit in `Engage` stands and fights. In `Advance` it
        // walks its target down like anyone else: that only happens when the
        // hold has expired (see `HOLD_PATIENCE`), which is this port's one
        // deliberate divergence from the bundle, whose `z()`
        // (`c3e6031.pretty.js:12976-12995`) never sets a closing goal.
        state::ENGAGE if holds_ground(&w.units[i]) => match target {
            // A target inside weapon range: stand, or back off if it is inside the hold.
            Some(t) => {
                let p = w.units[t].pos;
                match hold_position(w, i, p) {
                    Some(want) => seek(w, want, dt),
                    None => brake(w, i, dt),
                }
                let dx = p.x - w.units[i].pos.x;
                let dy = p.y - w.units[i].pos.y;
                if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
                    w.units[i].facing = dy.det_atan2(dx);
                }
            }
            // No target yet: it still has to close on the enemy centroid to reach its own
            // `sightRange`. The hold starts the moment it has something to shoot at, which is the
            // `h >= 0` branch of the bundle brain (`:12888`).
            None => match goal {
                Some(g) => {
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, g, 1.0, speed);
                    seek(w, want, dt);
                    let dx = g.x - w.units[i].pos.x;
                    let dy = g.y - w.units[i].pos.y;
                    w.units[i].facing = dy.det_atan2(dx);
                }
                None => brake(w, i, dt),
            },
        },
        state::ADVANCE | state::ENGAGE => match target {
            Some(t) => {
                // A live trample hold wins over the wet Engage walk: the hold
                // branch (`c3e6031.pretty.js:15701-15720`) returns before the
                // water branch and sets the heading goal at full speed `N`.
                let cavalry_engage = w.units[i].kind == UnitKind::Cavalry && st == state::ENGAGE;
                let holding =
                    cavalry_engage && w.units[i].sub_state != 0 && w.time < w.units[i].timer;
                let want = if holding {
                    super::cavalry::charge_goal(w, i, t)
                } else if cavalry_engage && within_melee(w, i, t) {
                    // Extracted wet Engage (`:15733-15742`): only outside
                    // `radius + radius + 8` does it call the movement helper;
                    // inside it leaves the cleared goal at zero and just
                    // strikes, so it never pushes into its target.
                    Vec2 { x: 0.0, y: 0.0 }
                } else {
                    let p = w.units[t].pos;
                    // Wet Engage walks at the brush's `walkSpeed`, not the
                    // generic run speed (`c3e6031.pretty.js:15739`).
                    let speed = if cavalry_engage {
                        UNIT_DEFS[w.units[i].def]
                            .walk_speed
                            .unwrap_or_else(|| step_speed(&w.units[i]))
                    } else {
                        step_speed(&w.units[i])
                    };
                    toward(w, i, p, 1.0, speed)
                };
                seek(w, want, dt);
            }
            // Nothing local: close on the enemy centroid so two drawn teams
            // still meet, without the renderer moving anyone.
            None => {
                if let Some(g) = goal {
                    let speed = step_speed(&w.units[i]);
                    let want = toward(w, i, g, 1.0, speed);
                    seek(w, want, dt);
                    let dx = g.x - w.units[i].pos.x;
                    let dy = g.y - w.units[i].pos.y;
                    w.units[i].facing = dy.det_atan2(dx);
                } else {
                    brake(w, i, dt);
                }
            }
        },
        state::CHARGE => {
            if let Some(t) = target {
                // Cavalry's Charge sets its own goal (`c3e6031.pretty.js:15756-15766`):
                // a lead pursuit, or the heading while the trample hold runs.
                let want = if w.units[i].kind == UnitKind::Cavalry {
                    super::cavalry::charge_goal(w, i, t)
                } else {
                    let p = w.units[t].pos;
                    let speed = step_speed(&w.units[i]) * 1.5;
                    toward(w, i, p, 1.0, speed)
                };
                seek(w, want, dt);
            }
        }
        state::FLEE => {
            // Retreat: `It` (`c3e6031.pretty.js:11500-11536`) starts from the
            // negated threat vector (the weighted enemy mass), falling back to
            // the target and then the heading only when that vector is zero.
            let speed = step_speed(&w.units[i]);
            let want = flee_goal(w, i, target, speed, dt);
            seek(w, want, dt);
        }
        _ => brake(w, i, dt),
    }
    integrate(w, i, dt);
}

/// Extracted blind, targetless brain (`c3e6031.pretty.js:21611-21623`), added
/// 2026-12-16 with the eye-shot blind arm. The timer picks Charge over Advance;
/// outside it the body re-rolls `wander += 0.9 * rng.signed() * 2` on a
/// `rng.next() < 0.02` tick, then walks along that angle at `runSpeed` or
/// `0.6 * walkSpeed`, both capped by the def's `maxSpeed`.
pub(super) fn blind_wander(w: &mut World, i: usize, dt: f32) {
    let charging = w.time < w.units[i].timer;
    let want = if charging {
        state::CHARGE
    } else {
        state::ADVANCE
    };
    if w.units[i].state != want {
        w.units[i].state = want;
        w.units[i].state_time = 0.0;
    }
    if !charging && w.rng.next_f32() < 0.02 {
        w.units[i].wander += 0.9 * w.rng.signed() * 2.0;
    }
    let speed = blind_wander_speed(&w.units[i], charging);
    let a = w.units[i].wander;
    let goal = Vec2 {
        x: a.det_cos() * speed,
        y: a.det_sin() * speed,
    };
    motion::apply(w, i, goal, dt);
    integrate(w, i, dt);
}

/// The two cap laws in the blind no-target branch (`c3:21620`): `runSpeed`
/// while the charge timer is live, else `0.6 * walkSpeed`. Both carry the def's
/// `maxSpeed` cap, as [`super::step_move::step_speed`] does for a normal step.
pub(super) fn blind_wander_speed(u: &Unit, charging: bool) -> f32 {
    let def = &UNIT_DEFS[u.def];
    let cap = def.max_speed.unwrap_or(120.0);
    if charging {
        def.run_speed.unwrap_or(100.0).min(cap)
    } else {
        def.walk_speed
            .unwrap_or(def.run_speed.unwrap_or(100.0))
            .min(cap)
            * 0.6
    }
}

/// Extracted flee goal, the whole of `It` (`c3e6031.pretty.js:11500-11536`).
///
/// The start direction is the negated threat vector `-threatX/-threatY`, the
/// weighted sum of every enemy inside 110 px (`zt`, `:4340-4386`), not the one
/// target's position: a unit routing from a crowd flees the mass. Only when
/// that vector is near zero does it fall back to away-from-target, then to its
/// own heading (`:11506-11509`).
///
/// A burning body (`burn > 0`) mixes in a wander angle advancing
/// `9 * rng.signed() * dt` (`:11511-11525`): `0.35 * direction + 0.65 *
/// (cos, sin)(wander)`, or, when water is within 220 px and the body is not
/// Mindless, `0.8 * toward-nearest-wet + 0.2 * (cos, sin)(wander)`.
///
/// The 90 px edge band then pushes the goal back inside and the result is
/// renormalised, so a routing unit turns along the boundary instead of walking
/// into the field clamp and stopping (`:11526-11535`, `y = 90`).
pub(super) fn flee_goal(
    w: &mut World,
    i: usize,
    target: Option<usize>,
    speed: f32,
    dt: f32,
) -> Vec2 {
    /// Extracted `y` (`:11526`): the edge band the bias reaches in from.
    const BAND: f32 = 90.0;
    /// Extracted `Nt` (`:11498`): how far a burning body looks for water.
    const WATER_SEEK: f32 = 220.0;
    let p = w.units[i].pos;
    let mut h = -w.units[i].threat_x;
    let mut d = -w.units[i].threat_y;
    // `:11506`: `h*h + d*d < 1e-6` means there is no threat vector to follow.
    if h * h + d * d < 1e-6 {
        match target {
            Some(t) => {
                h = p.x - w.units[t].pos.x;
                d = p.y - w.units[t].pos.y;
            }
            None => {
                h = w.units[i].facing.det_cos();
                d = w.units[i].facing.det_sin();
            }
        }
    }
    // `Object(l.d)(h, d) || 1` (`:11510`): a zero-length start normalises to 1.
    let len = (h * h + d * d).sqrt();
    let len = if len == 0.0 { 1.0 } else { len };
    h /= len;
    d /= len;
    if w.units[i].burning > 0.0 {
        h *= 0.35;
        d *= 0.35;
        // The wander angle advances whether or not water is in reach.
        let draw = 9.0 * w.rng.signed() * dt;
        w.units[i].wander += draw;
        let wander = w.units[i].wander;
        let wet = if w.water.cells() > 0 && seeks_water(&w.units[i]) {
            nearest_wet(w, p, WATER_SEEK)
        } else {
            None
        };
        match wet {
            Some(q) => {
                let wx = q.x - p.x;
                let wy = q.y - p.y;
                let wn = (wx * wx + wy * wy).sqrt();
                let wn = if wn == 0.0 { 1.0 } else { wn };
                h = (wx / wn) * 0.8 + 0.2 * wander.det_cos();
                d = (wy / wn) * 0.8 + 0.2 * wander.det_sin();
            }
            None => {
                // `0.35 * direction + 0.65 * (cos, sin)`.
                h += 0.65 * wander.det_cos();
                d += 0.65 * wander.det_sin();
            }
        }
    }
    if p.x < BAND {
        h += (BAND - p.x) / BAND;
    } else if p.x > w.w - BAND {
        h -= (p.x - (w.w - BAND)) / BAND;
    }
    if p.y < BAND {
        d += (BAND - p.y) / BAND;
    } else if p.y > w.h - BAND {
        d -= (p.y - (w.h - BAND)) / BAND;
    }
    let n = (h * h + d * d).sqrt();
    let n = if n == 0.0 { 1.0 } else { n };
    Vec2 {
        x: h / n * speed,
        y: d / n * speed,
    }
}

/// Extracted `intelligence !== Mindless` (`c3e6031.pretty.js:11515`). The Zombie
/// is the only Mindless combat body in this port's table (`:15246`, `:5154`), so
/// a burning body of any other kind still heads for water.
fn seeks_water(u: &Unit) -> bool {
    UNIT_DEFS[u.def].name != "Zombie"
}

/// Extracted `nearestWet(p, reach, out)` (`c3e6031.pretty.js:12264-12300`): the
/// closest wet cell within `reach` px, searched in growing cell rings and
/// skipping cells a live ice sheet still covers. Returns the cell's centre.
pub(super) fn nearest_wet(w: &World, p: Vec2, reach: f32) -> Option<Vec2> {
    let g = w.water.grid();
    if g.cells() == 0 {
        return None;
    }
    let c = (p.x / TILE).floor() as i32 - g.x0;
    let r = (p.y / TILE).floor() as i32 - g.y0;
    let rings = (reach / TILE).ceil() as i32;
    for ring in 0..=rings {
        let mut best: Option<(f32, usize)> = None;
        for y in r - ring..=r + ring {
            if y < 0 || y as usize >= g.rows {
                continue;
            }
            // The ring's first and last row are walked cell by cell; an
            // interior row contributes only its two ends (`:12276`).
            let edge_row = y == r - ring || y == r + ring;
            let mut x = c - ring;
            while x <= c + ring {
                if x >= 0 && (x as usize) < g.cols {
                    let idx = y as usize * g.cols + x as usize;
                    let wet = w.water.level_at_index(idx) >= WET_LEVEL;
                    if wet && w.ice.hp_at_index(idx) <= 0.0 {
                        let centre = g.centre_at(x as usize, y as usize);
                        let dx = centre.x - p.x;
                        let dy = centre.y - p.y;
                        let d2 = dx * dx + dy * dy;
                        if best.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                            best = Some((d2, idx));
                        }
                    }
                }
                x += if edge_row || ring == 0 { 1 } else { 2 * ring };
            }
        }
        if let Some((d2, idx)) = best
            && d2 <= reach * reach
        {
            return Some(g.centre(idx));
        }
    }
    None
}

/// Extracted `d <= u.radius[i] + u.radius[n] + 8` (`c3e6031.pretty.js:15733`):
/// the wet Engage is inside its melee reach.
fn within_melee(w: &World, i: usize, t: usize) -> bool {
    let p = w.units[t].pos;
    let dx = p.x - w.units[i].pos.x;
    let dy = p.y - w.units[i].pos.y;
    dx.det_hypot(dy) <= w.units[i].radius + w.units[t].radius + super::cavalry::ENGAGE_PAD
}

/// A velocity of `speed` toward `p`, or away from it when `sign` is `-1`.
pub(super) fn toward(w: &World, i: usize, p: Vec2, sign: f32, speed: f32) -> Vec2 {
    let dx = (p.x - w.units[i].pos.x) * sign;
    let dy = (p.y - w.units[i].pos.y) * sign;
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    }
}

/// Extracted `holdsGround` (`c3e6031.pretty.js:20460`): the Sniper alone declares it.
pub(super) fn holds_ground(u: &Unit) -> bool {
    UNIT_DEFS[u.def].name == "Sniper"
}

/// Extracted `contactMemory` of the Sniper's weapon block (`c3e6031.pretty.js:20459`):
/// how long a remembered contact stays actionable. It is a weapon-field value,
/// not a unit default: the Soldier's block carries 4 too (`:12348`) while the
/// helper's call sites pass 4, 5 or 6 per brain.
const HOLD_CONTACT_MEMORY: f32 = 4.0;

/// Extracted holds-ground group-contact reaction (`c3e6031.pretty.js:12918-12936`):
/// with no local target, a holds-ground unit whose cohort still remembers a
/// contact (`contactAge < contactMemory`) and has waited out its own reaction
/// (`time - contactSince >= reactTime`) turns to `Alert`, faces the stored
/// contact point and stands. Returns true when it took the body.
pub(super) fn hold_alert(w: &mut World, i: usize, dt: f32) -> bool {
    let g = w.units[i].cohort;
    if g < 0 {
        return false;
    }
    let Some(c) = w.cohorts.get(g as usize) else {
        return false;
    };
    if c.contact_age >= HOLD_CONTACT_MEMORY || w.time - c.contact_since < w.units[i].react_time {
        return false;
    }
    let (cx, cy) = (c.contact_x, c.contact_y);
    if w.units[i].state != state::ALERT {
        w.units[i].state = state::ALERT;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(state::ALERT, w.time);
    }
    let dx = cx - w.units[i].pos.x;
    let dy = cy - w.units[i].pos.y;
    w.units[i].facing = dy.det_atan2(dx);
    brake(w, i, dt);
    integrate(w, i, dt);
    true
}

/// How long a holds-ground unit will stand in `Alert` without getting a shot
/// off before it walks in.
///
/// Measured from the unit's last attack (`fired_at`, the extracted
/// `u.firedAt[i]`), never from the time spent in the state: a Sniper firing
/// every cooldown keeps resetting it and holds its ground indefinitely, exactly
/// as the bundle does. Only a unit whose target sits outside its reach can
/// reach this age.
///
/// This is a **deliberate divergence**. The bundle's `z()`
/// (`c3e6031.pretty.js:12976-12995`) sets no goal for a holds-ground unit once
/// its target is past `minDistance`, and the brain leaves it in `Alert`
/// (`:12898-12901`), so two such units in the band between weapon reach and
/// sight stand at each other forever and the round never ends. The port keeps
/// the hold, which is the visible behaviour a player expects from a Sniper,
/// but it expires: past this patience the unit advances, closes to its
/// standoff and fights. Six seconds is comfortably longer than a reload
/// (`Sniper` 3.6 s) and a couple of shots, so a normal exchange never trips
/// it, while a dead stand-off ends inside the round's budget.
pub const HOLD_PATIENCE: f32 = 6.0;

/// Extracted `:12893-12903`: with a target a holds-ground unit holds in `Alert` until the target is
/// inside its weapon range, then `Engage`. It never walks a target down (`Advance`), which is what
/// the bundle's `holdsGround` arm skips. Without a target the shared ranged brain falls through to
/// `Idle` and its reload gate (`:12938-12942`), handled by the fallthrough before `move_by_state`.
///
pub(super) fn ground_state(next: u8, has_target: bool, in_range: bool) -> u8 {
    if has_target && !in_range && next == state::ADVANCE {
        state::ALERT
    } else {
        next
    }
}

/// Port of `z()` (`c3e6031.pretty.js:12976-12995`): the goal a holds-ground unit gets, `None`
/// when it should stand.
///
/// Inside `minDistance` it backs off at `walkSpeed * 0.5` (`:12993`, `D` = 0.5); at or beyond it
/// the bundle sets no goal at all. The charge sidestep above that (`:12981-12990`) needs a charge
/// speed this port does not route through a holds-ground unit, so it is not reachable here.
pub(super) fn hold_position(w: &World, i: usize, p: Vec2) -> Option<Vec2> {
    let def = &UNIT_DEFS[w.units[i].def];
    let dx = p.x - w.units[i].pos.x;
    let dy = p.y - w.units[i].pos.y;
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    // The bundle measures centre to centre against `minDistance`.
    if d >= def.min_distance {
        return None;
    }
    let speed = def.walk_speed.unwrap_or(60.0) * HOLD_BACK;
    Some(Vec2 {
        x: -dx / d * speed,
        y: -dy / d * speed,
    })
}

/// Extracted `D` (`c3e6031.pretty.js:12975`): a holds-ground unit backs off at `walkSpeed * 0.5`.
const HOLD_BACK: f32 = 0.5;

pub(super) fn brake(w: &mut World, i: usize, dt: f32) {
    w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
    let m = motion::motion_for(w.units[i].def);
    let drop = m.decel * dt;
    let speed = (w.units[i].vel.x.det_powi(2) + w.units[i].vel.y.det_powi(2)).sqrt();
    if speed <= drop || speed < 1e-6 {
        w.units[i].vel.x = 0.0;
        w.units[i].vel.y = 0.0;
    } else {
        w.units[i].vel.x -= w.units[i].vel.x / speed * drop;
        w.units[i].vel.y -= w.units[i].vel.y / speed * drop;
    }
}

pub(super) fn step_speed(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.run_speed
        .unwrap_or(100.0)
        .min(def.max_speed.unwrap_or(120.0))
}

pub(super) fn integrate(w: &mut World, i: usize, dt: f32) {
    // Water pace is set by terrain() after the move, so this uses last tick's.
    let pace = w.units[i].water_pace;
    w.units[i].pos.x += w.units[i].vel.x * dt * pace;
    w.units[i].pos.y += w.units[i].vel.y * dt * pace;
    w.units[i].pos.x = w.units[i].pos.x.clamp(0.0, w.w);
    w.units[i].pos.y = w.units[i].pos.y.clamp(0.0, w.h);
    if w.units[i].cooldown > 0.0 {
        w.units[i].cooldown -= dt;
    }
}

#[cfg(test)]
#[path = "flee_threat_tests.rs"]
mod flee_threat_tests;

#[cfg(test)]
#[path = "blind_wander_tests.rs"]
mod blind_wander_tests;

#[cfg(test)]
#[path = "hold_alert_tests.rs"]
mod hold_alert_tests;
