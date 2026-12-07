//! Land a sprite's local readings on the canvas: one frame for the sheet, its highlight, its hat
//! and the corpse, and the two paint passes the reference wraps them in.
//!
//! The reference draws every sprite in its own coordinates and lets the *quad's* transform lift,
//! mirror and turn it (`c3e6031.pretty.js:22207`, the vertex shader):
//!
//! ```text
//! p     = a_corner * a_size          // v_local, the fragment shader's `g` before scaling
//! world = a_pos + (p.x*cos - p.y*sin, p.x*sin + p.y*cos)
//! ```
//!
//! So a local reading reaches the canvas as `a_pos + rot((g.x + dx)*sx*facing, (g.y + dy)*sy)`,
//! which is [`Frame::map`]. A sprite whose own reading frame is offset (the ghost's hat is drawn
//! at `g - vec2(0, 1.27)`, `:22209`) keeps that scale and turn, and [`Frame::shifted`] carries it.

use super::GHOST_EXTENT;

/// A sprite's quad on the canvas: its centre, its px per local unit on each axis, and its turn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub cx: f32,
    pub cy: f32,
    /// Px per local unit across, before the `facing` mirror.
    pub sx: f32,
    /// Px per local unit up.
    pub sy: f32,
    pub angle: f32,
    /// Added to a local reading before scaling: the shader's `g - vec2(0, 1.27)` is `(0, -1.27)`.
    pub offset: (f32, f32),
}

impl Frame {
    /// The same frame with its readings shifted `(dx, dy)` local units: the hat's own frame
    /// (`beanHeadgear(acc, g - vec2(0.0, 1.27), ..)`, `:22209`).
    pub fn shifted(self, dx: f32, dy: f32) -> Frame {
        Frame {
            offset: (self.offset.0 + dx, self.offset.1 + dy),
            ..self
        }
    }

    /// Where a local reading lands on the canvas (`:22207`).
    pub fn map(&self, facing: f32, gx: f32, gy: f32) -> [f32; 2] {
        let (sn, cs) = self.angle.sin_cos();
        let u = (gx + self.offset.0) * facing * self.sx;
        let v = (gy + self.offset.1) * self.sy;
        [self.cx + u * cs - v * sn, self.cy + u * sn + v * cs]
    }

    /// `+n+1` points along `c + r*(cos a, sin a)`, from `a0` to `a1`.
    pub fn arc(
        &self,
        facing: f32,
        c: (f32, f32),
        r: (f32, f32),
        a0: f32,
        a1: f32,
        n: usize,
    ) -> Vec<[f32; 2]> {
        let n = n.max(1);
        (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                self.map(facing, c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
            })
            .collect()
    }

    /// A whole ellipse: `n` points round it.
    pub fn ellipse(&self, facing: f32, c: (f32, f32), r: (f32, f32), n: usize) -> Vec<[f32; 2]> {
        self.arc(facing, c, r, 0.0, std::f32::consts::TAU, n)
    }
}

/// A ghost quad's px per local unit for a body radius `r` and grow `m`:
/// `2*r*(GHOST_GROW_BASE + GHOST_GROW*m)` across `GHOST_EXTENT` units (`:27230`).
pub fn ghost_scale(r: f32, m: f32) -> f32 {
    2.0 * r * (super::GHOST_GROW_BASE + super::GHOST_GROW * m) / GHOST_EXTENT
}

/// The shader's `rot` (`:22213`): a reading turned by `-a`.
pub fn rot(x: f32, y: f32, a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (c * x + s * y, -s * x + c * y)
}

/// [`rot`]'s inverse: where a local offset must sit so `rot` carries it to `(x, y)`.
pub fn unrot(x: f32, y: f32, a: f32) -> (f32, f32) {
    let (s, c) = a.sin_cos();
    (c * x - s * y, s * x + c * y)
}

/// What a part is made of: its fill and the ink `inked()` lays under it (`:22213`). A part the
/// reference paints with `paint()` carries the same colour for both, so it draws no outline.
#[derive(Clone, Copy, Debug)]
pub struct Kit {
    pub fill: (f32, f32, f32),
    pub ink: (f32, f32, f32),
}

impl Kit {
    /// `inked(...)`: a fill with `rim(c)` under its edge, which is the ink unless outlines are off.
    pub const fn inked(fill: (f32, f32, f32)) -> Self {
        Self {
            fill,
            ink: super::INK,
        }
    }
}

fn color(c: (f32, f32, f32), a: f32) -> rune::Color {
    rune::Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a,
    }
}

/// Fill a closed contour, then ink its edge when the kit has one: `inked()`'s two passes.
pub fn inked(sh: &mut rune::Shape, pts: &[[f32; 2]], kit: &Kit, width: f32, alpha: f32) {
    let path = rune::shape::Path::new().polygon(pts.to_vec());
    *sh = std::mem::take(sh).fill_path_with(
        &path,
        rune::shape::FillRule::NonZero,
        color(kit.fill, alpha),
    );
    if width <= 0.0 || kit.ink == kit.fill {
        return;
    }
    outline(sh, pts, width, color(kit.ink, alpha));
}

/// Fill a closed contour and nothing else (`paint()`, `:22213`).
pub fn filled(sh: &mut rune::Shape, pts: &[[f32; 2]], c: (f32, f32, f32), alpha: f32) {
    let path = rune::shape::Path::new().polygon(pts.to_vec());
    *sh = std::mem::take(sh).fill_path_with(&path, rune::shape::FillRule::NonZero, color(c, alpha));
}

/// Stroke a polyline all the way round, back to its first point.
pub fn outline(sh: &mut rune::Shape, pts: &[[f32; 2]], width: f32, c: rune::Color) {
    let mut line = Vec::with_capacity(pts.len() + 1);
    line.extend_from_slice(pts);
    if let Some(&first) = pts.first() {
        line.push(first);
    }
    let path = rune::shape::Path::new().polygon(line);
    *sh = std::mem::take(sh).stroke_path(&path, width, rune::shape::LineCap::Round, c);
}

/// Stroke an open polyline, as the brim line is (`paint(acc, sdSegment(...))`).
pub fn line(sh: &mut rune::Shape, pts: &[[f32; 2]], width: f32, c: rune::Color) {
    let path = rune::shape::Path::new().polygon(pts.to_vec());
    *sh = std::mem::take(sh).stroke_path(&path, width, rune::shape::LineCap::Round, c);
}
