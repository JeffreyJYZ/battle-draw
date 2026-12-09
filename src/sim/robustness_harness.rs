//! The robustness harness: a seeded drawing generator and the after-tick
//! invariants, split from [`super::robustness_tests`] for the file cap.

use crate::sim::battle::Battle;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::terrain;
use crate::types::{Drawing, Stroke, Vec2};

pub const W: f32 = 1280.0;
pub const DT: f32 = 1.0 / 60.0;

/// SplitMix64, the sim's own generator shape, re-seeded per case.
pub struct Rush(pub u64);

impl Rush {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11b9);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / 16_777_216.0
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

pub const TERRAIN_BRUSHES: [u32; 7] = [22, 23, 24, 25, 26, 27, 28];

fn unit_brushes() -> Vec<u32> {
    let all = 0..UNIT_DEFS.len() as u32;
    all.filter(|b| terrain::kind_for_brush(*b).is_none())
        .collect()
}

fn at(r: &mut Rush, reach: f32) -> Vec2 {
    Vec2 {
        x: r.range(-reach, W + reach),
        y: r.range(-reach, 720.0 + reach),
    }
}

/// One stroke, degenerate in its own seeded way: empty, a dot, zero length,
/// duplicated points, far off canvas, or a short wander.
fn stroke(r: &mut Rush, brush: u32, reach: f32) -> Stroke {
    let width = r.range(3.0, 28.0);
    let points = match r.below(8) {
        0 => Vec::new(),
        1 => vec![at(r, reach)],
        2 => {
            let p = at(r, reach);
            vec![p, p]
        }
        3 => vec![at(r, reach), at(r, reach), at(r, reach), at(r, reach)],
        4 => (0..2 + r.below(5)).map(|_| at(r, reach * 4.0)).collect(),
        5 => {
            let p = at(r, reach);
            vec![p; 2 + r.below(5) as usize]
        }
        6 => vec![Vec2 { x: -0.0, y: -0.0 }, Vec2 { x: 0.0, y: 0.0 }],
        _ => vec![at(r, reach), at(r, reach)],
    };
    Stroke {
        points,
        width,
        brush,
    }
}

pub fn drawing(r: &mut Rush, strokes: usize, reach: f32, terrain_share: u64) -> Drawing {
    let units = unit_brushes();
    let mut out = Vec::with_capacity(strokes);
    for _ in 0..strokes {
        let brush = if r.below(100) < terrain_share {
            r.pick(&TERRAIN_BRUSHES)
        } else {
            r.pick(&units)
        };
        out.push(stroke(r, brush, reach));
    }
    Drawing { strokes: out }
}

/// Every after-tick invariant: finite bodies, no dangling index, no wrapped
/// colony count, no cohort with more living members than it ever enrolled.
pub fn check(b: &Battle, tag: &str) {
    let w = &b.world;
    let n = w.units.len();
    for (i, u) in w.units.iter().enumerate() {
        let what = format!("{tag}: unit {i} {}", UNIT_DEFS[u.def].name);
        let finite = u.pos.x.is_finite()
            && u.pos.y.is_finite()
            && u.vel.x.is_finite()
            && u.vel.y.is_finite();
        assert!(finite, "{what} pos/vel {:?} {:?}", u.pos, u.vel);
        assert!(u.z.is_finite() && u.vz.is_finite(), "{what} z/vz");
        let steady = u.facing.is_finite() && u.hp.is_finite() && u.morale.is_finite();
        assert!(steady, "{what} facing/hp/morale");
        assert!(u.stun.is_finite(), "{what} stun {}", u.stun);
        // Infection is +INFINITY by design while it never expires, never NaN.
        assert!(
            u.infection >= 0.0 && !u.infection.is_nan(),
            "{what} infection {}",
            u.infection
        );
        assert!(
            u.pos.x.abs() < 1e6 && u.pos.y.abs() < 1e6,
            "{what} drifted to {:?}",
            u.pos
        );
        for t in [u.target, u.react_target, u.haul, u.giant.held]
            .into_iter()
            .flatten()
        {
            assert!(t < n, "{what} dangling index {t}");
        }
        assert!(
            (-1..=b.colonies.len() as i32).contains(&u.colony),
            "{what} colony slot {}",
            u.colony
        );
    }
    for (i, c) in b.colonies.iter().enumerate() {
        assert!(
            c.hill_unit.is_none_or(|h| h < n),
            "colony {i} hill {:?}",
            c.hill_unit
        );
        assert!(
            c.workers < 1_000_000 && c.soldiers < 1_000_000 && c.eggs < 1_000_000,
            "colony {i} counts wrapped: {} {} {}",
            c.workers,
            c.soldiers,
            c.eggs
        );
    }
    for (i, c) in w.cohorts.iter().enumerate() {
        assert!(
            c.size <= c.joined,
            "cohort {i} size {} > joined {}",
            c.size,
            c.joined
        );
    }
    for (i, p) in w.projectiles.iter().enumerate() {
        assert!(
            p.pos.x.is_finite()
                && p.pos.y.is_finite()
                && p.vel.x.is_finite()
                && p.vel.y.is_finite()
                && p.life.is_finite(),
            "projectile {i} not finite: {p:?}"
        );
        assert!(
            p.owner < 0 || (p.owner as usize) < n,
            "projectile {i} owner"
        );
    }
}

pub fn run(b: &mut Battle, ticks: usize, tag: &str) {
    b.started = true;
    for t in 0..ticks {
        b.tick(DT);
        check(b, &format!("{tag} tick {t}"));
        if b.done {
            break;
        }
    }
}

/// A byte-exact view of everything that must replay: bodies, shots, samples,
/// cohorts, colonies, the clock and the rng's own state.
pub fn digest(b: &Battle) -> String {
    let w = &b.world;
    let mut s = format!(
        "{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n{:?}\n",
        w.units, w.projectiles, w.samples, w.cohorts, b.colonies, w.rng
    );
    s.push_str(&format!(
        "{} {} {:?} {:?} {:?} {:?} {:?}",
        w.tick,
        w.time.to_bits(),
        b.duration.to_bits(),
        b.done,
        b.winner,
        b.over_since.map(f32::to_bits),
        b.fielded
    ));
    s
}
