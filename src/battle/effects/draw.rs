//! Painting the effect pools into the field's [`Shape`], and the hit-flash maths.
//!
//! Flash lifts a fill toward white by `clamp(flash * 1.6, 0, 1)` and only where the fill's
//! luminance clears `0.28`, exactly as the reference shader does (`c3e6031.pretty.js:22213`).
//!
//! A death paints twice: its **body** for `1.1 s` (`:27206`, `:27634-27636`) and its **ghost**
//! from `0.35 s`, which is where the bundle hands one over to the other (`:27212-27221`). The
//! body's window is the handoff point, not the ghost's: the ghost runs to `1.55 s`.

use super::body;
use super::{Effects, Puff, blasts, ghost, headgear, puffs};
use crate::types::BrushId;
use crate::visuals;
use rune::{Color, Shape};

/// Extracted: the shader's white mix is `clamp(v_extra * 1.6, 0, 1)` (`:22213`).
pub fn flash_mix(flash: f32) -> f32 {
    (flash * 1.6).clamp(0.0, 1.0)
}

/// Extracted: only fills brighter than this flash, so outlines and helmets keep their
/// silhouette (`smoothstep(0.1, 0.28, lum)`, `:22213`).
pub fn flash_allows(lum: f32) -> bool {
    lum >= 0.28
}

fn lum((r, g, b): (f32, f32, f32)) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}

/// A tint lifted toward white by a unit's hit flash.
pub fn flashed_tint(tint: (f32, f32, f32), flash: f32) -> (f32, f32, f32) {
    let f = flash_mix(flash);
    if f <= 0.0 || !flash_allows(lum(tint)) {
        return tint;
    }
    let up = |c: f32| c + (1.0 - c) * f;
    (up(tint.0), up(tint.1), up(tint.2))
}

/// A death's body fade at `age`/`ttl`.
///
/// Extracted: the body holds full until `0.75 s` and fades over the next `0.35 s`
/// (`:27634-27636`: `1 - max(0, (h - 0.75) / 0.35)`). It does not grow: the bundle draws the
/// corpse at its own size and only its alpha falls, so the scale is constant.
#[cfg_attr(not(test), allow(dead_code))]
pub fn pop_shape(age: f32, _ttl: f32) -> (f32, f32) {
    // The timing helper tests a fresh, uneaten body, so its meat fraction is 1.
    (1.0, body::fade(age, 1.0))
}

/// Paint puffs, death bodies and death ghosts onto the field, over the terrain and under the
/// living.
pub fn behind_units(sh: &mut Shape, e: &Effects) {
    super::hats::before(sh, e);
    super::peels::draw(sh, e);
    puff_quads(sh, e);
    for pop in e.pops.iter() {
        paint_death(sh, pop, e.now);
    }
}

/// Paint what the reference draws after its units: the Shockwave ring of every kind-3 blast.
/// The bundle writes its units first and the blasts after them (`:25488` then `:25494`).
pub fn in_front(sh: &mut Shape, e: &Effects) {
    blast_rings(sh, e);
    super::hats::after(sh, e);
}

/// Every kind-3 blast still inside its life, as the reference's Shockwave ring
/// (`c3e6031.pretty.js:27863-27888`): the ring is a fixed pool read newest-first, and a ring
/// older than [`blasts::SHOCK_LIFE`] is simply skipped.
fn blast_rings(sh: &mut Shape, e: &Effects) {
    let written = e.rings.written();
    let from = written.saturating_sub(crate::sim::blast_ring::CAPACITY as u64);
    for seq in from..written {
        let Some(b) = e.rings.get(seq) else {
            continue;
        };
        blasts::draw(sh, b.x, b.y, b.radius, e.now - b.time);
    }
}

/// Every puff as its kind's sub-quads, each drawn with the `Smoke` sprite (`:25013`).
fn puff_quads(sh: &mut Shape, e: &Effects) {
    let mut quads = [puffs::Quad::default(); puffs::TRAIL_MAX];
    for p in e.particles.iter() {
        let (r, g, b, a0) = p.kind.rgba();
        let n = match p.kind {
            Puff::Dust => puffs::dust(
                p.x,
                p.y,
                p.size,
                p.age,
                p.seed,
                &mut quads[..puffs::DUST_QUADS],
            ),
            Puff::Splash | Puff::Steam | Puff::Spark => puffs::spray(
                p.x,
                p.y,
                p.angle,
                p.size,
                p.age,
                p.ttl,
                p.seed,
                &mut quads[..puffs::SPRAY_QUADS],
            ),
            Puff::Trail => puffs::trail(p.x, p.y, p.angle, p.size, p.age, &mut quads),
            Puff::Smoke => puffs::smoke_quads(
                p.x,
                p.y,
                p.angle,
                p.size,
                p.age,
                p.seed,
                &mut quads[..puffs::SMOKE_QUADS],
            ),
        };
        for q in &quads[..n] {
            let a = a0 * q.alpha;
            if a <= 0.0 || q.size <= 0.0 {
                continue;
            }
            // The sprite fills its quad: `v_local` runs `-1..1` either way (`:25013`). Its
            // contour is the lobe shape, and its `phase` is what turns the five lobes.
            smoke(sh, q.x, q.y, q.size, q.phase, Color { r, g, b, a });
        }
    }
}

/// One puff: the `Smoke` sprite as a lobed contour at the quad's own phase (`:25013`).
///
/// The points go into a fixed array and one `polygon` call, so the path is a single exact-size
/// allocation. Building it point by point grew the same buffer seven times per quad.
fn smoke(sh: &mut Shape, x: f32, y: f32, size: f32, phase: f32, c: Color) {
    let mut pts = [[0.0f32; 2]; PUFF_STEPS];
    for (i, p) in pts.iter_mut().enumerate() {
        let ang = std::f32::consts::TAU * i as f32 / PUFF_STEPS as f32;
        let r = puffs::smoke_radius(ang, phase);
        *p = [x + r * ang.cos() * size, y + r * ang.sin() * size];
    }
    let path = rune::shape::Path::new().polygon(pts);
    *sh = std::mem::take(sh).fill_path_with(&path, rune::shape::FillRule::NonZero, c);
}

/// How finely a puff's sprite is sampled round its five lobes.
const PUFF_STEPS: usize = 40;

/// One death: its body, then its ghost, in the bundle's order (`:27212-27221`).
fn paint_death(sh: &mut Shape, pop: &crate::battle::effects::Pop, now: f32) {
    // The unit's own colour, never its team's: the reference stores `n.look.color` on the ghost
    // (`:15788`) and paints both the body and the ghost with it (`:27238`, `:27680`).
    let tint = pop.color;
    let facing = if pop.facing.cos() >= 0.0 { 1.0 } else { -1.0 };
    let radius = pop.scale / 6.0;
    // The body: the brush's own silhouette for its `1.1 s` window (`:27206`).
    if let Some(b) = body::pose(pop.age, pop.x, pop.y, radius, pop.facing, pop.brush) {
        let loops = visuals::silhouette(BrushId(pop.brush));
        body::draw(sh, &b, loops, facing, tint, body::fade(pop.age, pop.meat));
    }
    // The ghost from `0.35 s`, carrying the hat and the hatless bit (`:27220-27226`). The
    // bundle's Snake check at `:27212` gates only `writeBody`, not this ghost sprite.
    if !ghost::is_ghostable(pop.brush) {
        return;
    }
    // Either death alight or a blast knock-off strips a hat (`:11070`, `:11290`).
    let kind = headgear::kind_of(pop.brush, if pop.burning { 1.0 } else { 0.0 }, pop.hatless);
    if let Some(p) = ghost::pose(pop.age, pop.x, pop.y, radius, pop.phase, kind) {
        ghost::draw(sh, &p, tint, facing, now, 1.0);
    }
}
