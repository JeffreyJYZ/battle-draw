//! The accents `beanHeadgear` draws its pieces in (`c3e6031.pretty.js:22213`, the `u_palette`
//! uniforms it names). One copy, because the two headgear files both read them and a second set
//! would drift.
//!
//! Values are the reference's own (`render/accents.ts`): `SOLDIER_HELMET`, `GRENADIER_HELMET`,
//! `SNIPER_HAT`, `HOOD`, `MAGE_HAT`, `NINJA_BAND`, and the shared `STEEL`, `BRONZE`,
//! `ROMAN_CREST` and `GOLD_PLUME`.

pub type Rgb = (f32, f32, f32);

pub const SOLDIER_HELMET: Rgb = (0.18, 0.256, 0.331);
pub const GRENADIER_HELMET: Rgb = (0.184, 0.227, 0.173);
pub const SNIPER_HAT: Rgb = (0.354, 0.306, 0.198);
pub const HOOD: Rgb = (0.36, 0.56, 0.33);
pub const NECRO_HOOD: Rgb = (0.17, 0.11, 0.23);
pub const NECRO_EYE: Rgb = (0.72, 0.42, 1.0);
pub const MAGE_HAT: Rgb = (0.17, 0.2, 0.46);
pub const NINJA_BAND: Rgb = (214.0 / 255.0, 48.0 / 255.0, 49.0 / 255.0);
pub const STEEL: Rgb = (0.6, 0.63, 0.67);
pub const BRONZE: Rgb = (237.0 / 255.0, 176.0 / 255.0, 80.0 / 255.0);
pub const ROMAN_CREST: Rgb = (0.88, 0.16, 0.15);
pub const GOLD_PLUME: Rgb = (0.95, 0.74, 0.22);
/// The Roman look 3's gold helm (`:22213`, `vec3(0.96, 0.76, 0.26)`).
pub const GOLD_HELM: Rgb = (0.96, 0.76, 0.26);
/// The Roman look 3's black crest (`:22213`, `vec3(0.16, 0.14, 0.18)`).
pub const BLACK_CREST: Rgb = (0.16, 0.14, 0.18);
/// The Roman look 5's white crest (`:22213`, `vec3(0.97, 0.95, 0.9)`).
pub const WHITE_CREST: Rgb = (0.97, 0.95, 0.9);

/// `OL_BASE`, an outline's width in body radii (`:22213`).
pub const OL_BASE: f32 = 0.0873;

/// A colour multiplied toward black, as the reference writes `NECRO_HOOD * 0.6`.
pub const fn shade(c: Rgb, k: f32) -> Rgb {
    (c.0 * k, c.1 * k, c.2 * k)
}
