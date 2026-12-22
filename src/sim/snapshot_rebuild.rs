//! [`Snapshot::rebuild`].
use super::super::world::World;
use super::TerrainKind;
use super::{
    SnapHill, SnapHillGrowth, SnapMotion, SnapProjectile, SnapTerrain, SnapUnit, Snapshot,
};
use crate::sim::fmath::Det;
use crate::types::BrushId;
/// The extracted eye-dart spread, `0.618034` (`c3e6031.pretty.js:26375`,
/// `(0.618034 * i) % 1`): each Giant's pupil is on its own beat.
const DART_SPREAD: f32 = 0.618034;
impl Snapshot {
    pub fn rebuild(&mut self, w: &World) {
        self.units.clear();
        self.unit_world.clear();
        self.terrains.clear();
        self.projectiles.clear();
        self.hills.clear();
        self.hats.clear();
        self.peels.clear();
        self.motion.clear();
        self.hill_growth.clear();
        self.kills.clear();
        if w.records.kills.enabled {
            self.kills.extend(w.records.kills.iter().copied());
        }
        for (i, u) in w.units.iter().enumerate() {
            // A prop is not a unit on the field: the hill is published on
            // `hills` so the renderer draws it as scenery, not as a brush body.
            if u.is_prop() {
                if super::super::hill::is_hill(u) {
                    self.hills.push(SnapHill {
                        pos: u.pos,
                        radius: u.radius,
                        hp_ratio: u.hp_ratio(),
                        team: u.team,
                        alive: u.alive,
                        burning: u.burning > 0.0,
                    });
                    self.hill_growth.push(SnapHillGrowth {
                        size: (u.aim.x / super::super::hill::MAX_SIZE).clamp(0.0, 1.0),
                        entrances: u.aim.y.clamp(1.0, super::super::hill::MAX_ENTRANCES) as u8,
                        wander: u.forage_timer,
                    });
                }
                continue;
            }
            let (pose, pose_variant) = super::super::pose::pose_for(u);
            let dragon = super::super::dragon::pose(w, i);
            let giant = u.kind == super::super::unit_kind::UnitKind::Giant;
            // The row's world index: the effects layer keys its per-unit arrays by
            // this, and a prop above has already made the two lists differ.
            self.unit_world.push(i);
            self.units.push(SnapUnit {
                pos: u.pos,
                z: u.z,
                facing: u.facing,
                hp_ratio: u.hp_ratio(),
                team: u.team,
                alive: u.alive,
                brush: BrushId(u.def as u32),
                phase: u.anim.walk_phase,
                state: u.state,
                morale: u.morale,
                plague: u.plague > 0.0 && w.time - u.plague_at >= super::super::plague::ONSET,
                bravery: u.bravery,
                radius: u.radius,
                color: super::color_of(BrushId(u.def as u32)),
                pose,
                pose_variant,
            });
            self.motion.push(SnapMotion {
                mood: u.anim.mood,
                angry: super::super::anim::angry(u),
                sway: u.anim.sway,
                walk_phase: u.anim.walk_phase,
                stride_size: u.anim.stride_size,
                limp: u.anim.limp,
                eating: super::super::anim::eating(u),
                eat: super::super::anim::eat_fraction(u),
                undead: u.extracted_undead(),
                skeleton: u.skeleton,
                hatless: u.hatless,
                attack: u.stance.attack,
                aim: super::aim_angle(u.facing),
                daze: super::motion_rows::daze(u.stun),
                flinch_at: u.flinch_at,
                time: w.time,
                dart_seed: (DART_SPREAD * i as f32).det_fmod(1.0),
                hop_lift: u.slime.lift,
                giant_tree: u.giant.role,
                giant_lift: u.giant.lift(w.time),
                // The Giant's two pose components: `w` is the 10/s cooldown wind-up and
                // `y` the 0.6 s strike ramp. Both are integrated by the sim; other brushes
                // publish zero even when their own `stance.attack` is armed.
                giant_windup: if giant { u.anim.windup } else { 0.0 },
                giant_attack: if giant { u.stance.attack } else { 0.0 },
                raise: super::motion_rows::mage_raise(u.def, u.sub_state, u.timer, w.time),
                dragon_wings: dragon.wings,
                dragon_flap: dragon.flap,
                dragon_jaws: dragon.jaws,
                dragon_tail: dragon.tail,
                dragon_head: dragon.head,
            });
        }
        let ice_cells = if w.ice.cells() > 0 {
            Some(w.ice.cells_view())
        } else {
            None
        };
        for t in &w.terrains {
            let (aspect, canopy) = match t.shape {
                super::super::terrain::Shape::Box { aspect } => (aspect, 0.0),
                super::super::terrain::Shape::Circle => (0.0, t.canopy_radius().unwrap_or(0.0)),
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
                water: match t.kind {
                    TerrainKind::Water => Some(w.water.window_at(t, w.time)),
                    _ => None,
                },
                ice: match t.kind {
                    TerrainKind::Ice => Some(w.ice.sheet(t, &w.water)),
                    _ => None,
                },
                ice_cells: match t.kind {
                    TerrainKind::Ice => ice_cells.clone(),
                    _ => None,
                },
            });
        }
        for p in &w.projectiles {
            if p.alive {
                self.projectiles.push(SnapProjectile {
                    pos: p.pos,
                    vel: p.vel,
                    kind: 0,
                    blast: p.blast,
                    damage: p.damage,
                    plasma: p.plasma,
                    trail: p.trail,
                });
            }
        }
        for h in w.hats.iter() {
            self.hats.push(super::SnapHat {
                x: h.x,
                y: h.y,
                z: h.z,
                size: h.size,
                vx: h.vx,
                vy: h.vy,
                vz: h.vz,
                spin: h.spin,
                shape: h.shape,
                color: h.color,
                time: h.time,
            });
        }
        self.peels.clear();
        for i in 0..w.peels.high {
            if w.peels.alive[i] == 0 {
                continue;
            }
            self.peels.push(super::SnapPeel {
                x: w.peels.x[i],
                y: w.peels.y[i],
                vx: w.peels.vx[i],
                vy: w.peels.vy[i],
                angle: w.peels.angle[i],
                cool: w.peels.cool[i],
                afloat: w.peels.afloat[i] == 1,
            });
        }
        self.samples = w.samples.clone();
        self.left_alive = w
            .units
            .iter()
            .filter(|u| u.alive && u.team == 0 && !u.is_prop())
            .count() as u32;
        self.right_alive = w
            .units
            .iter()
            .filter(|u| u.alive && u.team == 1 && !u.is_prop())
            .count() as u32;
    }
}
