//! The body-radii frame a unit is drawn in, and one layer's path inside it.
//!
//! Split from `draw` so the painting and the geometry stay two readable files. `pos` is a unit's
//! feet; a layer's coordinates are body radii up from there, turned and mirrored by its facing.

use super::Loop;
use super::motion::Part;
use crate::types::Vec2;
use rune::shape::Path;

/// The Slime's catalogue index (`src/data.rs` order), the one brush drawn as jelly.
pub(crate) const BRUSH_SLIME: u32 = 17;
/// How far a Slime's jelly shears over and stretches up per unit of sway (`SLIME_WOBBLE`,
/// `:22213`): its top lags its base as it starts, stops and lands.
pub(crate) const SLIME_WOBBLE: f32 = 0.32;

/// Where a unit's feet frame starts: `pos` is its feet, and a layer's coordinates are body radii
/// up from there.
pub(crate) struct Frame {
    feet: Vec2,
    /// One body radius in points: the reference's quad spans +-3 radii, so `quad / 6`.
    r: f32,
    /// The facing's cosine and sine, so each point is one multiply and one add.
    cf: f32,
    sf: f32,
    /// A Slime's jelly shear: its top moves this many body radii per radius up (`:22213`).
    shear: f32,
    /// The same jelly's upward stretch, `1 / (1 - |shear| / 2)` (`:22213`).
    stretch: f32,
}

impl Frame {
    pub(crate) fn new(feet: Vec2, facing: f32, quad: f32) -> Frame {
        Frame {
            feet,
            r: quad.max(0.5) / 6.0,
            cf: facing.cos(),
            sf: facing.sin(),
            shear: 0.0,
            stretch: 1.0,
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

    /// One body radius in points, `quad / 6`: the scale an ink width is measured at.
    pub(crate) fn body_radius(&self) -> f32 {
        self.r
    }

    /// One point of a layer, in body radii, taken into the field: the jelly's shear and stretch
    /// first (the shader reassigns `g` before it draws any of the Slime's parts), then the turn
    /// and the feet.
    pub(crate) fn at(&self, x: f32, y: f32) -> [f32; 2] {
        let (x, y) = (x + self.shear * y, y * self.stretch);
        let u = x * self.r;
        let v = y * self.r;
        [
            self.feet.x + u * self.cf - v * self.sf,
            self.feet.y + u * self.sf + v * self.cf,
        ]
    }
}

/// Build `path` from one layer's loops, every loop of the layer in one compound path so its
/// even-odd rule cuts a real hole and no two loops double-blend.
///
/// `shift` is the walk's offset for the layer's limb; `part` is the sway transform. The order is
/// the shader's: the walk moves the part, the spring then turns or closes it about its pivot.
pub(crate) fn layer_path(
    path: &mut Path,
    loops: &[Loop],
    f: &Frame,
    shift: (f32, f32),
    part: Part,
) {
    for l in loops {
        // One allocation of the exact size per loop: `move_to`/`line_to` grow the point list
        // geometrically, so a 65-point body reallocates and copies its points seven times.
        let mut pts = Vec::with_capacity(l.pts.len());
        for &(px, py) in l.pts {
            let (mut x, mut y) = (px + shift.0, py + shift.1);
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
            pts.push(f.at(x + part.shift.0, y + part.shift.1));
        }
        if pts.len() >= 3 {
            *path = std::mem::take(path).polygon(pts);
        }
    }
}
