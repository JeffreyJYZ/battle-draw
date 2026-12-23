//! Cohort-level formation bookkeeping moved out of `world.rs`, split into the
//! bundle's own phases: `groups.update`, the formation system, and the brain's
//! contact marks.
//!
//! Mirrors `c3e6031.pretty.js:2871-2922` (`groups.update`), `:5894-5954` (the
//! formation system), `reportContact` `:2850-2862` and `markEngaged` `:2864-2866`.

#[path = "formation_wheel.rs"]
mod formation_wheel;

use super::layout_cohort;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::roman_march;
use crate::sim::state;
use crate::sim::world::World;

/// Extracted `groups.update` (`c3e6031.pretty.js:2871-2922`): the pass that
/// runs before every system. It recounts sizes, centres each cohort, sums the
/// member threat vectors, ages `contactAge`, decays `alert`, publishes last
/// tick's `contactNow` as `inContact`, and clears the marks.
pub fn update_cohort_state(w: &mut World, dt: f32) {
    w.recount_cohort_sizes();
    update_cohort_centroids(w);
    for g in 0..w.cohorts.len() {
        let mut members = 0u32;
        let mut px = 0.0f32;
        let mut py = 0.0f32;
        let mut pt = 0.0f32;
        for u in w.units.iter().filter(|u| u.alive && u.cohort == g as i32) {
            members += 1;
            px += u.threat_x;
            py += u.threat_y;
            pt += u.threat;
        }
        let c = &mut w.cohorts[g];
        c.pressure_x = px;
        c.pressure_y = py;
        c.pressure_total = pt;
        if members == 0 {
            // `groups.update` frees an empty group and never touches its
            // aging, `inContact` or `contactNow` (`:2906-2908`); pressure was
            // already zeroed for every group (`:2888`).
            continue;
        }
        c.contact_age += dt;
        if c.alert > 0.0 {
            c.alert = (c.alert - dt).max(0.0);
        }
        c.in_contact = c.contact_now > 0;
        c.contact_now = 0;
    }
}

/// Extracted `reportContact(g, x, y, time)` (`c3e6031.pretty.js:2850-2862`),
/// called from perception for a member holding a live target (`:6085-6088`).
/// It runs after the formation system, so the next tick's `groups.update` ages
/// the fresh contact and the next wheel reads it.
pub fn report_contact(w: &mut World, i: usize, target: usize) {
    let g = w.units[i].cohort;
    if g < 0 {
        return;
    }
    let t = &w.units[target];
    let (x, y) = (t.pos.x, t.pos.y);
    if let Some(c) = w.cohorts.get_mut(g as usize) {
        formation_wheel::report_contact(c, x, y, w.time);
    }
}

/// Extracted `markEngaged(g)` (`c3e6031.pretty.js:2864-2866`), called by the
/// drilled brain when a body is inside its contact ring (`:5631-5633`). The
/// mark is read by the next `groups.update`, exactly as the bundle consumes it.
pub fn mark_engaged(w: &mut World, i: usize, target: usize) {
    let g = w.units[i].cohort;
    if g < 0
        || !UNIT_DEFS[w.units[i].def].drilled
        || w.units[i].stun > 0.0
        || w.units[i].state == state::FLEE
    {
        return;
    }
    let u = &w.units[i];
    let v = &w.units[target];
    let contact = u.radius + v.radius + 24.0;
    let dx = v.pos.x - u.pos.x;
    let dy = v.pos.y - u.pos.y;
    if dx * dx + dy * dy <= contact * contact
        && let Some(c) = w.cohorts.get_mut(g as usize)
    {
        c.contact_now = c.contact_now.saturating_add(1);
    }
}

/// [`report_contact`] for an optional target, so the perception loop stays a
/// single call. Perception skips a blind body (`!T` at `:6056`).
pub fn report_target_contact(w: &mut World, i: usize, target: Option<usize>) {
    if w.units[i].blind {
        return;
    }
    if let Some(t) = target {
        report_contact(w, i, t);
    }
}

/// [`mark_engaged`] for an optional target, so the brain loop stays a single
/// call.
pub fn mark_target_engaged(w: &mut World, i: usize, target: Option<usize>) {
    if let Some(t) = target {
        mark_engaged(w, i, t);
    }
}

/// Extracted formation system (`c3e6031.pretty.js:5894-5954`): the charge
/// release, the periodic re-layout, the front wheel and the march stamp. It
/// reads the `groups.update` centroids and the previous brain's contact.
pub fn sync_cohort_formations(w: &mut World, dt: f32) {
    for g in 0..w.cohorts.len() {
        let mut members = 0u32;
        let mut drilled = false;
        for u in w.units.iter().filter(|u| u.alive && u.cohort == g as i32) {
            members += 1;
            if UNIT_DEFS[u.def].drilled {
                drilled = true;
            }
        }
        let now = w.time;
        let size = w.cohorts[g].size;
        // `:5899-5900`: `alive == 0 || drilled == 0 || size == 0` skips the whole
        // formation system. The animation system's own stamp copy still loops
        // every cohort (`:23836-23846`), so `track_stamp` stays outside the skip.
        if members == 0 || !drilled || size == 0 {
            roman_march::track_stamp(&mut w.cohorts[g], members > 0, drilled, now);
            continue;
        }
        if w.cohorts[g].charging {
            // The bundle's charging branch (`:5901-5913`) returns before the
            // periodic re-layout and the wheel: only a release after 3 s
            // without contact clears the flag, turns the front to the intel
            // centroid when one was recorded, and re-lays the cohort.
            w.cohorts[g].marching = false;
            w.cohorts[g].wheeling = false;
            let c = &w.cohorts[g];
            let release = c.contact_age > 3.0 && !c.in_contact;
            let front = if c.has_intel {
                (c.intel_y - c.cy).det_atan2(c.intel_x - c.cx)
            } else {
                c.front
            };
            roman_march::track_stamp(&mut w.cohorts[g], members > 0, drilled, now);
            if release {
                w.cohorts[g].charging = false;
                w.cohorts[g].front = front;
                layout_cohort(w, g, false);
            }
            continue;
        }
        let laid = w.cohorts[g].laid_out;
        if laid > 0 && size < laid && (w.tick % 12) == (g as u64 % 12) {
            layout_cohort(w, g, false);
        }
        formation_wheel::wheel(&mut w.cohorts[g], dt);
        roman_march::track_stamp(&mut w.cohorts[g], members > 0, drilled, now);
    }
}

pub fn update_cohort_centroids(w: &mut World) {
    for g in 0..w.cohorts.len() {
        let members: Vec<usize> = (0..w.units.len())
            .filter(|&i| w.units[i].alive && w.units[i].cohort == g as i32)
            .collect();
        if members.is_empty() {
            continue;
        }
        let mut cx = 0.0f32;
        let mut cy = 0.0f32;
        let mut hx = 0.0f32;
        let mut hy = 0.0f32;
        for &i in &members {
            cx += w.units[i].pos.x;
            cy += w.units[i].pos.y;
            hx += w.units[i].home_x;
            hy += w.units[i].home_y;
        }
        let n = members.len() as f32;
        // Extracted `groups.radius[g]` (`c3e6031.pretty.js:2912-2914`):
        // `1.5 * sqrt(max(0, sum(x*x + y*y)/n - cx*cx - cy*cy))`. The Boar
        // Advance brain is its one reader (`:22635`).
        let (mx, my) = (cx / n, cy / n);
        let mut spread = 0.0f32;
        for &i in &members {
            let (dx, dy) = (w.units[i].pos.x, w.units[i].pos.y);
            spread += dx * dx + dy * dy;
        }
        let radius = 1.5 * (spread / n - mx * mx - my * my).max(0.0).sqrt();
        if let Some(c) = w.cohorts.get_mut(g) {
            c.cx = mx;
            c.cy = my;
            c.radius = radius;
            c.off_x = cx / n - hx / n;
            c.off_y = cy / n - hy / n;
        }
    }
}
