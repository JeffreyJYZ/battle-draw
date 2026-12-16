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

/// Refresh every cohort's intel once per tick, before perception reads sight.
pub fn pass(w: &mut World) {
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
    for g in 0..n {
        let c = &mut w.cohorts[g];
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
        }
    }
}

#[cfg(test)]
#[path = "cohort_intel_tests.rs"]
mod tests;
