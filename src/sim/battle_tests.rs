//! Shared test helpers and the module wiring for the split test files.

use crate::sim::{battle, colony, damage, defs, state, terrain, world};
use crate::types::{Drawing, Stroke, Vec2};

pub fn line(brush: u32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 200.0, y: 0.0 }],
            width: 12.0,
            brush,
        }],
    }
}

pub fn two_unit_world(str_a: f32, str_b: f32) -> (world::World, usize, usize) {
    let mut w = world::World::new(400.0, 400.0, 1);
    let mut a = world::mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 100.0, y: 100.0 });
    a.strength = str_a;
    let mut b = world::mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 120.0, y: 100.0 });
    b.strength = str_b;
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

#[cfg(test)]
#[path = "battle_tests_alarm.rs"]
mod alarm_tests;
#[cfg(test)]
#[path = "battle_tests_arming.rs"]
mod arming_tests;
#[cfg(test)]
#[path = "battle_tests_bands_ratio.rs"]
mod bands_ratio_tests;
#[cfg(test)]
#[path = "battle_tests_bands.rs"]
mod bands_tests;
#[cfg(test)]
#[path = "battle_tests_boar.rs"]
mod boar_tests;
#[cfg(test)]
#[path = "battle_tests_colony_econ.rs"]
mod colony_econ_tests;
#[cfg(test)]
#[path = "battle_tests_colony.rs"]
mod colony_play_tests;
#[cfg(test)]
#[path = "battle_tests_corpse.rs"]
mod corpse_tests;
#[cfg(test)]
#[path = "battle_tests_damage.rs"]
mod damage_tests;
#[cfg(test)]
#[path = "battle_tests_flame.rs"]
mod flame_tests;
#[cfg(test)]
#[path = "battle_tests_foe.rs"]
mod foe_tests;
#[cfg(test)]
#[path = "battle_tests_giant_club.rs"]
mod giant_club_tests;
#[cfg(test)]
#[path = "battle_tests_giant_tree.rs"]
mod giant_tree_tests;
#[cfg(test)]
#[path = "battle_tests_haulers.rs"]
mod hauler_tests;
#[cfg(test)]
#[path = "battle_tests_hill_death.rs"]
mod hill_death_tests;
#[cfg(test)]
#[path = "battle_tests_hill_fire.rs"]
mod hill_fire_tests;
#[cfg(test)]
#[path = "battle_tests_hill.rs"]
mod hill_tests;
#[cfg(test)]
#[path = "battle_tests_hurl.rs"]
mod hurl_tests;
#[cfg(test)]
#[path = "battle_tests_kills.rs"]
mod kills_tests;
#[cfg(test)]
#[path = "battle_tests_landing.rs"]
mod landing_tests;
#[cfg(test)]
#[path = "battle_tests_morale.rs"]
mod morale_tests;
#[cfg(test)]
#[path = "battle_tests_motion.rs"]
mod motion_tests;
#[cfg(test)]
#[path = "battle_tests_plague_corpse.rs"]
mod plague_corpse_tests;
#[cfg(test)]
#[path = "battle_tests_sim.rs"]
mod sim_tests;
#[cfg(test)]
#[path = "battle_tests_splash.rs"]
mod splash_tests;
#[cfg(test)]
#[path = "battle_tests_stance_bench.rs"]
mod stance_bench_tests;
#[cfg(test)]
#[path = "battle_tests_state.rs"]
mod state_tests;
#[cfg(test)]
#[path = "battle_tests_stomp.rs"]
mod stomp_tests;
#[cfg(test)]
#[path = "battle_tests_taint.rs"]
mod taint_tests;
#[cfg(test)]
#[path = "battle_tests_terrain_kinds.rs"]
mod terrain_kinds_tests;
#[cfg(test)]
#[path = "battle_tests_terrain.rs"]
mod terrain_tests;
#[cfg(test)]
#[path = "battle_tests_trample.rs"]
mod trample_tests;
#[cfg(test)]
#[path = "battle_tests_wading.rs"]
mod wading_tests;
#[cfg(test)]
#[path = "battle_tests_water_pace.rs"]
mod water_pace_tests;
#[cfg(test)]
#[path = "battle_tests_water.rs"]
mod water_tests;
