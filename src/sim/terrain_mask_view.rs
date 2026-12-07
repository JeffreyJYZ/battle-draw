//! A window copy of the ripple height field, on the water row's own footprint.

/// A window copy of the height field, on the water row's own footprint.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RippleView {
    pub x0: f32,
    pub y0: f32,
    pub cols: usize,
    pub rows: usize,
    pub cell: f32,
    pub height: Vec<f32>,
}

impl RippleView {
    /// The height at a world point, bilinear with clamped edges.
    pub fn sample(&self, x: f32, y: f32) -> f32 {
        bilinear(
            &self.height,
            self.cols,
            self.rows,
            x - self.x0,
            y - self.y0,
            self.cell,
        )
    }
}

/// Bilinear sample of a `cols x rows` field of `cell`-sized texels whose first
/// centre sits half a cell in, edges clamped like the shader's sampler.
pub fn bilinear(v: &[f32], cols: usize, rows: usize, x: f32, y: f32, cell: f32) -> f32 {
    if cols == 0 || rows == 0 || cell <= 0.0 {
        return 0.0;
    }
    let fx = (x / cell - 0.5).clamp(0.0, (cols - 1) as f32);
    let fy = (y / cell - 0.5).clamp(0.0, (rows - 1) as f32);
    let (c0, r0) = (fx.floor() as usize, fy.floor() as usize);
    let (c1, r1) = ((c0 + 1).min(cols - 1), (r0 + 1).min(rows - 1));
    let (tx, ty) = (fx - c0 as f32, fy - r0 as f32);
    let at = |c: usize, r: usize| v[r * cols + c];
    let top = at(c0, r0) + (at(c1, r0) - at(c0, r0)) * tx;
    let bot = at(c0, r1) + (at(c1, r1) - at(c0, r1)) * tx;
    top + (bot - top) * ty
}
