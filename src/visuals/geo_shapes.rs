//! The `serde` shape of `assets/data/unit-geometry.json`, and the validity checks on it.
//!
//! Split from `store.rs` so the file's own structure stays where a reader expects it: the shapes the
//! generator writes, then the leaking parse. Every type here is `Deserialize` only; nothing survives
//! the parse except the `'static` slices `store.rs` builds from these.

use serde::Deserialize;

/// The whole file: the brushes, then the walk tables.
#[derive(Deserialize)]
pub(super) struct GeoFile {
    pub(super) brushes: Vec<GeoEntry>,
    /// One table per brush whose legs the shader steps; a brush absent here draws its rest body.
    #[serde(default)]
    pub(super) walk: Vec<GeoWalk>,
}

#[derive(Deserialize)]
pub(super) struct GeoEntry {
    #[serde(default)]
    pub(super) name: String,
    /// The SDF family the reference draws this brush with: `bean`, `boar`, `horse`, `layer`...
    #[serde(default)]
    pub(super) body: String,
    /// The composition key: brushes sharing one are expected to look alike.
    #[serde(default)]
    pub(super) comp: String,
    #[serde(default)]
    pub(super) kit: Vec<String>,
    pub(super) loops: Vec<GeoLoop>,
    /// Area of the loops, in body radii squared.
    #[serde(default)]
    pub(super) area: f32,
    /// The parts the shader paints separately, already in its paint order.
    #[serde(default)]
    pub(super) layers: Vec<GeoLayer>,
    /// The pose extremes the shader branches on for this brush (`Zombie` jaw, `Sniper` prone, ...).
    /// Empty for a brush with no pose branch: it draws only its rest silhouette.
    #[serde(default)]
    pub(super) poses: Vec<GeoPose>,
}

/// One named pose of a brush, generated from the shader's branch at that state.
#[derive(Deserialize)]
pub(super) struct GeoPose {
    pub(super) name: String,
    pub(super) loops: Vec<GeoLoop>,
    pub(super) layers: Vec<GeoLayer>,
}

#[derive(Deserialize)]
pub(super) struct GeoLoop {
    pub(super) pts: Vec<[f32; 2]>,
    /// The region inside this loop is a hole (the ice sheet's chip).
    pub(super) hole: bool,
}

/// One layer: the part of the drawing it is, its colour, and where it sits in the paint order.
#[derive(Deserialize)]
pub(super) struct GeoLayer {
    pub(super) tag: String,
    /// Which limb of its pair it is (the shader steps the two on opposite phases); -1 otherwise.
    #[serde(default = "no_limb")]
    pub(super) limb: i8,
    #[serde(default)]
    pub(super) accent: [f32; 3],
    /// How much of the unit's own body colour is mixed in, 0..1.
    #[serde(default)]
    pub(super) blend: f32,
    #[serde(default = "one")]
    pub(super) mul: f32,
    /// `inked()`'s rim width, body radii before the unit's `INKW`; 0 for a `paint()`-only part.
    #[serde(default)]
    pub(super) ink: f32,
    /// How far the top of the part lifts towards white (`beanBody`'s shading); 0 for none.
    #[serde(default)]
    pub(super) shade: f32,
    /// The point the part bends about (an ear's base, a gut's middle), body radii.
    #[serde(default)]
    pub(super) pivot: [f32; 2],
    /// Drawn only for a risen unit: the shader's `if (undead)` blocks (`:22213`).
    #[serde(default)]
    pub(super) undead: bool,
    /// Drawn only when the skeleton bit is set: the rib cage and its ink (`:22213`).
    #[serde(default)]
    pub(super) skeletal: bool,
    pub(super) loops: Vec<GeoLoop>,
}

/// A walk table: a foot's reach and lift (body radii), which `footStep` is scaled by.
#[derive(Deserialize)]
pub(super) struct GeoWalk {
    pub(super) name: String,
    #[serde(default)]
    pub(super) reach: f32,
    #[serde(default)]
    pub(super) lift: f32,
}

impl GeoLayer {
    /// Whether this layer is the unit's own silhouette, which is never skipped however small the
    /// unit is drawn.
    pub(super) fn tag_is_body(&self) -> bool {
        self.tag == "body"
    }
}

fn no_limb() -> i8 {
    -1
}

fn one() -> f32 {
    1.0
}

impl GeoEntry {
    /// The checks a generator bug would fail. Every one is a shape that would draw nothing, or draw
    /// less than the shader does, which is worse than falling back to a rest silhouette.
    pub(super) fn validate(&self) {
        debug_assert!(!self.body.is_empty(), "{}: no body family", self.name);
        debug_assert!(!self.comp.is_empty(), "{}: no composition key", self.name);
        debug_assert!(
            !self.loops.is_empty(),
            "{}: no contour (area {})",
            self.name,
            self.area
        );
        // The layers are what the renderer draws, so an entry without them would draw nothing.
        debug_assert!(!self.layers.is_empty(), "{}: no layers", self.name);
        // A kit list is what the shader draws on top; a brush with none draws bare, and the
        // reference has no bare bean, so an empty list on a bean brush would be a lost kit.
        debug_assert!(
            self.body != "bean" || !self.kit.is_empty(),
            "{}: bean brush with no kit",
            self.name
        );
        // Every pose must carry loops and a layer list: a pose with neither would draw nothing
        // where the shader draws its branch's shape.
        for p in &self.poses {
            debug_assert!(!p.name.is_empty(), "{}: pose with no name", self.name);
            debug_assert!(
                !p.loops.is_empty() && !p.layers.is_empty(),
                "{}: pose '{}' is empty",
                self.name,
                p.name
            );
        }
    }
}
