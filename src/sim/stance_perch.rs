//! The perch pass: a climbing unit takes a live tree, goes up it and comes back down.
//!
//! Two extracted brains keep this state, with the same shape and different constants: the Ape
//! (`c3e6031.pretty.js:17382-17423`, `at()` at `17806-17937`) and the Sniper (`:20648-20696`,
//! `at()` at `20515-20641`). Both publish "how far up" as `more.y = 6 + climb`, which the shader
//! reads as the hang (`:17943`, `APE_HANG_GRIP`, `:22213`).

use crate::sim::fmath::Det;
use crate::sim::pose::{BRUSH_APE, BRUSH_SNIPER};
use crate::sim::stance::target_distance;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;

/// The constants one brain's copy of the pass carries.
struct Spec {
    /// Skip the whole scan while a live target is closer than this, px (`:17396` 220, `:20668` 160).
    skip: f32,
    /// How far a tree can be and still be taken, px (`:17404` 170, `:20676` 150).
    query: f32,
    /// Ticks between re-scans (`:17384` 30, `:20651` 20).
    period: u64,
    /// Seconds to go up (`:17876` 0.9, `:20592` 1.1).
    climb_s: f32,
    /// Give the tree up once a target is inside this, px (`:17828` 110, `:20544` 100).
    release: f32,
    /// Sideways offset from the trunk it climbs, px (`:17817` `30 * h`; the Sniper uses none).
    offset: f32,
    /// The Sniper's perch publishes a shot-dependent `hidden` (`:20633-20638`):
    /// 350 for 1.2 s after it fired, else 90. The Ape's is a flat 80 (`:17877`).
    sniper: bool,
}

const APE: Spec = Spec {
    skip: 220.0,
    query: 170.0,
    period: 30,
    climb_s: 0.9,
    release: 110.0,
    offset: 30.0,
    sniper: false,
};

const SNIPER: Spec = Spec {
    skip: 160.0,
    query: 150.0,
    period: 20,
    climb_s: 1.1,
    release: 100.0,
    offset: 0.0,
    sniper: true,
};

fn spec_for(def: usize) -> Option<&'static Spec> {
    match def {
        BRUSH_APE => Some(&APE),
        BRUSH_SNIPER => Some(&SNIPER),
        _ => None,
    }
}

/// Where a climber on tree `ti` sits, px (`:17817`: `x + 30 * h`, `y + 1`).
fn anchor(w: &World, i: usize, ti: usize, spec: &Spec) -> (f32, f32) {
    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let t = w.terrains[ti].pos;
    (t.x + spec.offset * side, t.y + 1.0)
}

pub(super) fn tick(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let Some(spec) = spec_for(w.units[i].def) else {
        return;
    };
    if w.units[i].stance.perch == 0 {
        // A body with no tree is not concealed: `Mt` zeroes `hidden` on exit
        // (`:11320`) and a descending climber keeps it zero (`:17871`).
        w.units[i].conceal.hidden = 0.0;
        // Extracted `:17870` / `:20596`: a released unit climbs back down to the ground first, and
        // only then may look for another tree.
        if w.units[i].stance.climb > 0.0 {
            let s = &mut w.units[i].stance;
            s.climb = (s.climb - dt / spec.climb_s).max(0.0);
            w.units[i].vel.x = 0.0;
            w.units[i].vel.y = 0.0;
            return;
        }
        assign(w, i, target_distance(w, i, target), spec);
        return;
    }
    let ti = (w.units[i].stance.perch - 1) as usize;
    let dist = target_distance(w, i, target);
    // Extracted `:17841-17857`: the climb ends when the tree is gone or burning, the unit is
    // burning or routing, or a target has closed inside `release`.
    if !tree_ok(w, i, ti)
        || w.units[i].burning > 0.0
        || dist < spec.release
        || w.units[i].state == crate::sim::state::FLEE
    {
        w.units[i].stance.perch = 0;
        w.units[i].conceal.hidden = 0.0;
        return;
    }
    let (ax, ay) = anchor(w, i, ti, spec);
    let p = w.units[i].pos;
    let gap = (ax - p.x).det_hypot(ay - p.y);
    // Extracted `:17847-17854`: while it is still on the ground away from its trunk it walks over
    // instead of climbing, and once it is up a climb that has drifted off is abandoned.
    let reach = w.units[i].radius + w.terrains[ti].radius + 6.0;
    if w.units[i].stance.climb <= 0.0 && gap > reach {
        let len = gap.max(0.001);
        let speed = crate::sim::defs::UNIT_DEFS[w.units[i].def]
            .walk_speed
            .unwrap_or(60.0);
        w.units[i].vel.x = (ax - p.x) / len * speed;
        w.units[i].vel.y = (ay - p.y) / len * speed;
        w.units[i].pos.x = p.x + w.units[i].vel.x * dt;
        w.units[i].pos.y = p.y + w.units[i].vel.y * dt;
        return;
    }
    if gap > reach + 6.0 {
        w.units[i].stance.perch = 0;
        w.units[i].conceal.hidden = 0.0;
        return;
    }
    // Extracted `:17863-17866`: it eases onto the anchor and holds there, with no goal of its own,
    // which is what the brain's early return gives it. Easing here rather than in the brain keeps
    // the pass out of `step_move`'s way: the brain path is shared with the ant colony.
    let ease = (8.0 * dt).min(1.0);
    w.units[i].pos.x += (ax - p.x) * ease;
    w.units[i].pos.y += (ay - p.y) * ease;
    w.units[i].vel.x = 0.0;
    w.units[i].vel.y = 0.0;
    let s = &mut w.units[i].stance;
    s.climb = (s.climb + dt / spec.climb_s).min(1.0);
    // Extracted `:17877` / `:20633-20638`: half way up a climber is concealed,
    // and a perched Sniper stays concealed for 1.2 s after a shot.
    let climb = w.units[i].stance.climb;
    w.units[i].conceal.hidden = if climb < 0.5 {
        0.0
    } else if spec.sniper {
        let u = &w.units[i];
        if u.fired_at > 0.0 && w.time - u.fired_at < 1.2 {
            350.0
        } else {
            90.0
        }
    } else {
        80.0
    };
}

/// Extracted assignment (`:17409-17423`, `:20681-20695`): on a gated tick, take the nearest live
/// tree that no one else already holds.
fn assign(w: &mut World, i: usize, dist: f32, spec: &Spec) {
    // The Ape's brain assigns a tree only at `subState === 0`
    // (`c3e6031.pretty.js:17381`); any other sub-state owns the body, e.g. the
    // landing slam that follows a leap.
    if !spec.sniper && w.units[i].sub_state != 0 {
        return;
    }
    let u = &w.units[i];
    // Extracted `:17386-17392` / `:20655-20661`: nothing to gain while routing, burning, stunned,
    // airborne, or busy going prone.
    if dist < spec.skip
        || u.burning > 0.0
        || u.stun > 0.0
        || u.z > 0.0
        || u.stance.prone > 0.0
        || u.state == crate::sim::state::FLEE
    {
        return;
    }
    let id = u.id as usize;
    let _ = id;
    // Extracted `:17384` / `:20650`: the scan rides its own cadence, not every tick, staggered per
    // unit. The bundle adds a `hash < gate` roll on top; here the period alone is the throttle, so a
    // near tree is taken within one period instead of one period in eight.
    if !(w.tick + i as u64).is_multiple_of(spec.period) {
        return;
    }
    let p = w.units[i].pos;
    let mut best = None;
    let mut best_d = f32::INFINITY;
    for (ti, t) in w.terrains.iter().enumerate() {
        if t.kind != TerrainKind::Tree || t.hp <= 0.0 {
            continue;
        }
        let d = (t.pos.x - p.x).det_hypot(t.pos.y - p.y);
        if d <= spec.query && d < best_d && tree_ok(w, i, ti) {
            best_d = d;
            best = Some(ti);
        }
    }
    if let Some(ti) = best {
        // Extracted `:17418-17423`: the climb starts at the foot of the trunk, so `climb` resets.
        w.units[i].stance.perch = ti as u32 + 1;
        w.units[i].stance.climb = 0.0;
    }
}

/// Extracted `M(units, tree, i)` (`c3e6031.pretty.js:20727-20740`): a live Tree with no other
/// climber already holding it.
fn tree_ok(w: &World, i: usize, ti: usize) -> bool {
    let Some(t) = w.terrains.get(ti) else {
        return false;
    };
    if t.kind != TerrainKind::Tree || t.hp <= 0.0 {
        return false;
    }
    let me = i as u32 + 1;
    !w.units
        .iter()
        .any(|o| o.stance.perch == ti as u32 + 1 && o.id + 1 != me)
}
