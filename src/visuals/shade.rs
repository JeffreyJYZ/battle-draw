//! The ink rim every part is drawn with, and the body's shading gradient: the two things the
//! reference paints *inside* or *around* a part rather than as a part.
//!
//! `inked(acc, d, c, w, aa)` (`c3e6031.pretty.js:22213`) fills the part's colour where
//! `d + w*INKW < 0` and paints `rim(c)` in the band between that and `d < 0` — so each part carries
//! a rim `w * INKW` wide. `INKW = clamp(u_inkRadius / v_radius, 0.2, 2.0)` (`:22213`), and
//! `u_inkRadius` is `Soldier.radius * outlineScale * 0.8` (`:25649`): the radius at which a rim is
//! `OL_BASE` body radii wide. A unit drawn smaller than that gets a wider rim in body radii, which is
//! what keeps a small unit's parts from losing theirs to the antialiased edge; the clamp stops a
//! tiny one from turning into a blob.
//!
//! Both widths here come out in points, so the result is a rim of the same weight in pixels on
//! every unit, however big — the reference's own intent, in its comment on `u_inkRadius`.

use rune::Color;
use rune::shape::Gradient;

/// `const float OL_BASE = 0.0873;` (`:22213`): an outline's width in body radii, before `INKW`.
pub const OL_BASE: f32 = 0.0873;

/// `u_inkRadius` (`:25649`): the web build's `Soldier.radius` (8.63) times `outlineScale` (1) and
/// the shader's own 0.8. A body radius of this many points is where a rim is `OL_BASE` radii wide.
pub const INK_RADIUS: f32 = 8.63 * 0.8;

/// `INK` (`:20201`): what `rim(c)` returns under the game's outline style 0, `vec3(0.114, 0.102,
/// 0.133)`. Style 1 would tint each part's rim instead; the game ships style 0.
pub const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);

/// `INKW` (`:22213`): `clamp(u_inkRadius / v_radius, 0.2, 2.0)`, `v_radius` being one body radius.
pub fn ink_weight(body_radius: f32) -> f32 {
    if body_radius <= 0.0 {
        return 2.0;
    }
    (INK_RADIUS / body_radius).clamp(0.2, 2.0)
}

/// The rim width in points for a part whose `inked()` weight is `w` body radii.
///
/// `w` comes from the shader's own call site (the geometry file's `ink`, 0 for a `paint()` part).
/// The product `w * INKW` is body radii; multiplying by the body radius gives points.
pub fn rim_points(w: f32, body_radius: f32) -> f32 {
    if w <= 0.0 {
        return 0.0;
    }
    // The stroke is centred on the path, so it lies half in and half out of the part. Drawn *under*
    // the fill, the inner half is covered and the outer half is what shows: twice `w * INKW` puts a
    // rim of exactly that width outside the part.
    //
    // (The shader insets its rim instead — `inked()` fills `d + w*INKW` and paints the band between
    // that and `d`, so its rim eats inwards and the silhouette is unchanged. A vector fill cannot be
    // offset without an offset polygon, so this port inks outside the loop: each part reads one rim
    // wider than the reference's, about a third of a point at a 26-point unit.)
    2.0 * w * ink_weight(body_radius) * body_radius
}

/// `beanBody`'s shading (`:22213`): `mix(fill, vec3(1.0), 0.16 * (1.0 - down))`, `down` running 0 at
/// the top of the body to 1 at its bottom.
///
/// The port composites this *over* the body rather than retinting it, so the body keeps its own flat
/// colour (a unit's colour stays a real fill of that colour) and this is a white wash at `lift` alpha
/// fading to nothing down the part — which over the fill is the same mix the shader paints.
pub fn shaded(lift: f32) -> Gradient {
    let white = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    let clear = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.0,
    };
    Gradient::linear_angle(
        std::f32::consts::PI,
        [(0.0, Color { a: lift, ..white }), (1.0, clear)],
    )
}

/// A furry unit's base tone with its fur burnt off: `if (naked) base = mix(NAKED_SKIN, base,
/// undead ? 0.45 : 0.0)` (`c3e6031.pretty.js:22213`, `boarBean` and `cheetahBean`).
///
/// A false `naked` is the identity, so a caller never needs a branch of its own; a risen one keeps
/// 45% of its own colour under the skin.
pub fn naked_tone(base: (f32, f32, f32), naked: bool, undead: bool) -> (f32, f32, f32) {
    if !naked {
        return base;
    }
    let k = if undead { 0.45 } else { 0.0 };
    let skin = super::motion::NAKED_SKIN;
    let mix = |c: f32, b: f32| c + (b - c) * k;
    (
        mix(skin.0, base.0),
        mix(skin.1, base.1),
        mix(skin.2, base.2),
    )
}
