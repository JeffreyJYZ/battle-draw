//! The rib cage a risen body shows: the shader's `SKELETON_*` block (`c3e6031.pretty.js:22213`).
//!
//! The sim publishes the bit (`SnapMotion::skeleton`, set at `:18439`), the renderer packs it into
//! `v_shape` (`:26286`) and the shader cuts a see-through cage out of the body. This port has fills
//! and strokes only, so the cage is drawn the way the shader leaves it: the body's own contour
//! with the rib gaps as even-odd holes, plus the ink band just outside each gap. The gaps show
//! what lies under the body instead of the background, which is the one thing `rune::Shape`
//! cannot do (it has no erase op); PARITY.md records that.

use super::desc::LayerDesc;
use super::frame::{Frame, layer_path};
use super::motion::Part;
use rune::shape::Path;

/// The tag the generator gives the cage: its loops are the body's contour with the gaps cut out.
pub(crate) const CAGE_TAG: &str = "skeleton";

/// The tag of `beanBody`'s lit-from-above wash, which follows the body and so follows the cage.
pub(crate) const SHADE_TAG: &str = "body.shade";

/// The cage layer a skeleton draws, if this brush has one (a rider on a horse has none).
pub(crate) fn cage_of(layers: &[LayerDesc]) -> Option<&LayerDesc> {
    layers.iter().find(|l| l.tag == CAGE_TAG)
}

/// The path a body-shaped layer fills when the bones show: the cage's contour, its rib gaps as
/// holes under the same even-odd rule the body fill already uses.
pub(crate) fn cage_path(cage: &LayerDesc, f: &Frame, shift: (f32, f32), part: Part) -> Path {
    let mut p = Path::new();
    layer_path(&mut p, cage.loops, f, shift, part);
    p
}

/// The cage path for a layer that is body-shaped (the body itself, or its lit-from-above wash),
/// or `None` for every other layer or when the unit is no skeleton.
pub(crate) fn body_fill(
    cage: Option<&LayerDesc>,
    layer: &LayerDesc,
    f: &Frame,
    shift: (f32, f32),
    part: Part,
) -> Option<Path> {
    let c = cage?;
    (layer.body || layer.tag == SHADE_TAG).then(|| cage_path(c, f, shift, part))
}
