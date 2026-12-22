pub mod backdrop;
pub mod chrome;
pub mod effects;
pub mod field;
pub mod ground;
pub mod hud;
pub mod terrain_layer;
pub mod view;

mod terrain_bands;
mod terrain_cells;
mod terrain_chips;
mod terrain_contour;
mod terrain_detail;
mod terrain_ice;
mod terrain_ice_sheen;
mod terrain_net;
mod terrain_ripple;
mod terrain_stamps;
mod terrain_wall;
mod terrain_wall_courses;
mod terrain_wall_edges;
mod terrain_wall_stone;
mod terrain_wall_taper;
mod terrain_water;
mod terrain_water_union;

mod perch;

pub mod canopy_front;

#[cfg(test)]
#[path = "field_fixture.rs"]
mod field_fixture;

#[cfg(test)]
#[path = "field_unit_tests.rs"]
mod field_unit_tests;

#[cfg(test)]
#[path = "field_pose_tests.rs"]
mod field_pose_tests;

#[cfg(test)]
#[path = "field_duck_tests.rs"]
mod field_duck_tests;

#[cfg(test)]
#[path = "field_hill_tests.rs"]
mod field_hill_tests;

#[cfg(test)]
#[path = "field_bench.rs"]
mod field_bench;

pub use backdrop::{View, sky_color};
pub use ground::{GROUND_COLOR, GROUND_SHADOW, terrain_color};
