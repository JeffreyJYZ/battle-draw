//! The tree canopy's front pass: the leaves a unit behind a tree is under, cut where a perched
//! or hanging unit sits among them.
//!
//! The reference draws the tree in the same y-sorted pass as the units, then cuts a unit's own
//! ink where the leaves in front of it are (`c3e6031.pretty.js:22213`). This port has no
//! per-pixel cut, so the same section is removed from a front canopy drawn over the units: the
//! canopy's loop is filled even-odd with the cut rows as holes, and the scalloped leaf edge is
//! inked across the climber (`perch.rs` holds the shader's numbers and the cut itself).
//!
//! The front pass sits after the whole unit pass, while the reference sorts tree and unit
//! together by y: a unit standing in front of a tree is therefore under its front canopy here,
//! where the reference would draw it over. The canopy is a few px across at the drawn tree's
//! size, so the overlap is the leaves' own edge, and the cut is what the pass exists for.

use super::perch::{climber, hole, ink, leaf_edge, on_tree};
use super::terrain_detail::{Poly, line};
use super::terrain_layer::kind_of;
use crate::sim::snapshot::Snapshot;
use crate::visuals;
use rune::Shape;

/// One tree's front canopy: its terrain index, the canopy outline drawn for it, the holes cut
/// into it, and the edges to ink.
type Cuts = Vec<(usize, Vec<[f32; 2]>, Vec<Poly>, Vec<Vec<[f32; 2]>>)>;

/// Draw the canopy in front of the units, one fill per tree, with a perched or hanging unit's
/// section cut out of it.
pub fn draw(sh: &mut Shape, snap: &Snapshot, order: &[usize]) {
    let green = super::ground::terrain_color(kind_of(6));
    // One row per tree: its terrain index, its canopy outline (walked once here, reused by the
    // cut and the fill), the holes cut into its front canopy, and the edges to ink. Built from
    // the units first so the cost is the climbers the field has, not every tree.
    let mut rows: Cuts = snap
        .terrains
        .iter()
        .enumerate()
        .filter(|(_, t)| t.kind == 6 && t.canopy > 0.0)
        .map(|(ti, t)| {
            let canopy =
                visuals::canopy_points(t.pos, super::terrain_layer::prop_scale(t.kind, t.radius));
            (ti, canopy, Vec::new(), Vec::new())
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    for &i in order {
        let u = &snap.units[i];
        if !climber(u) {
            continue;
        }
        // The nearest tree it holds: the reach is the canopy's, or the ape's own offset.
        let mut best: Option<(usize, f32)> = None;
        for (row, (ti, ..)) in rows.iter().enumerate() {
            let t = &snap.terrains[*ti];
            let reach = t.canopy.max(30.0) + 8.0;
            let d = (u.pos.x - t.pos.x).abs().max((u.pos.y - t.pos.y).abs());
            if d > reach || !on_tree(u, t) {
                continue;
            }
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((row, d));
            }
        }
        let Some((row, _)) = best else {
            continue;
        };
        // The tree's own drawn frame, never a smaller canopy: the cut has to land where the
        // leaves in the back pass are, or a climber is cut outside its tree.
        let h = hole(&rows[row].1, u);
        if h.len() >= 3 {
            let e = leaf_edge(u);
            rows[row].2.push(h);
            rows[row].3.push(e);
        }
    }
    for (_, canopy, holes, edges) in rows {
        if canopy.len() < 3 {
            continue;
        }
        let mut path = rune::shape::Path::new().polygon(canopy);
        for h in holes {
            path = std::mem::take(&mut path).polygon(h);
        }
        *sh = std::mem::take(sh).fill_path_with(
            &path,
            rune::shape::FillRule::EvenOdd,
            rune::Color {
                r: green.0,
                g: green.1,
                b: green.2,
                a: 1.0,
            },
        );
        // The leaves' edge last, over the cut, as the shader paints it over the unit.
        for edge in edges {
            line(sh, &edge, 1.0, ink());
        }
    }
}

#[cfg(test)]
#[path = "canopy_front_tests.rs"]
mod tests;
