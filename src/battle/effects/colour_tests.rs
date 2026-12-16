//! Corpse colour: the dead unit's own `look.color`, shared by the body and the ghost.
//!
//! The reference stores `n.look.color` on the ghost record (`c3e6031.pretty.js:15788`) and
//! paints both the body and the ghost with it (`:27238`, `:27680`), so the team never reaches
//! a corpse: a red Soldier and a blue Soldier leave the same one.

use super::*;

/// The catalogue colour a brush's unit draws in, the reference's `look.color`.
fn brush_colour(brush: usize) -> (f32, f32, f32) {
    crate::data::BRUSHES[brush].color
}

/// Kill one unit of `brush` on `team` and hand back the corpse the effects emitted.
fn corpse(team: u8, brush: usize) -> Pop {
    let mut e = Effects::new();
    let mut w = crate::sim::world::World::new(1280.0, 720.0, 1);
    w.units.push(crate::sim::world::mk_unit(
        0,
        team,
        brush,
        crate::types::Vec2 { x: 300.0, y: 300.0 },
    ));
    let sounds = crate::audio::Events::new();
    e.update(&w, &sounds); // prime: the unit is alive, so its death is an edge
    w.units[0].alive = false;
    w.units[0].hp = 0.0;
    w.time += 1.0 / 60.0;
    e.update(&w, &sounds);
    *e.pops.iter().next().expect("a death left no corpse")
}

/// Paint one corpse `age` seconds after death and read every fill back, in paint order.
fn painted_at(pop: &Pop, age: f32) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    let mut e = Effects::new();
    e.pops.spawn(
        pop.x,
        pop.y,
        pop.facing,
        pop.scale,
        pop.color,
        pop.phase,
        pop.brush,
        pop.burning,
        pop.hatless,
    );
    e.pops.step(age);
    let mut sh = rune::Shape::new();
    super::draw::behind_units(&mut sh, &e);
    let mut out = Vec::new();
    for op in &sh.ops {
        if let rune::shape::Op::FillCompound {
            contours, color, ..
        } = op
        {
            out.push((*color, contours.iter().flatten().copied().collect()));
        }
    }
    out
}

fn same_rgb(c: rune::Color, t: (f32, f32, f32)) -> bool {
    (c.r - t.0).abs() < 1e-6 && (c.g - t.1).abs() < 1e-6 && (c.b - t.2).abs() < 1e-6
}

/// A corpse carries the dead unit's own colour, never its team's: the two teams' corpses of
/// one brush are identical, tint and painted geometry alike.
#[test]
fn a_corpse_takes_its_units_colour_not_its_team() {
    let red = corpse(0, 0);
    let blue = corpse(1, 0);
    assert_eq!(red.color, blue.color, "the team changed the corpse colour");
    assert_eq!(
        red.color,
        brush_colour(0),
        "the corpse lost its brush colour"
    );
    assert_ne!(red.color, crate::ui::theme::TEAM_RED);
    assert_ne!(red.color, crate::ui::theme::TEAM_BLUE);
    // The tint is looked up, not a constant: another brush leaves another colour.
    assert_ne!(
        corpse(0, 5).color,
        red.color,
        "every corpse took one colour"
    );
    assert_eq!(
        painted_at(&red, 0.0),
        painted_at(&blue, 0.0),
        "the two teams painted differently"
    );
}

/// A ghost's tint is its body's: the sheet's fill is `mix(vec3(0.97,0.98,1.0), v_color.rgb,
/// 0.28)` (`c3e6031.pretty.js:22209`) over the same `v_color` the body drew in.
#[test]
fn a_ghosts_tint_is_its_bodys() {
    let pop = corpse(0, 0);
    // 0.6 s: the body is still drawn (to 1.1 s) and the ghost has risen (from 0.35 s).
    let fills: Vec<rune::Color> = painted_at(&pop, 0.6).into_iter().map(|(c, _)| c).collect();
    let body = fills
        .iter()
        .find(|c| c.a > 0.9 && same_rgb(**c, pop.color))
        .expect("no body fill");
    let white = (0.97, 0.98, 1.0);
    let mix = |c: f32, w: f32| w + (c - w) * 0.28;
    let ghost = (
        mix(body.r, white.0),
        mix(body.g, white.1),
        mix(body.b, white.2),
    );
    assert!(
        fills.iter().any(|c| c.a > 0.5 && same_rgb(*c, ghost)),
        "the ghost did not take the body's tint: {fills:?}"
    );
}
