//! A raised beast's eye, read from the production draw path.
//!
//! The bundle reads `skeletal` only inside `beanFace` (`c3e6031.pretty.js:22213`): a beast paints
//! its own disc and pupil, so SOCKET/NECRO_EYE must not reach its tags. The sim raises every body
//! as a skeleton (`sim/necromancer_raise.rs`), which is why the wrong colours showed at unit scale.
//! Each test reads the built `Shape` back rather than the colour table that fed it.

use super::layers_fixture::{INK, IVORY, bbox, draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::skeleton::{NECRO_EYE, SOCKET};
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
const MILKY: (f32, f32, f32) = (0.95, 0.94, 0.77);

type Fill = (rune::Color, Vec<[f32; 2]>);

fn raised() -> Motion {
    Motion {
        undead: true,
        skeletal: true,
        ..Motion::REST
    }
}

fn exact(c: (f32, f32, f32), x: rune::Color) -> bool {
    (x.r - c.0).abs() < 1e-3 && (x.g - c.1).abs() < 1e-3 && (x.b - c.2).abs() < 1e-3
}

fn has(f: &[Fill], c: (f32, f32, f32)) -> bool {
    f.iter().any(|(x, _)| exact(c, *x))
}

fn ink_count(f: &[Fill]) -> usize {
    f.iter().filter(|(x, _)| exact(INK, *x)).count()
}

/// A small INK fill near a beast's pupil, as opposed to the cage's body-wide ink fill.
fn has_pupil(f: &[Fill], at: [f32; 2], r: f32) -> bool {
    f.iter().filter(|(x, _)| exact(INK, *x)).any(|(_, p)| {
        let (x0, y0, x1, y1) = bbox(p);
        let (half, cx, cy) = ((x1 - x0) * 0.5, (x0 + x1) * 0.5, (y0 + y1) * 0.5);
        (half - r).abs() < r * 0.35 && (cx - at[0]).abs() < r * 5.0 && (cy - at[1]).abs() < r * 5.0
    })
}

#[test]
fn a_risen_boar_gets_a_milky_disc_and_emits_no_pupil() {
    let r = 26.0 / 6.0;
    let live = fills(&draw_moved(
        BRUSH_BOAR,
        AT,
        26.0,
        Step::Left,
        Motion {
            skeletal: true,
            ..Motion::REST
        },
    ));
    let risen = fills(&draw_moved(BRUSH_BOAR, AT, 26.0, Step::Left, raised()));
    // The live beast keeps its own face even with the skeleton bit set.
    assert!(has(&live, IVORY), "a live boar lost its ivory eye");
    assert!(
        has_pupil(&live, [AT.x + 1.05 * r, AT.y - 1.14 * r], 0.10935 * r),
        "a live boar drew no pupil"
    );
    assert!(
        !has(&live, SOCKET) && !has(&live, NECRO_EYE),
        "a beast took bean eyes"
    );
    // Raised: the milky disc is the drawn one, at the shader's 0.235 radii (3.16 px at r 13.44).
    let disc = risen
        .iter()
        .find(|(c, _)| exact(MILKY, *c))
        .map(|(_, p)| p)
        .expect("a risen boar drew no milky disc");
    let (x0, _, x1, _) = bbox(disc);
    assert!(
        ((x1 - x0) * 0.5 - 0.235 * r).abs() < 0.05,
        "milky disc radius {} is not 0.235 radii",
        (x1 - x0) * 0.5
    );
    assert!(
        !has(&risen, SOCKET) && !has(&risen, NECRO_EYE),
        "socket on a beast"
    );
    assert_eq!(
        ink_count(&risen) + 1,
        ink_count(&live),
        "the risen boar still drew its pupil"
    );
    assert!(
        !has_pupil(&risen, [AT.x + 1.05 * r, AT.y - 1.14 * r], 0.10935 * r),
        "a risen boar drew a pupil"
    );
}

#[test]
fn a_risen_giant_gets_a_milky_disc_and_emits_no_pupil() {
    let r = 19.0; // quad 114: the audit's 19 px body radius, disc 7.36 px across.
    let quad = 6.0 * r;
    let live = fills(&draw_moved(
        BRUSH_GIANT,
        AT,
        quad,
        Step::Left,
        Motion {
            skeletal: true,
            ..Motion::REST
        },
    ));
    let risen = fills(&draw_moved(BRUSH_GIANT, AT, quad, Step::Left, raised()));
    let disc = risen
        .iter()
        .find(|(c, _)| exact(MILKY, *c))
        .map(|(_, p)| p)
        .expect("a risen Giant drew no milky disc");
    let (x0, _, x1, _) = bbox(disc);
    assert!(
        ((x1 - x0) * 0.5 - 0.3875 * r).abs() < 0.05,
        "milky disc radius {} is not 0.3875 radii",
        (x1 - x0) * 0.5
    );
    assert_eq!(
        ink_count(&risen) + 1,
        ink_count(&live),
        "the risen Giant still drew its pupil"
    );
    assert!(
        !has_pupil(&risen, [AT.x + 0.2 * r, AT.y - 2.4075 * r], 0.1875 * r),
        "a risen Giant drew a pupil"
    );
    assert!(
        has(&live, IVORY) && has_pupil(&live, [AT.x + 0.2 * r, AT.y - 2.4075 * r], 0.1875 * r),
        "a living Giant lost its eye"
    );
}

#[test]
fn a_skeleton_keeps_its_socket_and_pinprick() {
    let f = fills(&draw_moved(0, AT, 26.0, Step::Left, raised()));
    assert!(has(&f, SOCKET), "a skeleton drew no socket");
    assert!(has(&f, NECRO_EYE), "a skeleton drew no pinprick");
}

#[test]
fn every_undead_unit_uses_the_zombie_brush_so_no_beast_face_is_reachable() {
    // The sim's raise builds a Zombie def for every corpse (`sim/necromancer_raise.rs:107`), so
    // no scene publishes an undead unit drawn by a beast's own face. The bundle keeps animal
    // bodies on the raise (`He(..., !0)`, `c3e6031.pretty.js:5741`), which is the real parity
    // defect. This test states what our scenes actually prove, not the old false premise.
    let zombie = crate::sim::defs::index_of("Zombie") as u32;
    let mut undead = 0usize;
    for (name, _) in crate::demo::SnapState::valid_names() {
        let s = crate::demo::snap_state_from_str(name).unwrap_or_else(|| panic!("no scene {name}"));
        let Some(b) = s.battle.as_ref() else { continue };
        let mut snap = crate::sim::snapshot::Snapshot::default();
        snap.rebuild(&b.world);
        for (u, m) in snap.units.iter().zip(snap.motion.iter()) {
            if !m.undead {
                continue;
            }
            undead += 1;
            assert_eq!(
                u.brush.0, zombie,
                "{name}: undead unit carries brush {}, not the Zombie brush",
                u.brush.0
            );
        }
    }
    assert!(undead > 0, "no scene published an undead unit to check");
}
