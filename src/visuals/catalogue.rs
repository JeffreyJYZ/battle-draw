//! The catalogue's own shape: which brushes are beans, which are their own SDF, and the budgets the
//! drawn geometry is held to. A reader asking "how many body families are there" starts here.
//!
//! These are indices into `crate::data::BRUSHES`, the catalogue order, so a test can name a brush by
//! position and assert its name in the same breath (`src/visuals/tests/compose.rs`).

/// Put back if a caller needs a quad budget: the reference's unit quad is 6×4 body radii, and
/// the old 64-point budget is what the stroke-era silhouette could not exceed. Kept so the value is
/// not silently lost, and asserted in the tests.
#[cfg_attr(not(test), allow(dead_code))]
pub const VERTEX_BUDGET: usize = 256;

/// The most fills one unit may add to the frame. The reference paints a bean in at most ten parts
/// (two feet, the body, two eyes, two pupils, up to three kit parts), so a brush over this is a
/// generator bug, not a budget question.
pub const MAX_LAYERS: usize = 10;

/// The brushes the reference draws on the shared bean body. Every one carries kit, because the
/// shader gives every bean-drawn shape a hat or a body overlay.
#[cfg_attr(not(test), allow(dead_code))]
pub const BEAN_BRUSHES: &[usize] = &[0, 1, 2, 3, 4, 5, 7, 16, 18, 21];
/// The brushes whose kit the shader's `beanBody`/`beanHeadgear`/`beanWeapon` branches name. In this
/// port that is the same set as the bean brushes: no brush is a kit-less bean.
#[cfg_attr(not(test), allow(dead_code))]
pub const KIT_BRUSHES: &[usize] = &[0, 1, 2, 3, 4, 5, 7, 16, 18, 21];
/// The brushes drawn as their own SDF rather than as a bean.
#[cfg_attr(not(test), allow(dead_code))]
pub const OWN_SHAPE_BRUSHES: &[usize] = &[6, 8, 9, 10, 11, 12, 13, 14, 15, 17, 19, 20];
/// The brushes the reference paints as ground layers, not per-instance units.
#[cfg_attr(not(test), allow(dead_code))]
pub const LAYER_BRUSHES: &[usize] = &[22, 23, 24];
/// The brushes drawn as standalone props (a mine, a peel, a barrel, a tree).
#[cfg_attr(not(test), allow(dead_code))]
pub const PROP_BRUSHES: &[usize] = &[25, 26, 27, 28];
