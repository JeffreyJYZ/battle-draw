//! The poses the shader branches on for a unit's animation state, and the snapshot id that maps
//! to each.
//!
//! Split from `mod.rs` so the module index stays an index: this is the vocabulary, and the file's
//! own doc lists where each branch is documented.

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
    pub(super) fn key(self) -> Option<&'static str> {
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
