//! Unit and terrain visual library.
//!
//! Every brush draws the shape the reference shader draws for it (`c3e6031.pretty.js`, the
//! DRAW_UNITS program): one shared bean body for the humanoids with per-brush kit, and separate
//! SDFs for the beasts, snake, mine, peel and props. `assets/data/unit-geometry.json` holds those
//! silhouettes as closed loops with their holes marked, generated once by `tools/geom/gen.ts` from
//! the transcribed SDFs, so this module only parses and draws them.
//!
//! The same file carries each brush's pose extremes (the branches the shader takes on an animation
//! state: a zombie's jaw, a sniper lying prone, an ape hanging, a snake striking, a Roman's
//! `romanV` looks) and the three ground layers as the masks their own fragment shaders sample.
//! `silhouette_pose` resolves a pose to its loops; `silhouette` is `silhouette_pose(_, Pose::Rest)`.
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

mod draw;
pub use draw::*;

mod store;

/// A closed loop of the drawn silhouette, in body radii from the unit's feet. `hole` comes from the
/// file so a reader and the tests can tell an eye socket from an outline; the even-odd fill rule is
/// what actually cuts it when drawing.
#[derive(Clone, Copy)]
pub struct Loop {
    pub pts: &'static [(f32, f32)],
    #[allow(dead_code)]
    pub hole: bool,
}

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

/// One pose's drawn silhouette, keyed by the name it came into the file under.
#[derive(Clone, Copy)]
pub struct PoseDesc {
    pub name: &'static str,
    pub loops: &'static [Loop],
    /// Height of the posed silhouette, in body radii (feet 0 to highest ink).
    #[cfg_attr(not(test), allow(dead_code))]
    pub height: f32,
}

/// One brush's silhouette.
#[derive(Clone, Copy)]
pub struct SilDesc {
    pub loops: &'static [Loop],
    /// The pose extremes the shader branches on for this brush, empty when it has none.
    pub poses: &'static [PoseDesc],
    /// The unit's height: feet (0) up to its highest ink, in body radii. The tests hold every brush
    /// inside the quad with it; drawing itself uses the shape's own coordinates.
    #[cfg_attr(not(test), allow(dead_code))]
    pub height: f32,
}

/// Put back if a caller needs a quad budget: the reference's unit quad is 6×4 body radii, and the
/// old 64-point budget is what the stroke-era silhouette could not exceed. Kept so the value is not
/// silently lost, and asserted in the tests.
#[cfg_attr(not(test), allow(dead_code))]
pub const VERTEX_BUDGET: usize = 256;

/// The brushes the reference draws on the shared bean body. Every one carries kit, because the
/// shader gives every bean-drawn shape a hat or a body overlay.
#[cfg_attr(not(test), allow(dead_code))]
pub const BEAN_BRUSHES: &[usize] = &[0, 1, 2, 3, 4, 5, 7, 16, 18, 21];
/// The brushes whose kit the shader's `beanBody`/`beanHeadgear`/`beanWeapon` branches name. In this
/// port that is the same set as the bean brushes: no brush is a kit-less bean.
#[cfg_attr(not(test), allow(dead_code))]
pub const KIT_BRUSHES: &[usize] = &[0, 1, 2, 3, 4, 5, 7, 16, 18, 21];
/// The brushes drawn as their own SDF rather than as a bean.
#[cfg_attr(not(test), allow(dead_code))]
pub const OWN_SHAPE_BRUSHES: &[usize] = &[6, 8, 9, 10, 11, 12, 13, 14, 15, 17, 19, 20];
/// The brushes the reference paints as ground layers, not per-instance units.
#[cfg_attr(not(test), allow(dead_code))]
pub const LAYER_BRUSHES: &[usize] = &[22, 23, 24];
/// The brushes drawn as standalone props (a mine, a peel, a barrel, a tree).
#[cfg_attr(not(test), allow(dead_code))]
pub const PROP_BRUSHES: &[usize] = &[25, 26, 27, 28];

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
    let Some(d) = desc_at(brush.0 as usize) else {
        return empty_slice();
    };
    match pose
        .key()
        .and_then(|k| d.poses.iter().find(|p| p.name == k))
    {
        Some(p) => p.loops,
        None => d.loops,
    }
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
        poses: &[],
        height: 1.0,
    };
    desc_at(brush.0 as usize).unwrap_or(&EMPTY)
}
