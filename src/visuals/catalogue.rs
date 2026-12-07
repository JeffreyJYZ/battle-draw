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

/// The most fills one unit may add to the frame. The reference paints a bean in at most twelve
/// parts: two feet, the body, `beanBody`'s shading wash, the eye whites, the pupils, and up to five
/// kit parts — the Roman carries a crest, a helmet, a shield, the shield's painted face and two
/// spear pieces. A risen bean adds one more: the rot `bean()` paints inside `if (undead)`, which the
/// Roman carries at thirteen; a skeleton adds its cage and the ink band beside the ribs, at
/// fifteen. So a brush over this is a generator bug, not a budget question.
pub const MAX_LAYERS: usize = 15;

/// The most draw ops one unit may add: its fills, plus one ink stroke per loop of every part the
/// shader inks (`inked()`, `c3e6031.pretty.js:22213`). The Roman is the worst at 23: 15 fills
/// (twelve parts, the risen rot which has no rim, the cage and its ink) and 8 inked loops. The
/// bench in `tests/layers_budget.rs` reports what that costs at 5000 units.
pub const MAX_OPS: usize = 23;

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
///
/// The ant hill is a prop too, but not a brush: the sim publishes it on `Snapshot::hills` rather
/// than the unit list, so it has no `BrushId` and no row in the geometry file. `visuals::hill` is
/// its renderer, drawn from the shader's own `antHillBean` formula.
#[cfg_attr(not(test), allow(dead_code))]
pub const PROP_BRUSHES: &[usize] = &[25, 26, 27, 28];
