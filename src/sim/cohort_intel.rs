//! Cohort-level Hunt intel (`c3e6031.pretty.js:5844-5868`).
//!
//! The bundle does not read `huntRange` as a per-unit "chase past sight" number.
//! Each cohort scans for an enemy cohort centroid inside `huntRange` and stores
//! `hasIntel`/`intelX`/`intelY` for the brain's navigation (`de[u.group[i]]`
//! marks a cohort with live enemies, `:5840`). A non-positive `huntRange` skips
//! the cohort entirely (`:5846`), and a `seesLurkers`/`lurk` filter applies
//! (`:5849-5857`) that this port has no counterpart for.
//!
//! Bounded port: our cohorts are per team, not per unit type, so the cohort's
//! range is the widest `huntRange` among its living members, an unlimited
//! member keeping the cohort unlimited. The two faction teams stand in for the
//! bundle's faction mask. Per-type cohorts and the lurk filter are deferred.

use super::defs::UNIT_DEFS;
use super::world::World;
use crate::types::Vec2;

/// Refresh every cohort's intel on the bundle's cadence (`:5823`): only when
/// `tick % 15 == 0` and not holding. `Battle::tick` skips a held world (`:39-48`),
/// which matches the bundle's `t.holding` gate; a direct call here checks only
/// the tick modulo. Off-cadence ticks leave `hasIntel` untouched, as the bundle
/// returns before clearing it.
pub fn pass(w: &mut World) {
    if !w.tick.is_multiple_of(15) {
        return;
    }
    let n = w.cohorts.len();
    if n == 0 {
        return;
    }
    let mut cx = vec![0.0f32; n];
    let mut cy = vec![0.0f32; n];
    let mut count = vec![0u32; n];
    let mut hunt = vec![0.0f32; n];
    let mut faction = vec![0u8; n];
    for u in &w.units {
        if !u.alive || u.is_prop() || u.cohort < 0 {
            continue;
        }
        let g = u.cohort as usize;
        if g >= n {
            continue;
        }
        cx[g] += u.pos.x;
        cy[g] += u.pos.y;
        count[g] += 1;
        hunt[g] = hunt[g].max(UNIT_DEFS[u.def].hunt_range);
        faction[g] = u.team;
    }
    let mut centre = vec![Vec2::default(); n];
    for g in 0..n {
        if count[g] > 0 {
            centre[g] = Vec2 {
                x: cx[g] / count[g] as f32,
                y: cy[g] / count[g] as f32,
            };
        }
    }
    let now = w.time;
    for g in 0..n {
        let c = &mut w.cohorts[g];
        // `r = hasIntel[g]` is captured before the scan zeroes it (`:5845-5846`).
        let had = c.has_intel;
        c.has_intel = false;
        if count[g] == 0 || hunt[g] <= 0.0 {
            continue;
        }
        // `r < d` with `d = huntRange^2` (`:5850`, `:5862`): strict, closest wins.
        let mut best = hunt[g] * hunt[g];
        let mut found = None;
        for (t, q) in centre.iter().enumerate() {
            if t == g || count[t] == 0 || faction[t] == faction[g] {
                continue;
            }
            let dx = q.x - centre[g].x;
            let dy = q.y - centre[g].y;
            let d2 = dx * dx + dy * dy;
            if d2 < best {
                best = d2;
                found = Some(*q);
            }
        }
        if let Some(q) = found {
            c.has_intel = true;
            c.intel_x = q.x;
            c.intel_y = q.y;
            // `1 === hasIntel[g] && 0 === r && (intelSince[g] = time)` (`:5868`):
            // only the acquisition edge stamps, so a held sighting keeps the
            // original clock and the reaction delay never re-arms.
            if !had {
                c.intel_since = now;
            }
        }
    }
}

/// Extracted lane pull `l` (`c3e6031.pretty.js:11824`): how far the projection
/// pulls a point back onto the member's lane, 0.85.
const LANE_PULL: f32 = 0.85;

/// Extracted `v` (`c3e6031.pretty.js:11880-11892`): project a group-space point
/// onto the line through the cohort centroid parallel to the member's own lane.
/// `(v, y)` is the member's offset from the centroid, `w` its along-lane part, so
/// the perpendicular residue `(v - w*f, y - w*m)` is scaled by [`LANE_PULL`].
pub fn lane_point(w: &World, i: usize, g: usize, px: f32, py: f32) -> Vec2 {
    let c = &w.cohorts[g];
    let ex = px - c.cx;
    let ey = py - c.cy;
    let d = (ex * ex + ey * ey).sqrt();
    let d = if d == 0.0 { 1.0 } else { d };
    let f = ex / d;
    let m = ey / d;
    let vx = w.units[i].pos.x - c.cx;
    let vy = w.units[i].pos.y - c.cy;
    let along = vx * f + vy * m;
    Vec2 {
        x: px + (vx - along * f) * LANE_PULL,
        y: py + (vy - along * m) * LANE_PULL,
    }
}

/// Extracted movement helper `m` (`c3e6031.pretty.js:11849-11878`), the group
/// memory reader every unit brain calls before its own movement. With a fresh
/// contact (`contactAge < memory`) and an expired reaction
/// (`time - contactSince >= reactTime`) it heads for the stored contact point;
/// else with intel and `time - intelSince >= reactTime`, the intel centroid;
/// else it falls back to the body's velocity at `speed`, but only in `Advance`
/// and only above `0.3 * speed`. The chosen point is projected onto the lane,
/// refused inside 24 px, and otherwise approached at `speed`.
///
/// Returns the goal velocity when the bundle returns true, `None` when it
/// returns false. The bundle also writes `state = Advance` on the true path;
/// the caller owns that write, as it owns every other state change here.
pub fn reaction_goal(w: &World, i: usize, speed: f32, memory: f32) -> Option<Vec2> {
    let u = &w.units[i];
    let g = u.cohort;
    if g < 0 {
        return None;
    }
    let g = g as usize;
    let c = w.cohorts.get(g)?;
    let fresh = c.contact_age < memory;
    let intel = c.has_intel;
    let point = if fresh && w.time - c.contact_since >= u.react_time {
        Vec2 {
            x: c.contact_x,
            y: c.contact_y,
        }
    } else if intel && w.time - c.intel_since >= u.react_time {
        Vec2 {
            x: c.intel_x,
            y: c.intel_y,
        }
    } else {
        let r = (u.vel.x * u.vel.x + u.vel.y * u.vel.y).sqrt();
        if (!fresh && !intel) || u.state != super::state::ADVANCE || r < 0.3 * speed {
            return None;
        }
        return Some(Vec2 {
            x: u.vel.x / r * speed,
            y: u.vel.y / r * speed,
        });
    };
    let p = lane_point(w, i, g, point.x, point.y);
    let dx = p.x - u.pos.x;
    let dy = p.y - u.pos.y;
    if dx * dx + dy * dy < 576.0 {
        return None;
    }
    let len = (dx * dx + dy * dy).sqrt();
    Some(Vec2 {
        x: dx / len * speed,
        y: dy / len * speed,
    })
}

#[cfg(test)]
#[path = "cohort_intel_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cohort_reaction_tests.rs"]
mod reaction_tests;
