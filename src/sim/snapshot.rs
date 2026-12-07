//! Renderer-facing view of the world. Field set is preserved from the
//! pre-port version so `src/battle/view.rs` and `hud.rs` keep working.

use super::terrain::TerrainKind;
use super::world::World;
use crate::types::{BrushId, Vec2};

#[derive(Clone, Debug, Default)]
pub struct SnapUnit {
    pub pos: Vec2,
    pub facing: f32,
    pub hp_ratio: f32,
    pub team: u8,
    pub alive: bool,
    pub brush: BrushId,
    pub phase: f32,
}

#[derive(Clone, Debug, Default)]
pub struct SnapTerrain {
    pub kind: u8,
    pub pos: Vec2,
    pub radius: f32,
    pub hp: f32,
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
            self.units.push(SnapUnit {
                pos: u.pos,
                facing: u.facing,
                hp_ratio: u.hp_ratio(),
                team: u.team,
                alive: u.alive,
                brush: BrushId(u.def as u32),
                phase: u.facing,
            });
        }
        for t in &w.terrains {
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
