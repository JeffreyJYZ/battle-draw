//! One layer's transform inside a [`Frame`](super::Frame): a shift, a turn and a scale.
//!
//! Split from `frame.rs` to keep each file under the repo's line cap; the frame maps a unit's
//! body-radii space to the field, this bends one layer within it.

/// A point in a layer's own body-radii space after its walk shift and its sway transform, before
/// the [`Frame`](super::Frame) maps it: the shader's order, the walk moving the part and the spring
/// then turning or closing it about its pivot.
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
