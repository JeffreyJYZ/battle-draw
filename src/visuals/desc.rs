//! The read-only description of what a brush draws: its silhouette, its layers and its walk.
//!
//! Every one of these is a `'static` view into `assets/data/unit-geometry.json`, parsed once by
//! `store.rs`. Nothing here allocates, and nothing is computed at draw time: the layer list is
//! already in the shader's paint order and the walk's reach and lift are already tabulated.
//!
//! The reference is one fragment shader painting a unit part by part (`bean()`,
//! `c3e6031.pretty.js:22213`); these types are that painting, written down.

/// A closed loop of the drawn silhouette, in body radii from the unit's feet. `hole` comes from the
/// file so a reader and the tests can tell a real hole (the ice sheet's chip) from an outline; the
/// even-odd fill rule is what actually cuts it when drawing.
#[derive(Clone, Copy)]
pub struct Loop {
    pub pts: &'static [(f32, f32)],
    #[allow(dead_code)]
    pub hole: bool,
}

/// How a layer moves with the sway spring, resolved from its tag once at parse, so the per-frame
/// draw never compares strings.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PartKind {
    /// Fixed to the body.
    #[default]
    Still,
    /// A held weapon: it lags and bobs about the hand (`c3e6031.pretty.js:2787`).
    Weapon,
    /// Headgear: it rocks about the hat's pivot (`:2857`).
    Hat,
    /// A Roman's plume: the hat's rock plus `0.45` of its own (`:22213`).
    Plume,
    /// A wizard's cone: plus `0.45` of its own.
    HatCone,
    /// A ninja's headband tails: plus `0.35` of their own.
    Tails,
    /// A boar's or rat's ear: it flops back and up with the sway (`EAR_FLOP`, `:22213`).
    Ear,
    /// A Giant's gut: it wobbles with each step and swings with the sway (`GUT_JIGGLE`, `:22213`).
    Gut,
}

impl PartKind {
    /// The sway a layer's tag names, read once when the geometry file is parsed.
    pub fn of_tag(tag: &str) -> PartKind {
        match tag {
            "rifle" | "bow" | "lance" | "lance.tip" | "lance.flag" | "spear" | "spear.head"
            | "staff" | "staff.skull" | "staff.socket" | "staff.orb" | "bomb"
            | "bomb.fuse" | "katana.grip"
            | "katana.guard" | "katana.blade" => PartKind::Weapon,
            "crest" => PartKind::Plume,
            "hat" => PartKind::HatCone,
            "headband.tails" => PartKind::Tails,
            "ear.flop" => PartKind::Ear,
            "gut" => PartKind::Gut,
            "helmet" | "helmet.brim" | "hat.brim" | "hat.crown" | "hood" | "headband.knot" => {
                PartKind::Hat
            }
            _ => PartKind::Still,
        }
    }
}

/// One part of a brush the shader paints on its own: the body, a boot, an eye white, a pupil, a
/// helmet. Each has its own loops and its own colour, and the layer list is already in the shader's
/// paint order (`bean()`, `c3e6031.pretty.js:22213`), so drawing is a straight walk down it.
#[derive(Clone, Copy)]
pub struct LayerDesc {
    /// The part it is: the shape table's tag (`body`, `foot.0`, `eye`, `pupil`, `helmet`, `rifle`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub tag: &'static str,
    /// How it moves with the sway spring.
    pub part: PartKind,
    /// Which limb of its pair it is (the shader steps the two on opposite phases); -1 if not one.
    pub limb: i8,
    /// The palette colour, straight from the reference's `u_palette`.
    pub color: (f32, f32, f32),
    /// How much of the unit's own body colour is mixed in (a slime's bubble is `mix(base, white)`).
    pub blend: f32,
    /// A multiplier applied after the blend (a ninja's sash is `fill * 0.62`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub mul: f32,
    /// The layer's own extent in body radii: the largest `|x|` or `|y|` of its loops. A layer too
    /// small to see at a unit's size is skipped, which is what keeps a crowded field's cost down.
    pub extent: f32,
    /// Whether it is the unit's silhouette. The body is never skipped, however small the unit.
    pub body: bool,
    /// The width of the rim `inked()` draws around it, in body radii before the unit's `INKW`
    /// scaling; 0 for a part the shader only ever `paint()`s, which carries no rim.
    pub ink: f32,
    /// How far the top of this part lifts towards white: `beanBody`'s `0.16 * (1 - down)`, 0 for a
    /// part painted flat.
    pub shade: f32,
    /// The point a movable part bends about, in body radii: an ear's base, a gut's middle.
    pub pivot: [f32; 2],
    /// Drawn only for a risen unit: the shader's `if (undead)` blocks (`:22213`).
    pub undead: bool,
    /// Drawn only when the skeleton bit is set (`:22213`): the cage that replaces the body's fill
    /// (its rib gaps are its holes) and the ink band beside them.
    pub skeletal: bool,
    pub loops: &'static [Loop],
}

impl LayerDesc {
    /// The colour this layer is drawn in, given the unit's own body tint: the body layer is the
    /// tint itself, an eye is ivory, a sash is the tint darkened. The shader's own blend.
    pub fn shade(&self, body: (f32, f32, f32)) -> (f32, f32, f32) {
        let t = self.blend.clamp(0.0, 1.0);
        let mix = |c: f32, b: f32| (c + (b - c) * t) * self.mul;
        (
            mix(self.color.0, body.0),
            mix(self.color.1, body.1),
            mix(self.color.2, body.2),
        )
    }
}

/// One brush's walk cycle: the shader's `footStep` scaled by this brush's reach and lift.
///
/// The curve is continuous (`c3e6031.pretty.js:22213`), so only its two amplitudes are tabulated;
/// the renderer reads the phase from the unit itself (`draw.rs`, `legs.rs`).
#[derive(Clone, Copy)]
pub struct WalkDesc {
    /// How far a foot reaches forward and back of its hip, body radii (`BEAN_REACH` and friends).
    pub reach: f32,
    /// How high it lifts, body radii.
    pub lift: f32,
    /// False for a brush the shader gives no legs to (a slime, a prop): it draws its rest body.
    pub has: bool,
}

impl WalkDesc {
    /// A brush with no walk: both amplitudes zero, so a caller never needs a branch.
    pub const REST: WalkDesc = WalkDesc {
        reach: 0.0,
        lift: 0.0,
        has: false,
    };
}

/// One pose's drawn silhouette, keyed by the name it came into the file under.
#[derive(Clone, Copy)]
pub struct PoseDesc {
    pub name: &'static str,
    pub loops: &'static [Loop],
    /// Height of the posed silhouette, in body radii (feet 0 to highest ink).
    #[cfg_attr(not(test), allow(dead_code))]
    pub height: f32,
    /// The pose's own layers, in the shader's paint order.
    #[cfg_attr(not(test), allow(dead_code))]
    pub layers: &'static [LayerDesc],
}

/// One brush's silhouette.
#[derive(Clone, Copy)]
pub struct SilDesc {
    pub loops: &'static [Loop],
    /// The parts the shader paints separately, in its paint order.
    pub layers: &'static [LayerDesc],
    /// The pose extremes the shader branches on for this brush, empty when it has none.
    pub poses: &'static [PoseDesc],
    /// The unit's height: feet (0) up to its highest ink, in body radii. The tests hold every brush
    /// inside the quad with it; drawing itself uses the shape's own coordinates.
    #[cfg_attr(not(test), allow(dead_code))]
    pub height: f32,
}

/// What a brush draws in a pose: its silhouette, and the layers the shader paints it in.
#[derive(Clone, Copy)]
pub struct Resolved {
    pub loops: &'static [Loop],
    pub layers: &'static [LayerDesc],
}
