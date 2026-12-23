//! The layers the shader paints: separate fills, their own colours, a rim round each part, the
//! paints made inside one, and a walk that steps.
//!
//! The defect this replaces drew each unit as one even-odd silhouette: the eyes were holes, the kit
//! was the body colour, every part met with no edge, and nothing moved. Each test file here holds
//! one half of the fix, reading the built `Shape` back rather than the data that fed it.

#[path = "arm_layer.rs"]
mod arm_layer;
#[path = "attack_pose.rs"]
mod attack_pose;

#[path = "cavalry_coat.rs"]
mod cavalry_coat;
#[path = "cavalry_rider.rs"]
mod cavalry_rider;
#[path = "daze.rs"]
mod daze;
#[path = "daze_face.rs"]
mod daze_face;
#[path = "daze_fixture.rs"]
mod daze_fixture;
#[path = "dragon_pose_gap.rs"]
mod dragon_pose_gap;
#[path = "duck_eye.rs"]
mod duck_eye;
#[path = "duck_render.rs"]
mod duck_render;
#[path = "face.rs"]
mod face;
#[path = "facing.rs"]
mod facing;
#[path = "giant_carry.rs"]
mod giant_carry;
#[path = "hatless.rs"]
mod hatless;
#[path = "katana.rs"]
mod katana;
#[path = "kit_body.rs"]
mod kit_body;
#[path = "kit_untouched.rs"]
mod kit_untouched;
#[path = "kit_weapons.rs"]
mod kit_weapons;
#[path = "layers_beast.rs"]
mod layers_beast;
#[path = "layers_budget.rs"]
mod layers_budget;
#[path = "layers_colour.rs"]
mod layers_colour;
#[path = "layers_dragon.rs"]
mod layers_dragon;
#[path = "layers_dragon_pair.rs"]
mod layers_dragon_pair;
#[path = "layers_fixture.rs"]
mod layers_fixture;
#[path = "layers_ink.rs"]
mod layers_ink;
#[path = "layers_paint.rs"]
mod layers_paint;
#[path = "layers_shade.rs"]
mod layers_shade;
#[path = "layers_walk.rs"]
mod layers_walk;
#[path = "mage_orb.rs"]
mod mage_orb;
#[path = "mage_orb_tint.rs"]
mod mage_orb_tint;
#[path = "mage_staff.rs"]
mod mage_staff;
#[path = "mood_face.rs"]
mod mood_face;
#[path = "mood_gaps.rs"]
mod mood_gaps;
#[path = "mood_marks.rs"]
mod mood_marks;
#[path = "motion.rs"]
mod motion;
#[path = "necromancer_skull.rs"]
mod necromancer_skull;
#[path = "parts.rs"]
mod parts;
#[path = "raise_body_tests.rs"]
mod raise_body_tests;
#[path = "rifle_arm.rs"]
mod rifle_arm;
#[path = "risen_arms.rs"]
mod risen_arms;
#[path = "risen_eyes.rs"]
mod risen_eyes;
#[path = "sickly_overlay.rs"]
mod sickly_overlay;
#[path = "skeleton.rs"]
mod skeleton;
#[path = "skeleton_bench.rs"]
mod skeleton_bench;
#[path = "slime.rs"]
mod slime;
#[path = "snake_daze.rs"]
mod snake_daze;
#[path = "snake_lid.rs"]
mod snake_lid;
#[path = "snake_neck.rs"]
mod snake_neck;
#[path = "sniper_prone.rs"]
mod sniper_prone;
#[path = "standing_feet.rs"]
mod standing_feet;
#[path = "turn_lean.rs"]
mod turn_lean;
#[path = "undead.rs"]
mod undead;
#[path = "unit_turn.rs"]
mod unit_turn;
#[path = "unit_turn_exact.rs"]
mod unit_turn_exact;
