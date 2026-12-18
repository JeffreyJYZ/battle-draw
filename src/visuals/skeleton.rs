//! The rib cage a risen body shows: the shader's `SKELETON_*` block (`c3e6031.pretty.js:22213`).
//!
//! The sim publishes the bit (`SnapMotion::skeleton`, set at `:18439`), the renderer packs it into
//! `v_shape` (`:26286`) and the shader cuts a see-through cage out of the body. This port has fills
//! and strokes only, so the cage is drawn the way the shader leaves it: the body's own contour
//! with the rib gaps as even-odd holes, plus the ink band just outside each gap. The gaps show
//! what lies under the body instead of the background, which is the one thing `rune::Shape`
//! cannot do (it has no erase op); PARITY.md records that.

use super::desc::LayerDesc;
use super::frame::{Frame, Part, bend, layer_path};
use super::motion::Motion;
use rune::shape::Path;

/// The tag the generator gives the cage: its loops are the body's contour with the gaps cut out.
pub(crate) const CAGE_TAG: &str = "skeleton";

/// The socket a skeleton's eye is drawn in, `SOCKET` (`:22213`).
pub(crate) const SOCKET: (f32, f32, f32) = (0.1, 0.06, 0.12);
/// The pinprick of light deep in a skeleton's socket, `NECRO_EYE` (`:22213`).
pub(crate) const NECRO_EYE: (f32, f32, f32) = (0.72, 0.42, 1.0);
/// The bean face's eye radius, `er = 0.3 * s` with `s = 1` (`beanFace`, `:22213`). The pinprick's
/// fractions are shares of this face radius, not of the shrunken white drawn inside it.
pub const FACE_R: f32 = 0.3;
/// The eye white's radius, `white = e + 0.09 * s * INKW`, i.e. `0.3 - 0.09` (`beanFace`, `:22213`).
/// The geometry stores this inset white; the face radius is recovered by [`FACE_R`] / this value.
pub const WHITE_R: f32 = 0.21;
/// The pinprick's radius, as a share of the face's: `rr * 0.28` (`:22213`).
pub const PIN_R: f32 = 0.28;
/// The pinprick's centre, from the face's, as a share of it: `vec2(rr * 0.15, 0.0)` (`:22213`).
pub const PIN_AT: f32 = 0.15;
/// Points round the drawn pinprick (a multiple of four, so its box is exactly its radius).
const PIN_STEPS: usize = 12;

/// A unit circle at [`PIN_STEPS`], worked out once: each pinprick only scales and moves it.
fn unit_circle() -> &'static [[f32; 2]; PIN_STEPS] {
    static CIRCLE: std::sync::OnceLock<[[f32; 2]; PIN_STEPS]> = std::sync::OnceLock::new();
    CIRCLE.get_or_init(|| {
        let mut c = [[0.0f32; 2]; PIN_STEPS];
        for (i, p) in c.iter_mut().enumerate() {
            let a = std::f32::consts::TAU * i as f32 / PIN_STEPS as f32;
            *p = [a.cos(), a.sin()];
        }
        c
    })
}

/// The colour a `beanFace` eye takes when the skeleton bit is set (`:22213`), or `None` for a
/// living unit, a beast, or any non-eye layer. The shader reads `skeletal` only inside
/// `beanFace` (and the cage branch): a beast paints its own `eye.disc`/`eye.pupil`, so SOCKET and
/// NECRO_EYE must never reach those tags. The Cavalry rider's bean face keeps its `rider.` tags.
pub(crate) fn eye_colour(m: &Motion, tag: &str) -> Option<(f32, f32, f32)> {
    if !m.skeletal {
        return None;
    }
    match tag {
        "eye" | "rider.eye" => Some(SOCKET),
        "pupil" | "rider.pupil" => Some(NECRO_EYE),
        _ => None,
    }
}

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
    layer_path(&mut p, cage.loops, f, shift, part, 1.0);
    p
}

/// The cage path for a layer that is body-shaped (the body itself, or its lit-from-above wash),
/// the shader's pinprick for a pupil, or `None` for every other layer or when the unit is no
/// skeleton.
///
/// The shader draws a skeleton's pupil as `sdCircle(g - c - vec2(rr*0.15, 0), rr*0.28)` in
/// `NECRO_EYE`, whatever a living pupil's size or look (`:22213`).
pub(crate) fn body_fill(
    m: &Motion,
    layers: &[LayerDesc],
    cage: Option<&LayerDesc>,
    layer: &LayerDesc,
    f: &Frame,
    shift: (f32, f32),
    part: Part,
) -> Option<Path> {
    if layer.tag == "pupil" || layer.tag == "rider.pupil" {
        return m
            .skeletal
            .then(|| pinprick(layers, f, shift, part))
            .flatten();
    }
    let c = cage?;
    (layer.body || layer.tag == SHADE_TAG).then(|| cage_path(c, f, shift, part))
}

/// The eye a pupil belongs to: the bean face's `eye`, or the Cavalry rider's scaled bean face.
/// A beast's `eye.pupil` on its `eye.disc` is drawn by its own shape function, not this face.
fn eye_of(layers: &[LayerDesc]) -> Option<&LayerDesc> {
    layers
        .iter()
        .find(|l| l.tag == "eye" || l.tag == "rider.eye")
}

/// The pinprick in each of the eye's sockets, in the frame's own points.
fn pinprick(layers: &[LayerDesc], f: &Frame, shift: (f32, f32), part: Part) -> Option<Path> {
    let eye = eye_of(layers)?;
    // The eye's own transform sizes the face the pinprick is cut out of.
    let k = part.scale.map_or(1.0, |(_, s)| s[0].abs());
    let mut path = Path::new();
    for l in eye.loops {
        let Some((cx, cy, rr)) = centre_half(l.pts) else {
            continue;
        };
        let (bx, by) = bend(cx, cy, shift, part);
        // The loop is the inset white (r 0.21); the shader's fractions are of the face (r 0.3).
        // The ratio keeps a scaled bean face (a rider's, at 0.46) at its own radius too.
        let face = rr * k * (FACE_R / WHITE_R);
        // The centre goes through the frame; the radius is one body radius scaled, which is the
        // frame's own scale and a circle whatever the facing (a slime's shear would skew it, and
        // no slime has this face).
        let at = f.at(bx + face * PIN_AT, by);
        let rad = face * PIN_R * f.body_radius();
        let mut pts = [[0.0f32; 2]; PIN_STEPS];
        for (p, u) in pts.iter_mut().zip(unit_circle()) {
            *p = [at[0] + u[0] * rad, at[1] + u[1] * rad];
        }
        path = std::mem::take(&mut path).polygon(pts);
    }
    Some(path)
}

/// A loop's bounding-box centre and half-width.
fn centre_half(pts: &[(f32, f32)]) -> Option<(f32, f32, f32)> {
    let &(first_x, first_y) = pts.first()?;
    let (mut x0, mut x1, mut y0, mut y1) = (first_x, first_x, first_y, first_y);
    for &(x, y) in pts {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    Some(((x0 + x1) * 0.5, (y0 + y1) * 0.5, (x1 - x0) * 0.5))
}
