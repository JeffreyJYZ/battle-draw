//! Chip tint maths: the brush's hue and scaled saturation at the shared lightness, in linear.
//!
//! Hue and saturation come from the brush, scaled rather than replaced, so a near-neutral brush
//! stays near-neutral instead of repainting at full palette saturation. Lightness stays the one
//! shared value, so the row still reads as one family.

use rune::Color;

/// Cap on the painted HSL saturation. HSL and painted saturation differ: at [`TINT_VALUE`]
/// this renders as [`TINT_SATURATION_PAINTED`], the reference's own ink saturation.
///
/// Measured from `docs/research/screens/05-battle-drawing.png`, the eight Army tiles: the
/// colour-bearing ink (background and neutral outline excluded) has mean saturation 0.333 and a
/// 90th percentile of 0.550, and the per-chip dominant colour averages 0.360. A flat silhouette
/// adopts the paint-core 0.550: at the mean it reproduced the washed-out tile the capture
/// rejected, because one uniform fill has none of the reference's bright fills to carry it.
/// The cap is that paint-core value, reached only by a fully saturated brush; it is not a floor.
pub const TINT_SATURATION_HSL: f32 = 0.6189;
/// What the cap renders as when measured `(max - min) / max` on the painted sRGB bytes.
#[cfg(test)]
pub const TINT_SATURATION_PAINTED: f32 = 0.55;
/// Scale from a brush's own HSL saturation to the painted one, capped at
/// [`TINT_SATURATION_HSL`]. Derived from the saturated anchors: Soldier's colour
/// `(58, 110, 216)` has HSL saturation 0.669 and maps to the cap (0.6189 / 0.669), and Roman's
/// 0.651 lands just under it. A near-neutral brush therefore stays near-neutral: Ape's 0.054
/// paints at 0.050 instead of the old flat 0.619.
pub const TINT_SATURATION_SCALE: f32 = 0.9244;
/// Lightness of the reference tile: a tint on white, not a filled swatch.
pub const TINT_VALUE: f32 = 0.62;

/// sRGB byte triple to linear, the way the renderer will encode it back.
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The inverse, for asserting on painted bytes rather than on linear tokens.
#[cfg(test)]
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// HSL saturation of an sRGB triple: `(max - min) / max`, 0 for black.
#[cfg(test)]
pub fn saturation(rgb: (f32, f32, f32)) -> f32 {
    let max = rgb.0.max(rgb.1).max(rgb.2);
    let min = rgb.0.min(rgb.1).min(rgb.2);
    if max <= 0.0 { 0.0 } else { (max - min) / max }
}

/// The brush's hue and scaled saturation, set to the shared light value, in sRGB, then
/// converted to the linear colour the renderer wants.
pub fn tint(brush_color: (f32, f32, f32)) -> Color {
    let (h, s, _) = rgb_to_hsl(brush_color);
    let painted = (s * TINT_SATURATION_SCALE).min(TINT_SATURATION_HSL);
    let (r, g, b) = hsl_to_rgb((h, painted, TINT_VALUE));
    Color {
        r: srgb_to_linear(r.clamp(0.0, 1.0)),
        g: srgb_to_linear(g.clamp(0.0, 1.0)),
        b: srgb_to_linear(b.clamp(0.0, 1.0)),
        a: 1.0,
    }
}

/// A brush colour's own HSL saturation, for telling colourful brushes from near-neutral ones.
#[cfg(test)]
pub fn hsl_saturation(rgb: (f32, f32, f32)) -> f32 {
    rgb_to_hsl(rgb).1
}

/// The tint as an sRGB triple, for asserting saturation on the painted bytes.
#[cfg(test)]
pub fn tint_srgb(brush_color: (f32, f32, f32)) -> (f32, f32, f32) {
    let c = tint(brush_color);
    (
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
    )
}

/// The hue of an sRGB triple in `0..1`, for comparing chips by hue.
#[cfg(test)]
pub fn hue(rgb: (f32, f32, f32)) -> f32 {
    rgb_to_hsl(rgb).0
}

/// Circular distance between two hues in `0..1`.
#[cfg(test)]
pub fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).abs();
    d.min(1.0 - d)
}

/// Hue in `0..1`, saturation and lightness in `0..1`.
fn rgb_to_hsl(rgb: (f32, f32, f32)) -> (f32, f32, f32) {
    let (r, g, b) = rgb;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d <= 0.0 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h, s, l)
}

fn hsl_to_rgb(hsl: (f32, f32, f32)) -> (f32, f32, f32) {
    let (h, s, l) = hsl;
    if s <= 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let f = |t: f32| {
        let t = (t + 1.0) % 1.0;
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

#[cfg(test)]
#[path = "tint_tests.rs"]
mod tests;
