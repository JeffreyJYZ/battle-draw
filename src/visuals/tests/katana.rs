//! The Ninja's katana at unit scale: a guard that reads across the blade, a blade that holds its
//! reference width past the body edge, and a sword joined to the body it is held by.
//! `beanWeapon` shape 46 in `tools/geom/shapes.ts` gives a 0.075-radii blade, a (0.06,0.2) guard
//! ellipse and a twice-painted grip. The inner grip stripe rides the guard layer because the Ninja
//! is at `MAX_LAYERS`; the guard keeps the reference across radii (`2026-12-15-katana-guard.md`).

use crate::visuals::tests::data::{Row, RowLayer, in_drawn, rows};
use crate::visuals::*;

fn row() -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == "Ninja")
        .expect("the Ninja row")
}

fn layer<'a>(row: &'a Row, tag: &str) -> &'a RowLayer {
    row.layers
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("Ninja has no {tag} layer"))
}

/// Unit scale: bean radius 8.63 px (Soldier, `INK_RADIUS`) and `INKW` 0.8 there (ink.ts).
const RADIUS: f32 = 8.63;
const INKW: f32 = 0.8;
/// Blade-perpendicular scan direction and guard ellipse centre, from shapes.ts.
const BLADE_PERP: [f32; 2] = [0.6483, 0.7604];
const GUARD_C: [f32; 2] = [0.5732, -0.9132];

/// Painted width of `tag` across the blade at `centre`, in radii: the marched loop's width, sampled every 0.004 radii.
fn loop_width(tag_layer: &RowLayer, centre: [f32; 2]) -> f32 {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    let mut t = -0.6f32;
    while t <= 0.6 {
        let p = [centre[0] + BLADE_PERP[0] * t, centre[1] + BLADE_PERP[1] * t];
        if in_drawn(&tag_layer.loops, p) {
            lo = lo.min(t);
            hi = hi.max(t);
        }
        t += 0.004;
    }
    if hi < lo { 0.0 } else { hi - lo }
}

/// Painted width in px: loop fill plus the ink rim's outer half each side, its stroke centred (`layers_budget`).
fn painted_px(l: &RowLayer, centre: [f32; 2]) -> f32 {
    (loop_width(l, centre) + l.ink * INKW) * RADIUS
}

#[test]
fn the_guard_sticks_out_across_the_blade_by_a_stated_margin() {
    let ninja = row();
    let guard = layer(&ninja, "katana.guard");
    let blade = layer(&ninja, "katana.blade");
    // A point on the blade just past the guard, and the guard's own centre.
    let at_blade = [0.75, -1.0657];
    let guard_px = painted_px(guard, GUARD_C);
    let blade_px = painted_px(blade, at_blade);
    assert!(
        guard_px >= 3.5,
        "guard painted {guard_px:.2} px across at unit scale, under the stated 3.5 px"
    );
    assert!(
        guard_px >= blade_px + 1.5,
        "guard {guard_px:.2} px is not at least 1.5 px wider than the blade's {blade_px:.2} px"
    );
}

#[test]
fn the_blade_holds_a_stated_width_at_unit_scale_past_the_body() {
    let ninja = row();
    let blade = layer(&ninja, "katana.blade");
    // Past the body ellipse: the old taper measured 0.47 px of loop at the second point.
    for centre in [[1.441, -1.655], [1.6, -1.79]] {
        let loop_px = loop_width(blade, centre) * RADIUS;
        assert!(
            loop_px >= 1.15,
            "blade loop {loop_px:.2} px at {centre:?}, under the stated 1.15 px \
             (the reference's constant 0.075 half-width is 1.29 px)"
        );
        let px = painted_px(blade, centre);
        assert!(
            px >= 1.45,
            "blade painted {px:.2} px at {centre:?}, under the stated 1.45 px"
        );
    }
}

#[test]
fn the_grip_is_the_reference_outer_paint_with_its_inner_stripe_in_the_guard() {
    let ninja = row();
    let grip = layer(&ninja, "katana.grip");
    assert!(
        (grip.mul - 0.6).abs() < 1e-6,
        "grip mul {} is not the reference outer paint's 0.6",
        grip.mul
    );
    // The stripe's midpoint lies in both the guard layer it rides in and the outer grip under it.
    let mid = [0.3354, -0.6917];
    assert!(
        in_drawn(&layer(&ninja, "katana.guard").loops, mid),
        "guard layer misses the inner grip stripe at {mid:?}"
    );
    assert!(
        in_drawn(&grip.loops, mid),
        "grip layer misses its own centreline at {mid:?}"
    );
}

#[test]
fn the_sword_is_held_4_connected_to_the_body() {
    let ninja = row();
    let tags = ["body", "katana.grip", "katana.guard", "katana.blade"];
    let layers: Vec<&RowLayer> = tags.iter().map(|t| layer(&ninja, t)).collect();
    const STEP: f32 = 0.02;
    const X0: f32 = -1.25;
    const Y0: f32 = -2.6;
    const NX: usize = 168;
    const NY: usize = 130;
    let cell = |p: [f32; 2]| -> usize {
        let i = ((p[0] - X0) / STEP) as i32;
        let j = ((p[1] - Y0) / STEP) as i32;
        assert!(
            (0..NX as i32).contains(&i) && (0..NY as i32).contains(&j),
            "{p:?} off grid"
        );
        j as usize * NX + i as usize
    };
    let mut ink = vec![false; NX * NY];
    for j in 0..NY {
        for i in 0..NX {
            let p = [X0 + (i as f32 + 0.5) * STEP, Y0 + (j as f32 + 0.5) * STEP];
            ink[j * NX + i] = layers.iter().any(|l| in_drawn(&l.loops, p));
        }
    }
    // Body centre to the blade's constant-width end, one 4-neighbour path through grip and guard.
    let start = cell([0.0, -1.345]);
    let tip = cell([1.7515, -1.9199]);
    assert!(
        ink[start] && ink[tip],
        "grid misses the body centre or the blade"
    );
    let mut seen = vec![false; NX * NY];
    let mut stack = vec![start];
    seen[start] = true;
    while let Some(c) = stack.pop() {
        if c == tip {
            return;
        }
        let (x, y) = ((c % NX) as i32, (c / NX) as i32);
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if (0..NX as i32).contains(&nx) && (0..NY as i32).contains(&ny) {
                let n = ny as usize * NX + nx as usize;
                if ink[n] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
    }
    panic!("the katana's ink is not 4-connected to the body's ink: the sword floats");
}

#[test]
fn the_katana_painted_widths_are_pinned() {
    let ninja = row();
    let guard = layer(&ninja, "katana.guard");
    let blade = layer(&ninja, "katana.blade");
    let at_blade = [1.441, -1.655];
    let painted_full = painted_px(blade, at_blade);
    let guard_px = painted_px(guard, GUARD_C);
    assert!(
        (painted_full - 1.864).abs() < 0.05,
        "painted full width {painted_full:.3} px, expected ~1.864"
    );
    assert!(
        (guard_px - 3.659).abs() < 0.05,
        "guard painted width {guard_px:.3} px, expected ~3.659"
    );
}
#[test]
fn the_katana_fits_the_layer_and_op_budgets() {
    let ninja = row();
    let ops: usize = ninja
        .layers
        .iter()
        .map(|l| 1 + if l.ink > 0.0 { l.loops.len() } else { 0 })
        .sum();
    assert!(
        ninja.layers.len() <= MAX_LAYERS,
        "Ninja draws {} layers, over {MAX_LAYERS}",
        ninja.layers.len()
    );
    assert!(
        ops <= MAX_OPS,
        "Ninja draws {ops} ops at rest, over {MAX_OPS}"
    );
}
