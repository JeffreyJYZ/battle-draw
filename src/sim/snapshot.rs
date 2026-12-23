//! Renderer-facing view of the world. Field set is preserved from the
//! pre-port version so `src/battle/view.rs` and `hud.rs` keep working.

use super::terrain::TerrainKind;
use crate::data::BRUSHES;
use crate::types::{BrushId, Vec2};

/// The colour a brush draws in, from the catalogue (`look.color` in the bundle). A brush id past
/// the catalogue falls back to grey rather than panicking: the sim never produces one, and this
/// path runs per unit per frame.
fn color_of(brush: BrushId) -> (f32, f32, f32) {
    BRUSHES
        .get(brush.0 as usize)
        .map_or((0.5, 0.5, 0.5), |b| b.color)
}

#[derive(Clone, Debug, Default)]
pub struct SnapUnit {
    pub pos: Vec2,
    /// Extracted vertical height px (`Unit::z`), so the renderer can lift a
    /// thrown body. 0 on the ground.
    pub z: f32,
    pub facing: f32,
    pub hp_ratio: f32,
    pub team: u8,
    pub alive: bool,
    pub brush: BrushId,
    /// The extracted stride phase `v_walk.x` (`Unit::anim.walk_phase`), the
    /// cycle a gait picks its foot state from.
    pub phase: f32,
    /// Extracted `state[i]` (`c3e6031.pretty.js:11546`): Idle 0, Advance 1,
    /// Engage 2, Alert 3, Charge 4, Flee 5. The renderer reads it for gait.
    pub state: u8,
    /// Extracted `morale[i]`: a routing unit can be tinted by its `fleeColor`.
    pub morale: f32,
    /// Extracted plague state: `pastOnset` is the 4 s-onset `d.e` test, so a
    /// sick unit can be shown with its cough/slump without a second pass.
    pub plague: bool,
    /// Extracted `bravery[i]` (`:6934`), exposed for the stats screen.
    pub bravery: f32,
    /// Extracted `radius[i]` (`:6931`, stamped as `look.radius * (1 + tri() * radiusJitter)`).
    /// The unit's quad spans `±UNIT_EXTENT.x` body radii, i.e. `6 * radius` across: `:27693`
    /// packs `d[$ + 3] = 3 * y * M * D`, the quad's half-width, and the shader doubles it with
    /// `UNIT_EXTENT` (`:22209`).
    pub radius: f32,
    /// The unit's own colour, `look.color` (`:12411` for the Soldier, `:21405` for the Giant):
    /// the palette brush's, never the team's. The team is drawn by the midline and labels.
    pub color: (f32, f32, f32),
    /// One of `sim::pose`'s ids: the silhouette branch the shader takes at this unit's state.
    pub pose: u8,
    /// The pose's own variant, `0` for every pose but a Roman's look (`romanV` 0..4).
    pub pose_variant: u8,
}

#[derive(Clone, Debug, Default)]
pub struct SnapTerrain {
    pub kind: u8,
    pub pos: Vec2,
    pub radius: f32,
    pub hp: f32,
    /// Footprint aspect for a box kind (a wall is `radius` wide by
    /// `radius/aspect` deep); `0` means a circle.
    pub aspect: f32,
    /// Extracted tree canopy radius over the trunk (`Terrain::canopy_radius`), 0
    /// for every other kind.
    pub canopy: f32,
    /// Per-cell water depth (water rows only), the ramp `water.frag` samples:
    /// the bundle's `level` plus the softened wet and deep channels.
    pub water: Option<super::terrain_mask::WaterCells>,
    /// Ice crack level and lake tint (ice rows only): `ice.frag`'s green and
    /// blue channels.
    pub ice: Option<super::terrain_ice::IceSheet>,
    /// The ice field's per-cell texture channels for an ice row: the mask
    /// `hp > 0` softened twice and each cell's crack level
    /// (`IceField::cells_view`, `c3e6031.pretty.js:24695-24727`).
    pub ice_cells: Option<super::terrain_ice::IceCells>,
}

#[derive(Clone, Debug, Default)]
pub struct SnapProjectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub kind: u8,
    /// Blast radius on expiry or contact (0 = no blast).
    pub blast: f32,
    /// Projectile damage, used to size thrown/mine-class shots.
    pub damage: f32,
    /// A plasma bolt (`plasma: true`).
    pub plasma: bool,
    /// Extracted tracer trail length in px (`c3e6031.pretty.js:11466`, Sniper
    /// 140), 0 when untraced. The renderer owns the drawing.
    pub trail: f32,
    /// Arc height in px (`Projectile::apex`) and the flight clock it is
    /// normalised against: the body draws `4*apex*r*(1-r)` up, `r = 1 - life/max_life`.
    pub apex: f32,
    pub life: f32,
    pub max_life: f32,
}

/// One ant hill, the extracted `Y.e.AntHill` body (`module527.txt:407-467`).
///
/// The hill is a unit in the sim but not a *combatant*, so it is published on its
/// own list: [`SnapUnit`] carries a palette brush and the HUD groups by brush, and
/// a hill has neither. `hp_ratio` is what a renderer needs to show a hill being
/// worn down, and `burning` to show it alight. Its growth rides beside it in
/// [`Snapshot::hill_growth`], index for index.
#[derive(Clone, Debug, Default)]
pub struct SnapHill {
    pub pos: Vec2,
    pub radius: f32,
    pub hp_ratio: f32,
    pub team: u8,
    pub alive: bool,
    pub burning: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SnapPeel {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub cool: f32,
    pub afloat: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SnapHat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub size: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub spin: f32,
    pub shape: u32,
    pub color: (f32, f32, f32),
    pub time: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub units: Vec<SnapUnit>,
    /// For each row of `units`, that unit's index in `World::units`. Props are not
    /// published, so the two lists diverge once a hill exists; presentation effects
    /// (hit flash, hop squash) are keyed by world index and must be read through
    /// [`Snapshot::world_index`], never by row.
    pub unit_world: Vec<usize>,
    pub terrains: Vec<SnapTerrain>,
    pub projectiles: Vec<SnapProjectile>,
    /// Every colony's hill body, drawn as scenery rather than as a unit.
    pub hills: Vec<SnapHill>,
    /// The animation channels beside each unit, index-parallel to `units`: the
    /// mood that reddens an eye, the sway spring, the walk phase, the Giant's
    /// meal (smoothstepped and raw) and the clock its darting pupil reads, plus
    /// the undead bit that milks a risen unit's eye.
    pub motion: Vec<SnapMotion>,
    /// How grown each hill in `hills` is, index-parallel to it.
    pub hill_growth: Vec<SnapHillGrowth>,
    pub samples: Vec<(f32, u32, u32)>,
    pub left_alive: u32,
    pub right_alive: u32,
    /// The kill list, oldest first: empty unless the world's log is enabled
    /// (`c3e6031.pretty.js:14298`; the report card's highlight tiles read it).
    pub kills: Vec<super::kill_log::Kill>,
    pub hats: Vec<SnapHat>,
    pub peels: Vec<SnapPeel>,
}

impl Snapshot {
    /// The world index of the unit in snapshot row `i`. A hand-built snapshot with
    /// no map (a bench, an old fixture) has no props, so its row is its world index.
    pub fn world_index(&self, i: usize) -> usize {
        self.unit_world.get(i).copied().unwrap_or(i)
    }
}

#[path = "snapshot_motion.rs"]
mod motion_rows;
pub use motion_rows::{SnapHillGrowth, SnapMotion, aim_angle, daze};

#[path = "snapshot_motion_row.rs"]
mod motion_row;

#[path = "snapshot_rebuild.rs"]
mod rebuild;

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "snapshot_daze_tests.rs"]
mod daze_tests;

#[cfg(test)]
#[path = "snapshot_raise_tests.rs"]
mod raise_tests;
