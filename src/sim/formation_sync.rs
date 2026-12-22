//! Cohort-level formation bookkeeping moved out of `world.rs`: contact
//! reporting, charge-end re-layout, the periodic re-layout trigger, the front
//! wheel, and centroid/off refresh.
//!
//! Mirrors `c3e6031.pretty.js:5912`, `:5915-5953`, `:2871-2922` (`:2915-2921`)
//! and `reportContact` `:2850-2862`.

#[path = "formation_wheel.rs"]
mod formation_wheel;

use super::layout_cohort;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::roman_march;
use crate::sim::world::World;

pub fn sync_cohort_formations(w: &mut World, dt: f32) {
    // `groups.update` (`:2911`) centres each group before the formation pass
    // reads `cx/cy` for `reportContact` and the wheel.
    update_cohort_centroids(w);
    for g in 0..w.cohorts.len() {
        // The port's slice of `groups.update` (`:2889-2922`): sum the member
        // threat vectors, report a contact for every member holding a live
        // target, at any range (`reportContact`, `:2850-2862`, called at
        // `:6085-6088`), age the contact, and read `inContact` from
        // `markEngaged` (`:2865`), which fires at the body-contact distance
        // below, not at the Charge emit ring (`:5620-5623`).
        let mut members = 0u32;
        let mut drilled = false;
        let mut px = 0.0f32;
        let mut py = 0.0f32;
        let mut pt = 0.0f32;
        let mut in_contact = false;
        let mut contacts: Vec<(f32, f32)> = Vec::new();
        for u in w.units.iter().filter(|u| u.alive && u.cohort == g as i32) {
            members += 1;
            if UNIT_DEFS[u.def].drilled {
                drilled = true;
            }
            px += u.threat_x;
            py += u.threat_y;
            pt += u.threat;
            let Some(t) = u.target else { continue };
            let Some(v) = w.units.get(t).filter(|v| v.alive) else {
                continue;
            };
            let dx = v.pos.x - u.pos.x;
            let dy = v.pos.y - u.pos.y;
            contacts.push((v.pos.x, v.pos.y));
            // `markEngaged` fires when `d <= radius[i] + radius[n] + 14 + 10`
            // (`c3e6031.pretty.js:5631-5633`), an inclusive test.
            let contact = u.radius + v.radius + 24.0;
            if dx * dx + dy * dy <= contact * contact {
                in_contact = true;
            }
        }
        {
            // `reportContact(g, x, y, t.time)` (`:6088`): the streak clock
            // reads the sim clock, not a per-cohort accumulator.
            let now = w.time;
            let c = &mut w.cohorts[g];
            c.in_contact = in_contact;
            c.pressure_x = px;
            c.pressure_y = py;
            c.pressure_total = pt;
            let mut reported = false;
            for &(x, y) in &contacts {
                reported |= formation_wheel::report_contact(c, x, y, now);
            }
            if !reported && members > 0 {
                c.contact_age += dt;
            }
        }
        if w.cohorts[g].charging {
            // The bundle's charging branch (`:5901-5913`) returns before the
            // periodic re-layout and the wheel: only a release after 3 s
            // without contact clears the flag, turns the front to the intel
            // centroid when one was recorded, and re-lays the cohort.
            w.cohorts[g].marching = false;
            w.cohorts[g].wheeling = false;
            let now = w.time;
            roman_march::track_stamp(&mut w.cohorts[g], members > 0, drilled, now);
            let c = &w.cohorts[g];
            let release = c.contact_age > 3.0 && !c.in_contact;
            let front = if c.has_intel {
                (c.intel_y - c.cy).det_atan2(c.intel_x - c.cx)
            } else {
                c.front
            };
            if release {
                w.cohorts[g].charging = false;
                w.cohorts[g].front = front;
                layout_cohort(w, g, false);
            }
            continue;
        }
        let laid = w.cohorts[g].laid_out;
        let size = w.cohorts[g].size;
        if laid > 0 && size < laid && (w.tick % 12) == (g as u64 % 12) {
            layout_cohort(w, g, false);
        }
        // `:5899`: only a drilled, non-empty cohort wheels.
        if drilled && members > 0 {
            formation_wheel::wheel(&mut w.cohorts[g], dt);
        }
        let now = w.time;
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
        if let Some(c) = w.cohorts.get_mut(g) {
            c.cx = cx / n;
            c.cy = cy / n;
            c.off_x = cx / n - hx / n;
            c.off_y = cy / n - hy / n;
        }
    }
}
