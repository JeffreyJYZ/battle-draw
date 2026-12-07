//! Renderer-facing view of the world. Field set is preserved from the
//! pre-port version so `src/battle/view.rs` and `hud.rs` keep working.

use super::terrain::TerrainKind;
use super::world::World;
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
    /// The unit's quad spans `±UNIT_EXTENT.x` body radii, i.e. `6 * radius` across, so the
    /// drawn width is `3 * radius` (`:27693` packs `d[$ + 3] = 3 * y * M * D` from it).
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
}

#[derive(Clone, Debug, Default)]
pub struct SnapProjectile {
    pub pos: Vec2,
    pub kind: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub units: Vec<SnapUnit>,
    pub terrains: Vec<SnapTerrain>,
    pub projectiles: Vec<SnapProjectile>,
    pub samples: Vec<(f32, u32, u32)>,
    pub left_alive: u32,
    pub right_alive: u32,
}

impl Snapshot {
    pub fn rebuild(&mut self, w: &World) {
        self.units.clear();
        self.terrains.clear();
        self.projectiles.clear();
        for u in &w.units {
            let (pose, pose_variant) = super::pose::pose_for(u);
            self.units.push(SnapUnit {
                pos: u.pos,
                z: u.z,
                facing: u.facing,
                hp_ratio: u.hp_ratio(),
                team: u.team,
                alive: u.alive,
                brush: BrushId(u.def as u32),
                phase: u.facing,
                state: u.state,
                morale: u.morale,
                plague: u.plague > 0.0 && w.time - u.plague_at >= super::plague::ONSET,
                bravery: u.bravery,
                radius: u.radius,
                color: color_of(BrushId(u.def as u32)),
                pose,
                pose_variant,
            });
        }
        for t in &w.terrains {
            let (aspect, canopy) = match t.shape {
                super::terrain::Shape::Box { aspect } => (aspect, 0.0),
                super::terrain::Shape::Circle => (0.0, t.canopy_radius().unwrap_or(0.0)),
            };
            self.terrains.push(SnapTerrain {
                kind: match t.kind {
                    TerrainKind::Wall => 0,
                    TerrainKind::Water => 1,
                    TerrainKind::Ice => 2,
                    TerrainKind::Mines => 3,
                    TerrainKind::Banana => 4,
                    TerrainKind::Barrel => 5,
                    TerrainKind::Tree => 6,
                },
                pos: t.pos,
                radius: t.radius,
                hp: t.hp,
                aspect,
                canopy,
            });
        }
        for p in &w.projectiles {
            if p.alive {
                self.projectiles.push(SnapProjectile {
                    pos: p.pos,
                    kind: 0,
                });
            }
        }
        self.samples = w.samples.clone();
        self.left_alive = w.units.iter().filter(|u| u.alive && u.team == 0).count() as u32;
        self.right_alive = w.units.iter().filter(|u| u.alive && u.team == 1).count() as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::super::world::World;
    use super::*;

    #[test]
    fn rebuild_empty() {
        let w = World::new(10.0, 10.0, 1);
        let mut s = Snapshot::default();
        s.rebuild(&w);
        assert!(s.units.is_empty());
    }
}
