//! Deterministic proof that a flame's hit reach is `radius + j`
//! (`c3:3642-3643`) and that the bundle's `+5` bounds only the grid-cell
//! window `T` (`c3:3613`, `:3619-3626`). Expected values here are local
//! constants, not production ones, so these tests compile and go red when
//! the padded hit reach is restored.

use super::step;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::projectile::Projectile;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

/// `c3:3613`: `T = w.h + j + 5` is used only at `:3619-3626` to pick cells.
const BUNDLE_GRID_WINDOW_PAD: f32 = 5.0;
/// How far the fixture body sits inside or outside `radius + j`.
const BAND: f32 = 2.0;
const ORIGINAL_DAMAGE: f32 = 2.0;
const DT: f32 = 0.2;
/// Shot travels `100 + 800 * (1 - 2.5*DT) * DT`.
const SWEEP_END_X: f32 = 180.0;
const EPS: f32 = 1.0e-6;

fn shot() -> Projectile {
    Projectile {
        pos: Vec2 { x: 100.0, y: 100.0 },
        vel: Vec2 { x: 800.0, y: 0.0 },
        damage: ORIGINAL_DAMAGE,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: -1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

/// One Ant whose near edge sits `gap` px outside the sweep endpoint. With a
/// fresh flame `j = 0`, so `gap` is the signed distance to `c3:3642`'s reach.
fn field_with_gap(gap: f32) -> World {
    let mut w = World::new(800.0, 600.0, 3);
    let radius = UNIT_DEFS[index_of("Ant")].radius;
    w.units.push(mk_unit(
        0,
        1,
        index_of("Ant"),
        Vec2 {
            x: SWEEP_END_X + radius + gap,
            y: 100.0,
        },
    ));
    w.projectiles.push(shot());
    w
}

/// `c3:3642`: `M = radius + j`. A body 2 px inside that reach still burns.
#[test]
fn body_inside_bundle_hit_reach_is_hit() {
    let mut w = field_with_gap(-BAND);
    let hp = w.units[0].hp;
    step(&mut w, 0, DT);
    let loss = hp - w.units[0].hp;
    assert!(
        (loss - ORIGINAL_DAMAGE).abs() < EPS,
        "in-reach body lost {loss}, expected {ORIGINAL_DAMAGE}"
    );
    assert_eq!(w.stats.hits, 1, "in-reach body was not counted as a hit");
}

/// `c3:3613`'s `+5` is a grid window, not hit reach. This body sits 2 px
/// outside `radius + j`, inside the band the port used to ignite.
#[test]
fn body_in_former_five_px_pad_is_not_hit() {
    const {
        assert!(
            BAND < BUNDLE_GRID_WINDOW_PAD,
            "fixture must lie inside the old padded band"
        )
    };
    let mut w = field_with_gap(BAND);
    let hp = w.units[0].hp;
    step(&mut w, 0, DT);
    assert_eq!(w.units[0].hp, hp, "body in the padded band was hit");
    assert_eq!(w.stats.hits, 0, "padded-band miss counted as a hit");
    assert_eq!(
        w.projectiles[0].damage, ORIGINAL_DAMAGE,
        "padded-band miss spent the flame's damage"
    );
}
