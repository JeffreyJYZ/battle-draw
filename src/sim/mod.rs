pub mod ai;
pub mod alligator;
pub mod anim;
pub mod ant;
pub mod ape;
pub mod archer;
#[cfg(test)]
mod at_point_tests;
pub mod attack;
pub mod attack_fire;
mod attack_fire_flame;
#[cfg(test)]
mod attack_fire_flame_tests;
mod attack_fire_geometry;
pub mod battle;
pub mod battle_setup;
pub mod battle_watch;
pub mod blast_ring;
pub mod blasts;
pub mod boar;
#[cfg(test)]
mod bullet_frozen_aquatic_tests;
pub mod bullet_hat_knock;
pub mod bullet_near_miss;
#[cfg(test)]
mod bullet_near_miss_tests;
#[cfg(test)]
mod bullet_push_tests;
#[cfg(test)]
mod bullet_submerged_tests;
pub mod cavalry;
mod cavalry_x;
pub mod charge;
pub mod cheetah;
pub mod clock;
pub mod cohort_intel;
pub mod colony;
pub mod colony_carry;
pub mod colony_consts;
pub mod colony_defend;
pub mod colony_dig;
pub mod colony_forage;
pub mod colony_hatch;
pub mod colony_hill;
pub mod colony_pour;
pub mod colony_reserve;
pub mod colony_seed;
pub mod combat;
pub mod conceal;
pub mod conceal_state;
pub mod contact_reaction;
pub mod corpse;
pub mod damage;
pub mod defs;
mod defs_flags;
pub mod defs_table;
mod density_table;
pub mod dragon;
pub mod dust;
pub mod explosion;
pub mod fear;
pub mod fire;
pub mod flock;
pub mod fmath;
pub mod formation;
pub mod giant_attack;
pub mod giant_swing;
#[cfg(test)]
mod grenade_bounce_sound_tests;
pub mod grid;
pub mod hat_pool;
pub mod hill;
pub mod hill_death;
#[cfg(test)]
mod hit_shock_tests;
#[cfg(test)]
#[path = "ice_crack_sound_tests.rs"]
mod ice_crack_sound_tests;
pub mod ice_events;
pub mod kill_log;
pub mod melee;
pub mod morale;
pub mod morale_table;
mod morale_table_nonbreak;
#[cfg(test)]
mod morale_table_tests;
pub mod motion;
pub mod necromancer;
pub mod necromancer_consts;
pub mod necromancer_state;
pub mod ninja;
pub mod peel_pool;
pub mod piranha;
pub mod plague;
mod plague_cough;
#[cfg(test)]
mod plague_fix_tests;
pub mod pose;
pub mod projectile;
pub mod projectile_arrow;
pub mod projectile_def;
mod projectile_deflect;
pub mod projectile_expire;
mod projectile_flame;
pub mod projectile_hit;
mod projectile_owner;
#[cfg(test)]
mod projectile_path_tests;
pub mod projectile_step;
pub mod raise_defs;
pub mod rat;
pub mod records;
pub mod result;
pub mod rng;
pub mod roman_march;
pub mod slime;
pub mod snake;
pub mod snake_bodies;
pub mod snake_body;
pub mod snapshot;
pub mod spawn;
pub mod spawn_place;
pub mod spawn_unit;
pub mod specials;
pub mod specials_apply;
pub mod specials_blast;
pub mod specials_split;
pub mod stance;
pub mod state;
pub mod stats_counters;
pub mod steam;
pub mod step;
pub mod step_move;
pub mod step_sound;
pub mod stomp;
pub mod sway;
pub mod terrain;
pub mod terrain_cells;
pub mod terrain_consts;
pub mod terrain_hazards;
pub mod terrain_ice;
pub mod terrain_mask;
pub mod terrain_shape;
pub mod toss;
pub mod trample;
pub mod unit;
pub mod unit_kind;
pub mod voices;
pub mod water_fx;
pub mod water_life;
pub mod water_taint;
pub mod world;
pub use defs::UNIT_DEFS;
#[cfg(test)]
#[path = "barrel_mine_blast_tests.rs"]
mod barrel_mine_blast_tests;
#[cfg(test)]
#[path = "barrel_shot_tests.rs"]
mod barrel_shot_tests;
#[cfg(test)]
#[path = "blast_shared_arms_tests.rs"]
mod blast_shared_arms_tests;
#[cfg(test)]
#[path = "determinism_tests.rs"]
mod determinism_tests;
#[cfg(test)]
#[path = "robustness_tests.rs"]
mod robustness_tests;
#[cfg(test)]
mod roman_shield_block_tests;
#[cfg(test)]
#[path = "specials_blast_fix_tests.rs"]
mod specials_blast_fix_tests;
#[cfg(test)]
#[path = "specials_fixes_tests.rs"]
mod specials_fixes_tests;
#[cfg(test)]
#[path = "specials_infect_fix_tests.rs"]
mod specials_infect_fix_tests;
#[cfg(test)]
#[path = "specials_split_fix_tests.rs"]
mod specials_split_fix_tests;
#[cfg(test)]
mod stats_lines_tests;

#[cfg(test)]
#[path = "behaviour_colony_tests.rs"]
mod behaviour_colony_tests;
#[cfg(test)]
#[path = "behaviour_dragon_tests.rs"]
mod behaviour_dragon_tests;
#[cfg(test)]
#[path = "behaviour_giant_tests.rs"]
mod behaviour_giant_tests;
#[cfg(test)]
#[path = "behaviour_hazards_tests.rs"]
mod behaviour_hazards_tests;
#[cfg(test)]
#[path = "behaviour_ice_tests.rs"]
mod behaviour_ice_tests;
#[cfg(test)]
#[path = "behaviour_necromancer_tests.rs"]
mod behaviour_necromancer_tests;
#[cfg(test)]
#[path = "behaviour_plague_tests.rs"]
mod behaviour_plague_tests;
#[cfg(test)]
#[path = "behaviour_water_tests.rs"]
mod behaviour_water_tests;
#[cfg(test)]
#[path = "hat_pool_tests.rs"]
mod hat_pool_tests;
#[cfg(test)]
#[path = "ricochet_spark_tests.rs"]
mod ricochet_spark_tests;
