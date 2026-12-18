//! The body-radii frame a unit is drawn in, and one layer's path inside it.
//!
//! Split from `draw` so the painting and the geometry stay two readable files. `pos` is a unit's
//! feet; a layer's coordinates are body radii up from there, mirrored by its facing.
use super::Loop;
use crate::types::Vec2;
use rune::shape::Path;
/// The Slime's catalogue index (`src/data.rs` order), the one brush drawn as jelly.
pub(crate) const BRUSH_SLIME: u32 = 17;
/// How far a Slime's jelly shears over and stretches up per unit of sway (`SLIME_WOBBLE`,
/// `:22213`): its top lags its base as it starts, stops and lands.
pub(crate) const SLIME_WOBBLE: f32 = 0.32;
/// The shader's body lift, `BEAN_LIFT` (`:22213`): a unit's quad is centred this many body radii
/// above its feet, so a whole-body squash scales about this point.
pub(crate) const BODY_LIFT: f32 = 1.345;

/// The Slime's forward coil, the bundle's `vt` cap (`0.07`, `:23984`): `sizeY = gt*(1-0.5*vt)`
/// (`:24180`) is written and never read; the drawn y is `ce = 1/ne = 1/(gt*(1+vt))`
/// (`:26215-26227`), the inverse pair [`Frame::at`] applies to the coil too.
pub(crate) const GAIT_COIL: f32 = 0.07;

/// Where a unit's feet frame starts: `pos` is its feet, and a layer's coordinates are body radii
/// up from there.
pub(crate) struct Frame {
    feet: Vec2,
    /// One body radius in points: the reference's quad spans +-3 radii, so `quad / 6`.
    r: f32,
    /// The facing mirror: `+1` faces right, `-1` faces left, so each point is one multiply.
    /// A heading is an angle, but the reference mirrors by its sign (`size.x *= facing`,
    /// `c3e6031.pretty.js:27693`): a unit never turns with its heading.
    mx: f32,
    /// A Slime's jelly shear: its top moves this many body radii per radius up (`:22213`).
    shear: f32,
    /// The same jelly's upward stretch, `1 / (1 - |shear| / 2)` (`:22213`).
    stretch: f32,
    /// A Slime's whole-body squash: x times it, y over it, about [`BODY_LIFT`]
    /// (`:26205-26227`). 1 for every other brush and at rest.
    squash: f32,
    duck: f32,
}

impl Frame {
    pub(crate) fn new(feet: Vec2, facing: f32, quad: f32) -> Frame {
        Frame {
            feet,
            r: quad.max(0.5) / 6.0,
            // The heading's sign, never its angle: cos >= 0 faces right. Rotating by the
            // heading put a left-facing unit on its back (PI) and a unit heading up or
            // down on its side (PI/2), because the turn flipped the vertical order too.
            mx: if facing.cos() >= 0.0 { 1.0 } else { -1.0 },
            shear: 0.0,
            stretch: 1.0,
            squash: 1.0,
            duck: 0.0,
        }
    }

    /// The Slime's jelly transform (`:22213`, `slimeBean`): its top shears over and its body
    /// stretches up as it starts, stops and lands, `wob = SLIME_WOBBLE * sway`, its foot
    /// staying put. At rest (sway 0) this is the identity.
    pub(crate) fn jelly(mut self, sway: f32) -> Frame {
        let wob = SLIME_WOBBLE * sway;
        self.shear += wob;
        self.stretch /= 1.0 - 0.5 * wob.abs();
        self
    }

    /// The Slime's whole-body squash from its hop (`:24102-24108`, applied at `:26205-26227`):
    /// the quad is drawn `k` wider and `1/k` as tall, about its centre. A non-positive `k` is
    /// ignored rather than collapsing the body, and `1` is the identity.
    pub(crate) fn squash(mut self, k: f32) -> Frame {
        if k > 0.0 {
            self.squash = k;
        }
        self
    }

    /// The Slime's forward coil while walking (`:23983-23988`): the bundle's `vt` cap folded
    /// into its drawn width and height. The bundle's Slime has `gait.bounce = 0` (`:18744`),
    /// so there is no stride pulse and the phase is inert. A stride of 0 leaves the frame
    /// untouched; the hop squash from [`Self::squash`] multiplies through unchanged, so a
    /// slime about to leap still carries its pre-takeoff coil.
    pub(crate) fn slime_gait(mut self, _phase: f32, stride: f32) -> Frame {
        if stride <= 0.0 {
            return self;
        }
        self.squash *= 1.0 + GAIT_COIL * stride;
        self
    }

    /// One body radius in points, `quad / 6`: the scale an ink width is measured at.
    /// Near-miss duck (`c3:24198-24207`): scales sizeY by `1 - 0.5*duck`.
    pub(crate) fn duck(mut self, d: f32) -> Frame {
        self.duck = d;
        self
    }

    pub(crate) fn body_radius(&self) -> f32 {
        self.r
    }

    /// One point of a layer, in body radii, taken into the field: the jelly's shear and stretch
    /// first (the shader reassigns `g` before it draws any of the Slime's parts), then the hop's
    /// whole-body squash about the quad's centre, then the facing mirror and the feet. The
    /// mirror flips only the horizontal coordinate, so the vertical order is the same at
    /// either facing.
    pub(crate) fn at(&self, x: f32, y: f32) -> [f32; 2] {
        let (x, y) = (
            x + self.shear * y,
            y * self.stretch * (1.0 - 0.5 * self.duck),
        );
        let x = x * self.squash;
        let y = -BODY_LIFT + (y + BODY_LIFT) / self.squash;
        [self.feet.x + x * self.r * self.mx, self.feet.y + y * self.r]
    }
}

/// A point in a layer's own body-radii space after its walk shift and its sway transform, before
/// the [`Frame`] maps it: the shader's order, the walk moving the part and the spring then turning
/// or closing it about its pivot.
pub(crate) fn bend(x: f32, y: f32, shift: (f32, f32), part: Part) -> (f32, f32) {
    let (mut x, mut y) = (x + shift.0, y + shift.1);
    if let Some((p, k)) = part.scale {
        x = p[0] + (x - p[0]) * k[0];
        y = p[1] + (y - p[1]) * k[1];
    }
    if let Some((p, a)) = part.turn {
        // The shader's `rot(p, a) = (c*x + s*y, -s*x + c*y)` (`:22213`).
        let (s, c) = a.sin_cos();
        let (dx, dy) = (x - p[0], y - p[1]);
        x = p[0] + c * dx + s * dy;
        y = p[1] - s * dx + c * dy;
    }
    (x + part.shift.0, y + part.shift.1)
}

/// Build `path` from one layer's loops, compound, even-odd holes.
/// `shift` walk offset; `part` sway transform; `eye_scale` vertical scale for open eyes.
pub(crate) fn layer_path(
    path: &mut Path,
    loops: &[Loop],
    f: &Frame,
    shift: (f32, f32),
    part: Part,
    eye_scale: f32,
) {
    for l in loops {
        // One allocation of the exact size per loop: `move_to`/`line_to` grow the point list
        // geometrically, so a 65-point body reallocates and copies its points seven times.
        let mut pts = Vec::with_capacity(l.pts.len());
        // The bundle scales an open eye's height by `1 - closed` about its own centre
        // (`beanFace`, `c3e6031.pretty.js:22213`); a closed eye is handled by the caller.
        let cy = if l.pts.is_empty() {
            0.0
        } else {
            l.pts.iter().map(|p| p.1).sum::<f32>() / l.pts.len() as f32
        };
        for &(px, py) in l.pts {
            let py = if eye_scale != 1.0 {
                cy + (py - cy) * eye_scale
            } else {
                py
            };
            let (x, y) = bend(px, py, shift, part);
            pts.push(f.at(x, y));
        }
        if pts.len() >= 3 {
            *path = std::mem::take(path).polygon(pts);
        }
    }
}

/// The smallest a part may be drawn before it is left out, in points: about half a pixel. A pupil
/// two points across reads as an eye; one a third of a pixel across is not there at all, and a
/// crowded field of 5000 units is mostly that. The body layer is never skipped.
pub(crate) const MIN_PART_PX: f32 = 0.55;

/// The smallest a part's ink rim may be, in points. Below this the rim is the antialiased edge
/// itself: a rim under a third of a pixel paints nothing the fill's own edge did not.
pub(crate) const MIN_INK_PX: f32 = 0.3;

/// One layer's transform for the frame, in body radii from the feet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    /// A translation after the layer's own walk offset.
    pub shift: (f32, f32),
    /// A turn of `angle` radians about `pivot`, the shader's `rot`.
    pub turn: Option<([f32; 2], f32)>,
    /// A scale by `(kx, ky)` about `pivot`, for a part that changes shape in place.
    pub scale: Option<([f32; 2], [f32; 2])>,
}

impl Part {
    /// No transform: the layer draws where the geometry file put it.
    pub const STILL: Part = Part {
        shift: (0.0, 0.0),
        turn: None,
        scale: None,
    };
}
