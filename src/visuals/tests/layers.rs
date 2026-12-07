//! The layers the shader paints: separate fills, their own colours, and a walk that steps.
//!
//! The defect this replaces drew each unit as one even-odd silhouette: the eyes were holes, the kit
//! was the body colour, and nothing moved. Each test file here holds one half of the fix, reading the
//! built `Shape` back rather than the data that fed it.

#[path = "layers_colour.rs"]
mod layers_colour;
#[path = "layers_fixture.rs"]
mod layers_fixture;
#[path = "layers_walk.rs"]
mod layers_walk;
