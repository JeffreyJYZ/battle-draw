//! Risen reaching arms on current main, and the ribs on kept bodies.
//!
//! The bundle's `bean()` draws `zombieArm(..., far, ...)` under `undead || shape == 3`
//! (`c3e6031.pretty.js:22213`, shader line 2792), then forces `beanWeapon` to shape 3 when
//! `reaching = bodyMode != 2 && (undead || shape == 3)` (line 2862). On current main no humanoid
//! keeps its body on a raise (`defs_table::keeps_body_on_raise`), so every risen humanoid *is* a
//! Zombie bean and the two arms ride on the Zombie brush's own shape ops. Beasts keep their bodies
//! and get ribs, not arms or rot. These tests read that mapping and the built draws, not the paint
//! table, so a change to either the raise or the arm transcription fails here.

use super::super::data::idx;
use super::layers_fixture::{draw_moved, fills, row};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn drawn(brush: u32, m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(brush, AT, 26.0, Step::Left, m))
}

fn risen(m: Motion) -> Motion {
    Motion { undead: true, ..m }
}

fn has_exact(f: &[(rune::Color, Vec<[f32; 2]>)], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| {
        (x.r - c.0).abs() < 1e-3 && (x.g - c.1).abs() < 1e-3 && (x.b - c.2).abs() < 1e-3
    })
}

/// Every risen humanoid takes the Zombie template, whose shape-op tree carries both arms; the
/// living humanoid's tree carries a weapon arm instead. Bundle lines 2792/2862 are met through
/// `shape == 3`, so no undead-conditioned arm branch is needed or present on a kept-body brush.
#[test]
fn a_raised_humanoid_carries_the_zombies_reaching_arm_ops() {
    for name in ["Soldier", "Roman", "Sniper", "Giant"] {
        assert!(
            !crate::sim::defs_table::keeps_body_on_raise(name),
            "{name} keeps its body, so its arms need their own branch"
        );
    }
    let z = row("Zombie");
    let far = z
        .layers
        .iter()
        .find(|l| l.tag == "arm.far")
        .expect("no far zombie arm");
    let near = z
        .layers
        .iter()
        .find(|l| l.tag == "arm.near")
        .expect("no near zombie arm");
    // `zombieArm`: far is base * 0.78 behind the body; near is base in the weapon stage; both
    // inked at 0.09 (ink.ts:49-50, accents.ts:211-212).
    assert!((far.mul - 0.78).abs() < 1e-3, "far arm tint {}", far.mul);
    assert!((near.mul - 1.0).abs() < 1e-3, "near arm tint {}", near.mul);
    assert!((far.ink - 0.09).abs() < 1e-3 && (near.ink - 0.09).abs() < 1e-3);
    assert!(far.stage < near.stage, "the far arm is not behind the body");
    let live = row("Soldier");
    assert!(
        live.layers
            .iter()
            .all(|l| l.tag != "arm.far" && l.tag != "arm.near"),
        "a living humanoid drew the zombie arms"
    );
    assert!(live.layers.iter().any(|l| l.tag == "rifle"));
}

/// The far arm's `0.78` tint is unique on the Zombie brush, so it proves the arm was really
/// painted; a live Zombie draws it too (`shape == 3`), a risen humanoid because it is a Zombie.
#[test]
fn the_far_reaching_arm_is_painted_on_a_risen_humanoid() {
    let z = idx("Zombie") as u32;
    let far = (0.5f32 * 0.78, 0.5f32 * 0.78, 0.5f32 * 0.78);
    let plain = drawn(z, Motion::REST);
    let up = drawn(z, risen(Motion::REST));
    assert!(has_exact(&plain, far), "a live Zombie has no far arm");
    assert!(has_exact(&up, far), "a risen humanoid has no far arm");
    // Nothing else on the brush carries 0.78: one far-arm fill in each draw.
    let count = |f: &[(rune::Color, Vec<[f32; 2]>)]| {
        f.iter().filter(|(c, _)| (c.r - far.0).abs() < 1e-3).count()
    };
    assert_eq!(count(&plain), 1);
    assert_eq!(count(&up), 1);
}

/// A raised Boar keeps its own body (`raise_body_tests`) and adds ribs through `undead`, three
/// clipped stripes at `base * 0.55`; the bundle gives it no rot (bundle line 1301).
#[test]
fn a_raised_boar_draws_three_ribs_and_no_rot() {
    let brush = idx("Boar") as u32;
    let rib = (0.5f32 * 0.55, 0.5f32 * 0.55, 0.5f32 * 0.55);
    let live = drawn(brush, Motion::REST);
    let up = drawn(brush, risen(Motion::REST));
    assert!(!has_exact(&live, rib), "a living boar drew ribs");
    assert!(has_exact(&up, rib), "a raised boar drew no ribs");
    assert_eq!(
        row("Boar")
            .layers
            .iter()
            .find(|l| l.tag == "ribs")
            .expect("no ribs layer")
            .loops
            .len(),
        3,
        "the ribs are not three stripes"
    );
    assert!(
        row("Boar").layers.iter().all(|l| l.tag != "rot"),
        "a boar has a rot overlay"
    );
}

/// A raised Rat keeps its body and adds ribs at `base * 0.6`, three stripes clipped to its
/// torso (bundle line 1396); its sub-pixel width is why the 1x check uses the Boar too.
#[test]
fn a_raised_rat_draws_three_ribs_and_no_rot() {
    let brush = idx("Rat") as u32;
    let rib = (0.5f32 * 0.6, 0.5f32 * 0.6, 0.5f32 * 0.6);
    let live = drawn(brush, Motion::REST);
    let up = drawn(brush, risen(Motion::REST));
    assert!(!has_exact(&live, rib), "a living rat drew ribs");
    assert!(has_exact(&up, rib), "a raised rat drew no ribs");
    assert_eq!(
        row("Rat")
            .layers
            .iter()
            .find(|l| l.tag == "ribs")
            .expect("no ribs layer")
            .loops
            .len(),
        3,
        "the ribs are not three stripes"
    );
    assert!(
        row("Rat").layers.iter().all(|l| l.tag != "rot"),
        "a rat has a rot overlay"
    );
}

/// The capture scene really publishes a risen Zombie (the raised Giant), so the 1x still is of
/// this draw path and not a hand-set `undead` flag.
#[test]
fn the_risen_beasts_scene_publishes_a_zombie_with_the_arms() {
    let s = crate::demo::snap_state(crate::demo::SnapState::RisenBeasts);
    let b = s.battle.as_ref().expect("no battle in the risen scene");
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    let zombie = crate::sim::defs::index_of("Zombie") as u32;
    let at = b
        .world
        .units
        .iter()
        .position(|u| u.alive && u.undead && u.def == zombie as usize)
        .expect("the scene raised no Zombie body");
    assert!(snap.motion[at].undead && snap.motion[at].skeleton);
    assert_eq!(snap.units[at].brush.0, zombie);
}
