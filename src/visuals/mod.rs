//! Unit and terrain visual library.
//!
//! Every brush draws the shape the reference shader draws for it (`c3e6031.pretty.js`, the
//! DRAW_UNITS program): one shared bean body for the humanoids with per-brush kit, and separate
//! SDFs for the beasts, snake, mine, peel and props. `assets/data/unit-geometry.json` holds those
//! silhouettes as closed loops with their holes marked, generated once by `tools/geom/gen.ts` from
//! the transcribed SDFs, so this module only parses and draws them.
//!
//! The same file carries the **layers** the shader paints separately (the body, the feet, the eye
//! whites, the pupils and the kit, each with its own colour and in the shader's own order), each
//! brush's pose extremes (a zombie's jaw, a sniper prone, an ape hanging, a snake striking, a
//! Roman's `romanV` looks), the **walk** tables (reach and lift), and the three ground layers as
//! the masks their own fragment shaders sample. `layers_pose` resolves a pose to what is drawn.
//!
//! Coordinates in the file are body radii from the unit's feet, -y up. The unit's quad spans
//! ±3 body radii across, as the reference's does, so one body radius is `quad / 6` points and the
//! feet sit on the quad's baseline. A giant is therefore tall and a snake low and long, which is
//! the whole point of drawing real shapes.

use crate::types::BrushId;

#[cfg(test)]
mod sdf;
#[cfg(test)]
mod sdf_prim;
#[cfg(test)]
mod tests;

mod palette;
pub use palette::*;

mod shade;
pub use shade::*;

mod motion;
pub use motion::*;

mod frame;
mod giant;
pub use giant::*;
mod giant_eye;
pub use giant_eye::*;
mod giant_club;
pub use giant_club::*;
mod giant_hoist;
pub use giant_hoist::*;

mod draw;
pub use draw::*;

mod skeleton;

mod silhouette;
pub use silhouette::*;

mod canopy;
pub use canopy::*;

mod walk;
pub use walk::*;

mod hill;
pub use hill::*;
mod hill_mound;

mod catalogue;
mod desc;
mod geo_shapes;
pub use catalogue::*;

mod store;
pub use desc::*;

/// A pose the shader branches on for a unit's animation state. A brush draws its rest silhouette
/// unless it has a branch for the pose asked for; `Rest` always means the resting silhouette.
///
/// The families and the shader branch each one names are documented in `tools/geom/poses.ts` with
/// line citations: Zombie jaw, Sniper prone, Ape hang, Snake agape (the gorgon-like serpent; the
/// catalogue has no Gorgon brush), and the Roman `romanV` variants 0..4.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    /// The resting silhouette: what `silhouette` draws.
    Rest,
    /// A zombie's jaw gaping wide, about to bite (shader `jaw` 1.6).
    JawOpen,
    /// A zombie's jaw clamped shut in the bite (shader `jaw` 0, the teeth).
    JawShut,
    /// A sniper lying prone, stretched out along the ground.
    Prone,
    /// An ape hanging from a tree by one arm.
    Hang,
    /// A snake's jaws agape, striking.
    Agape,
    /// A Roman's look, `romanV` 0..4 (plume/bronze, brush crest/pilum, cheek guards, gold, shield wall).
    Roman(u8),
}

/// The `romanV` look names, in variant order; `Pose::Roman(n)` indexes this.
const ROMAN_KEYS: [&str; 5] = ["roman0", "roman1", "roman2", "roman3", "roman4"];

impl Pose {
    /// The pose's key in the geometry file, or `None` for `Rest` (which uses the base loops).
    fn key(self) -> Option<&'static str> {
        Some(match self {
            Pose::Rest => return None,
            Pose::JawOpen => "jaw-open",
            Pose::JawShut => "jaw-shut",
            Pose::Prone => "prone",
            Pose::Hang => "hang",
            Pose::Agape => "agape",
            Pose::Roman(n) => *ROMAN_KEYS.get(n as usize)?,
        })
    }
}

/// The silhouette pose a snapshot's `(pose, variant)` pair names, or `Pose::Rest` for an id the
/// renderer does not know (including the walk state, whose animation a static silhouette cannot
/// carry). Keeping the mapping here means `src/sim/pose.rs` owns the ids and this module owns
/// what each one draws.
pub fn pose_from_id(id: u8, variant: u8) -> Pose {
    match id {
        crate::sim::pose::POSE_JAW_OPEN => Pose::JawOpen,
        crate::sim::pose::POSE_JAW_SHUT => Pose::JawShut,
        crate::sim::pose::POSE_PRONE => Pose::Prone,
        crate::sim::pose::POSE_HANG => Pose::Hang,
        crate::sim::pose::POSE_AGAPE => Pose::Agape,
        crate::sim::pose::POSE_ROMAN => Pose::Roman(variant.min(4)),
        _ => Pose::Rest,
    }
}

fn empty_slice() -> &'static [Loop] {
    &[]
}

fn desc_at(i: usize) -> Option<&'static SilDesc> {
    store::descs().get(i)
}

/// The resting silhouette of a brush. This is `silhouette_pose(brush, Pose::Rest)`: the existing
/// call keeps its exact meaning while the pose-aware path sits beside it.
pub fn silhouette(brush: BrushId) -> &'static [Loop] {
    silhouette_pose(brush, Pose::Rest)
}

/// The silhouette a brush draws in a given pose, as the shader's branch at that state shapes it.
/// `Pose::Rest` and any pose the brush has no branch for fall back to the resting silhouette, so a
/// caller can always pass the pose its unit state maps to.
pub fn silhouette_pose(brush: BrushId, pose: Pose) -> &'static [Loop] {
    resolved_for(brush, pose).map_or(empty_slice(), |d| d.loops)
}

/// The named pose of `brush` the shader branches on for `pose`, if it has one.
fn named_pose(brush: BrushId, pose: Pose) -> Option<&'static PoseDesc> {
    let d = desc_at(brush.0 as usize)?;
    let key = pose.key()?;
    d.poses.iter().find(|p| p.name == key)
}

/// The description a brush draws in `pose`: the named pose's when it has one, else the resting one.
pub(crate) fn resolved_for(brush: BrushId, pose: Pose) -> Option<Resolved> {
    if let Some(p) = named_pose(brush, pose) {
        return Some(Resolved {
            loops: p.loops,
            layers: p.layers,
        });
    }
    let d = desc_at(brush.0 as usize)?;
    Some(Resolved {
        loops: d.loops,
        layers: d.layers,
    })
}

/// The layers a brush draws in `pose`, in the shader's paint order. Empty for an unknown brush, so
/// a caller can test `is_empty()`.
pub fn layers_pose(brush: BrushId, pose: Pose) -> &'static [LayerDesc] {
    resolved_for(brush, pose).map_or(&[], |d| d.layers)
}

/// The walk table for a brush: a brush the shader gives no legs to reports `has == false` and zero
/// reach, so its feet stay where the geometry put them.
pub fn walk_of(brush: BrushId) -> WalkDesc {
    store::walks()
        .get(brush.0 as usize)
        .copied()
        .unwrap_or(WalkDesc::REST)
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn silhouette_by_index(i: usize) -> &'static [Loop] {
    desc_at(i).map_or(empty_slice(), |d| d.loops)
}

/// The brush's silhouette description, including the poses it branches on and its height in body
/// radii. An unknown brush gets the empty description, so a caller can test `loops.is_empty()`.
pub fn desc(brush: BrushId) -> &'static SilDesc {
    static EMPTY: SilDesc = SilDesc {
        loops: &[],
        layers: &[],
        poses: &[],
        height: 1.0,
    };
    desc_at(brush.0 as usize).unwrap_or(&EMPTY)
}
