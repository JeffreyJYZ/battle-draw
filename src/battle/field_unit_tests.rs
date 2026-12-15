//! What the field paints for a unit: its own size, its own colour, its own pose.
//!
//! Every assertion reads the built `Shape` back, so it holds the drawn geometry rather than the
//! snapshot that fed it. A unit's colour and size are the two things this wave changed, and a
//! wounded unit's size is the regression it removes, so each has its own test.

use super::field_fixture::{
    H, all_points, bbox, close, drawn_width, fills, ink_bbox, order, render, same_rgb, snap, unit,
};
use crate::battle::field::shape;
use crate::sim::pose;
use crate::ui::theme as t;

#[test]
fn two_radii_draw_at_two_sizes() {
    let small = render(&snap(vec![unit(0, 300.0, 6.0)]));
    let big = render(&snap(vec![unit(0, 300.0, 19.0)]));
    let (ws, wb) = (drawn_width(&small), drawn_width(&big));
    // The quad is `6 * radius` across (`UNIT_EXTENT` is ±3 radii) and the ink fills most of
    // it: a giant must read as several times a soldier, which one fixed 16 px blob could never do.
    assert!(wb > ws * 2.5, "giant {wb:.1} px vs soldier {ws:.1} px");
    // The drawn size tracks the quad, not a constant: doubling the radius doubles the ink.
    let dbl = render(&snap(vec![unit(0, 300.0, 12.0)]));
    let wd = drawn_width(&dbl);
    assert!(
        close(wd, ws * 2.0),
        "12 px radius drew {wd:.1}, want {:.1}",
        ws * 2.0
    );
}

#[test]
fn a_soldier_reads_at_the_reference_proportion_of_the_canvas() {
    // The reference unit's ink is ~28 px tall in a 786 px window (`05-battle-drawing.png`,
    // the single soldier blob), about 3.6% of the canvas. At radius 8.63 a soldier's ink is
    // 2.54 body radii, so it must land in the same band, never as a speck.
    let r = 8.63;
    let sh = render(&snap(vec![unit(0, 300.0, r)]));
    let (_, _, _, h) = ink_bbox(&sh);
    let ratio = h / H;
    assert!(
        (0.02..0.05).contains(&ratio),
        "a soldier is {h:.1} px tall = {ratio:.3} of the canvas"
    );
    // It is drawn at its real body height: over half its 4-radii quad and under it.
    assert!(
        h > 2.0 * r && h < 4.0 * r,
        "soldier ink {h:.1} px for r={r}"
    );
}

#[test]
fn a_wounded_unit_keeps_its_size() {
    let mut hurt = unit(0, 300.0, 8.63);
    hurt.hp_ratio = 0.05;
    let mut whole = unit(0, 300.0, 8.63);
    whole.hp_ratio = 1.0;
    // Two separate fields, so each render holds exactly one unit fill.
    let wasted = render(&snap(vec![hurt]));
    let fresh = render(&snap(vec![whole]));
    assert!(
        close(drawn_width(&wasted), drawn_width(&fresh)),
        "a dying unit shrank: {:.2} px against {:.2}",
        drawn_width(&wasted),
        drawn_width(&fresh)
    );
}

#[test]
fn colour_comes_from_the_unit_not_the_team() {
    // Two brushes on the same team: their palettes must differ, which a team tint cannot do.
    let red = render(&snap(vec![unit(0, 300.0, 8.63)]));
    let purple = render(&snap(vec![unit(5, 300.0, 8.63)]));
    let c0 = colours(&red);
    let c1 = colours(&purple);
    assert!(!c0.is_empty() && !c1.is_empty(), "a brush drew no fill");
    assert_ne!(c0, c1, "two brushes drew the same colours");
    // And each carries its brush's own `look.color`, not `t::TEAM_RED`.
    let want = crate::data::BRUSHES[0].color;
    let has =
        |cs: &[rune::Color], w: (f32, f32, f32)| cs.iter().any(|c| same_rgb((c.r, c.g, c.b), w));
    assert!(
        has(&c0, want),
        "the soldier drew no fill in its own {want:?}, only {c0:?}"
    );
    assert!(
        !has(&c0, t::TEAM_RED),
        "a soldier fill took the team colour"
    );
}

/// Every fill's colour, deduplicated within the tests' own colour tolerance.
fn colours(sh: &rune::Shape) -> Vec<rune::Color> {
    let mut out: Vec<rune::Color> = Vec::new();
    for (c, _) in fills(sh) {
        if !out
            .iter()
            .any(|o| same_rgb((o.r, o.g, o.b), (c.r, c.g, c.b)))
        {
            out.push(c);
        }
    }
    out
}

#[test]
fn every_pose_reaches_the_renderer() {
    // Each pose id must change the drawn geometry for a brush that has that branch, and the
    // walk/rest pair must still draw a body: a pose that drew nothing would read as a lost unit.
    let cases: [(u8, u8, u32); 4] = [
        (pose::POSE_JAW_OPEN, 0, 16),
        (pose::POSE_JAW_SHUT, 0, 16),
        (pose::POSE_AGAPE, 0, 14),
        (pose::POSE_PRONE, 0, 2),
    ];
    for (id, variant, brush) in cases {
        let mut u = unit(brush, 300.0, 8.63);
        u.pose = id;
        u.pose_variant = variant;
        let pts = all_points(&render(&snap(vec![u])));
        assert!(!pts.is_empty(), "pose {id} drew nothing");
    }
    // A jaw shut cuts a different shape from a jaw open, so the pose really reaches the ink.
    let mut open = unit(16, 300.0, 8.63);
    open.pose = pose::POSE_JAW_OPEN;
    let mut shut = unit(16, 300.0, 8.63);
    shut.pose = pose::POSE_JAW_SHUT;
    assert_ne!(
        all_points(&render(&snap(vec![open]))),
        all_points(&render(&snap(vec![shut]))),
        "jaw open and jaw shut drew the same points"
    );
    // The walk id draws a body like any other, and it steps: its two phases differ.
    let mut walking = unit(0, 300.0, 8.63);
    walking.pose = pose::POSE_WALK;
    assert!(!all_points(&render(&snap(vec![walking.clone()]))).is_empty());
    walking.phase = 0.0;
    let first = all_points(&render(&snap(vec![walking.clone()])));
    walking.phase = std::f32::consts::PI;
    let second = all_points(&render(&snap(vec![walking])));
    assert_ne!(first, second, "a walking unit did not step");
}

#[test]
fn each_pose_changes_its_own_brush_but_not_another() {
    // A pose a brush has no branch for falls back to its resting silhouette, so an unrelated
    // brush must not gain or lose ink from it.
    let mut plain = unit(0, 300.0, 8.63);
    let flat = all_points(&render(&snap(vec![plain.clone()])));
    plain.pose = pose::POSE_HANG;
    let hung = all_points(&render(&snap(vec![plain])));
    assert_eq!(flat, hung, "a soldier took an ape's hang silhouette");
    // The ape's own hang really differs from its rest.
    let mut ape = unit(11, 300.0, 12.0);
    let rest = all_points(&render(&snap(vec![ape.clone()])));
    ape.pose = pose::POSE_HANG;
    let hanging = all_points(&render(&snap(vec![ape])));
    assert_ne!(rest, hanging, "the ape's hang is its rest");
}

#[test]
fn both_giant_pose_channels_reach_the_paint_pass() {
    // The field copies `SnapMotion` into `visuals::Motion`; a row the paint pass never read
    // would draw the same ink for every wind-up and attack value.
    let mut s = snap(vec![unit(19, 300.0, 19.0), unit(0, 700.0, 8.63)]);
    s.motion = vec![
        crate::sim::snapshot::SnapMotion {
            giant_tree: 1,
            ..crate::sim::snapshot::SnapMotion::default()
        },
        crate::sim::snapshot::SnapMotion::default(),
    ];
    let rest = all_points(&render(&s));
    let mut raised = s.clone();
    raised.motion[0].giant_windup = 1.0;
    assert_ne!(
        rest,
        all_points(&render(&raised)),
        "the wind-up row never reached the club"
    );
    let mut smashed = s.clone();
    smashed.motion[0].giant_attack = 0.85;
    assert_ne!(
        rest,
        all_points(&render(&smashed)),
        "the attack row never reached the club"
    );
    // The neighbouring Soldier's row stays zero, so no channel leaks along the index.
    assert_eq!(smashed.motion[1].giant_attack, 0.0);
    assert_eq!(smashed.motion[1].giant_windup, 0.0);
}

#[test]
fn depth_order_is_still_by_y() {
    let mut back = unit(0, 300.0, 8.63);
    back.pos.y = 200.0;
    let mut front = unit(0, 300.0, 8.63);
    front.pos.y = 500.0;
    let s = snap(vec![front, back]);
    // The sort puts the higher unit first, so the lower body is painted last and covers it.
    let sorted = order(&s);
    assert_eq!(sorted, vec![1, 0], "order is not back to front");
    let f = fills(&shape(&s, &sorted, 1280.0, 720.0));
    // Two units drawn in parts: the back unit's fills all come before the front unit's, so the
    // first fill of each unit is the one whose y order proves the depth sort.
    let split = f.len() / 2;
    let back_top = bbox(&f[0].1).2;
    let front_top = bbox(&f[split].1).2;
    assert!(
        front_top > back_top,
        "the front unit was painted behind the back one"
    );
}

#[test]
fn the_terrain_pass_paints_under_the_units() {
    // Terrain is painted first, so every terrain fill comes before every unit fill.
    let s = crate::sim::snapshot::Snapshot {
        units: vec![unit(0, 300.0, 8.63)],
        terrains: vec![crate::sim::snapshot::SnapTerrain {
            kind: 0,
            pos: crate::types::Vec2 { x: 900.0, y: 150.0 },
            radius: 14.0,
            ..crate::sim::snapshot::SnapTerrain::default()
        }],
        ..crate::sim::snapshot::Snapshot::default()
    };
    let sh = render(&s);
    let f = fills(&sh);
    assert!(f.len() > 1, "the unit and the wall both drew");
    // The wall sits at y 150 and the unit at y 400, so the wall's fills all come first: a unit is
    // several fills now, so the count is not the invariant, the order is.
    let low = f.iter().filter(|(_, p)| bbox(p).2 < 260.0).count();
    assert!(low >= 1, "the wall drew nothing above the unit");
    let first_unit = f
        .iter()
        .position(|(_, p)| bbox(p).2 >= 260.0)
        .expect("a unit fill");
    assert!(
        first_unit >= low,
        "a unit fill was painted under the terrain"
    );
}
