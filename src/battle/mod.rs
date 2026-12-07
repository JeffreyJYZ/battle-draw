pub mod backdrop;
pub mod chrome;
pub mod effects;
pub mod field;
pub mod ground;
pub mod hud;
pub mod terrain_layer;
pub mod view;

#[cfg(test)]
#[path = "field_fixture.rs"]
mod field_fixture;

#[cfg(test)]
#[path = "field_unit_tests.rs"]
mod field_unit_tests;

#[cfg(test)]
#[path = "field_bench.rs"]
mod field_bench;

pub use backdrop::{HORIZON_FRACTION, View, horizon_y};
pub use ground::{GROUND_COLOR, terrain_color};
