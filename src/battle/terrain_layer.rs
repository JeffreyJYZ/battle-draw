//! The painted terrain: each kind as the mask its own fragment shader samples.
//!
//! The three ground layers are shaders over a per-cell mask, not flat fills
//! (`c3e6031.pretty.js:22220` water, `:22224` ice, `:22228` walls). `src/visuals` holds the masks
//! themselves (`tools/geom/masks.ts` generates them), so this file says which colour each layer's
//! shading lands on and dispatches the detail each shader paints on top of it.
//!
//! What is geometry is drawn: a wall's face under its top with its block courses, flagstone
//! joints, chips and crack net (`terrain_wall.rs`); the water's real per-cell depth ramp with its
//! wobbled shore, moving wave bands and half-depth line (`terrain_water.rs`); the ice sheet with
//! its crack-level Voronoi net, lake tint and sheen (`terrain_ice.rs`). What needs a per-pixel
//! derivative or a live noise texture is named as approximated in the module that draws its
//! closest static form.
//!
//! This module is the dispatch: it walks the snapshot's footprints in order and calls each
//! kind's drawer. The ice ribbon and its end caps live in `terrain_layer_ice.rs`; the props
//! (their silhouettes, their mask frame and the kind mapping) in `terrain_layer_props.rs`.

use crate::sim::snapshot::{SnapTerrain, Snapshot};
use rune::Shape;

use super::{terrain_detail, terrain_ice, terrain_wall, terrain_water};

#[path = "terrain_layer_ice.rs"]
mod ice_run;
#[path = "terrain_layer_props.rs"]
mod props;

pub use props::{kind_of, prop_scale};

/// Kinds, in `SnapTerrain::kind`'s numbering (`src/sim/snapshot.rs`).
pub const KIND_WALL: u8 = 0;
pub const KIND_WATER: u8 = 1;
pub const KIND_ICE: u8 = 2;

/// The brush each kind is drawn from: the catalogue's terrain brushes are ids 22..28 in kind
/// order (`src/sim/terrain.rs`).
pub fn brush_of(t: &SnapTerrain) -> crate::types::BrushId {
    crate::types::BrushId(22 + t.kind as u32)
}

/// Paint every terrain footprint, in the order the snapshot carries them (the sim's own, so a
/// later stamp covers an earlier one as it does in the reference's layer pass). `time` is the
/// battle clock, for the shaders whose surface moves.
pub fn draw(sh: &mut Shape, snap: &Snapshot, time: f32) {
    // One merge of the water field per frame, read by every ice sheet over it. The merged grid
    // is only read by an ice sheet with no water window of its own that tints its lake from the
    // water around it, so a field with no ice (or where every lake sheet carries its own window,
    // or sits on land) skips the merge entirely.
    let needs_deep = snap
        .terrains
        .iter()
        .any(|t| t.kind == KIND_ICE && t.water.is_none() && t.ice.as_ref().is_some_and(|s| s.lake));
    let deep = needs_deep.then(|| terrain_ice::deep_grid(snap)).flatten();
    // The water shader samples one mask over the whole battle and draws it once
    // (`c3e6031.pretty.js:24503-24516`), so the layer is drawn once from the merged field at the
    // first water row's place in the order; overlapping dabs cannot double-paint.
    let water = terrain_water::union(&snap.terrains);
    // Ice dabs stamp at the same fixed spacing as water's, so a narrow stroke's sheets sit
    // apart with a seam line at every dab edge. Close consecutive sheets bridge with a
    // ribbon in the sheet ink (the bundle's capsule along the stroke) and drop their rim
    // lines, which would otherwise cross the run; an isolated sheet keeps its rim.
    let ice_rows: Vec<usize> = snap
        .terrains
        .iter()
        .enumerate()
        .filter(|(_, t)| t.kind == KIND_ICE)
        .map(|(i, _)| i)
        .collect();
    let mut rim = vec![true; snap.terrains.len()];
    let mut ribbon_next: Vec<Option<usize>> = vec![None; snap.terrains.len()];
    let mut bridged_prev = vec![false; snap.terrains.len()];
    for w in ice_rows.windows(2) {
        let (a, b) = (&snap.terrains[w[0]], &snap.terrains[w[1]]);
        let d = (b.pos.x - a.pos.x).hypot(b.pos.y - a.pos.y);
        if d > 0.0 && d <= super::terrain_water_union::BRIDGE_DIST * (a.radius + b.radius) {
            rim[w[0]] = false;
            rim[w[1]] = false;
            ribbon_next[w[0]] = Some(w[1]);
            bridged_prev[w[1]] = true;
        }
    }
    // A run's end dab exposes its mask chip as a white notch inside the sheet's own edge.
    // Cap each end dab with a butt-ended bar in the sheet ink, from its centre out to the
    // mask's far edge along the run, drawn under the dab fill so the chip shows ink beneath
    // instead of canvas: the run terminates at its own edge, no tile missing.
    let mut cap_end: Vec<Option<[f32; 2]>> = vec![None; snap.terrains.len()];
    for &i in &ice_rows {
        let (has_next, has_prev) = (ribbon_next[i].is_some(), bridged_prev[i]);
        if has_next == has_prev {
            continue;
        }
        let t = &snap.terrains[i];
        let n = &snap.terrains[if has_next {
            ribbon_next[i].expect("has next")
        } else {
            ice_rows[ice_rows.iter().position(|&j| j == i).expect("ice row") - 1]
        }];
        let (dx, dy) = (t.pos.x - n.pos.x, t.pos.y - n.pos.y);
        let len = dx.hypot(dy).max(1e-6);
        let dir = [dx / len, dy / len];
        let loops = terrain_detail::mask(brush_of(t), t.pos, prop_scale(t.kind, t.radius));
        let extent = loops
            .iter()
            .flatten()
            .map(|p| (p[0] - t.pos.x) * dir[0] + (p[1] - t.pos.y) * dir[1])
            .fold(0.0f32, f32::max);
        cap_end[i] = Some([t.pos.x + dir[0] * extent, t.pos.y + dir[1] * extent]);
    }
    let mut water_done = false;
    for (i, t) in snap.terrains.iter().enumerate() {
        if t.kind == KIND_WATER
            && t.water.is_some()
            && let Some(u) = &water
        {
            if !water_done {
                terrain_water::draw_union(sh, u, time);
                water_done = true;
            }
            continue;
        }
        let ribbon = ribbon_next[i].map(|j| &snap.terrains[j]);
        draw_one(sh, t, deep.as_ref(), rim[i], ribbon, cap_end[i]);
    }
}

fn draw_one(
    sh: &mut Shape,
    t: &SnapTerrain,
    deep: Option<&terrain_ice::DeepGrid>,
    rim: bool,
    ribbon: Option<&SnapTerrain>,
    cap: Option<[f32; 2]>,
) {
    let brush = brush_of(t);
    // A prop's mask is drawn at its real footprint: the masks are authored with one unit about
    // the prop's radius (`tools/geom/masks.ts`, a wall ridge ±1.15 units for a footprint of
    // `radius`), and a unit's quad is six radii across, so the frame is `6 * radius`. A mine is
    // the one exception: its mask is authored in the mine quad's half extent (`MINE_HALF`, twice
    // `MINE_R`, `c3e6031.pretty.js:22209`), so it takes twice that. At the old `2 * radius` every
    // prop drew a third of its size and a wall stamp read as a tent.
    let quad = prop_scale(t.kind, t.radius);
    match t.kind {
        KIND_WALL => terrain_wall::draw(sh, brush, t, quad),
        KIND_WATER => terrain_water::draw_fallback(sh, brush, t, quad),
        KIND_ICE => {
            if let Some(next) = ribbon {
                ice_run::ice_ribbon(sh, t, next, quad);
            }
            if let Some(end) = cap {
                ice_run::ice_cap(sh, t, end, quad);
            }
            let under = terrain_ice::underlay(deep, t);
            terrain_ice::draw(sh, brush, t, quad, under.as_ref(), rim);
        }
        _ => props::prop(sh, brush, t, quad),
    }
}

#[cfg(test)]
#[path = "terrain_layer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "terrain_layer_footprint_tests.rs"]
mod footprint_tests;

#[cfg(test)]
#[path = "terrain_water_ice_tests.rs"]
mod water_ice_tests;

#[cfg(test)]
#[path = "terrain_ice_stroke_tests.rs"]
mod ice_stroke_tests;

#[cfg(test)]
#[path = "terrain_run_ends_tests.rs"]
mod run_ends_tests;
