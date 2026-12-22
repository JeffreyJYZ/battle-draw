//! Cohort-level formation bookkeeping moved out of `world.rs`: charge-end
//! re-layout, the periodic re-layout trigger, and centroid/off refresh.
//!
//! Mirrors `c3e6031.pretty.js:5912`, `:5915`, `:2871-2922` (`:2915-2916`).

use super::layout_cohort;
use crate::sim::world::World;

pub fn sync_cohort_formations(w: &mut World, dt: f32) {
    let reach = crate::sim::charge::CHARGE_RANGE * crate::sim::charge::CHARGE_RANGE;
    for g in 0..w.cohorts.len() {
        // Contact bookkeeping, the port's slice of `groups.update`
        // (`c3e6031.pretty.js:2917-2921`): a member holding a target reports
        // contact and resets `contactAge` (`reportContact`, `:2850-2862`),
        // otherwise it ages by `dt`; `inContact` is the engaged ring
        // (`markEngaged`, `:2865`), which this port reads as the charge ring the
        // old charge-end check already used.
        let mut members = 0u32;
        let mut has_target = false;
        let mut in_contact = false;
        for u in w.units.iter().filter(|u| u.alive && u.cohort == g as i32) {
            members += 1;
            let Some(t) = u.target else { continue };
            let Some(v) = w.units.get(t).filter(|v| v.alive) else {
                continue;
            };
            has_target = true;
            let dx = v.pos.x - u.pos.x;
            let dy = v.pos.y - u.pos.y;
            if dx * dx + dy * dy < reach {
                in_contact = true;
            }
        }
        {
            let c = &mut w.cohorts[g];
            c.in_contact = in_contact;
            if has_target {
                c.contact_age = 0.0;
            } else if members > 0 {
                c.contact_age += dt;
            }
        }
        if w.cohorts[g].charging {
            // The bundle's charging branch (`:5901-5913`) returns before the
            // periodic re-layout: only a release after 3 s without contact
            // clears the flag, turns the front to the intel centroid when one
            // was recorded, and re-lays the cohort.
            let c = &w.cohorts[g];
            let release = c.contact_age > 3.0 && !c.in_contact;
            let front = if c.has_intel {
                (c.intel_y - c.cy).atan2(c.intel_x - c.cx)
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
    }
    update_cohort_centroids(w);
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
