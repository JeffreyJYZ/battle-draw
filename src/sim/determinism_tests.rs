//! The golden trajectory: one fixed drawing and seed, stepped a fixed number of
//! ticks, hashed into one digest that must be identical on every platform.
//!
//! `deterministic_replay` in `robustness_tests` compares two runs inside one
//! process, so it proves the simulation is reproducible but cannot see a
//! platform drift at all: both runs call the same libm. A battle amplifies a
//! one-ulp difference in an aim angle into a different fight, so the check that
//! matters is against a recorded digest from another machine.
//!
//! Re-record with `cargo test --lib golden_trajectory -- --nocapture` and paste
//! the printed digest, but only when the change to the simulation is intended.
//! A digest that moves on its own is the drift this test exists to catch.

use super::battle::Battle;
use super::defs::{UNIT_DEFS, index_of};
use crate::types::{Drawing, Stroke, Vec2};

const DT: f32 = 1.0 / 60.0;
const TICKS: usize = 1200;
const SEED: u64 = 0x5eed;

/// Recorded on macOS aarch64 on 2026-12-13, after projectile spawn moved from
/// the shooter's feet to its drawn muzzle (`attack_fire::muzzle_offset`): the
/// same velocities now travel on parallel paths offset to weapon height, so
/// positions and health diverge from the 2026-12-11 recording, which followed
/// the flee goal moving onto the `zt` threat vector (`ai::threat`, `It`'s
/// `burn` branch). Linux CI must print this same line.
///
/// Re-recorded 2026-12-16 for the AI sight/reaction/hunt/reach/standoff fix:
/// the alert sight radius now covers `Advance` and full climb, reaction delays
/// are jittered per unit at spawn, ranged reach dropped both radii with a
/// `1.1*range+6` disengage, and `F()` stops ranged bodies inside `range` while
/// only the Sniper backs off inside `minDistance`. The digest is the whole
/// trajectory, so every earlier assertion still holds; nothing was relaxed.
///
/// Re-recorded 2026-12-16 for the colony/flock/wetAt/alarm-foe fix: separation
/// now reaches `personalSpace*(own+neighbour radius)` and feels other cohorts,
/// alignment subtracts the post-separation goal, water armour follows `wetAt`,
/// the alarm pours past `LIVE_CAP`, and an ant hit near its hill records the foe.
/// Same drawing, seed and 1200 ticks; the 40-unit drawing contains no colony,
/// so the colony terms move only through the shared flock and wet paths.
///
/// Re-recorded 2026-12-16 for the motion / split / mode-gate / toss / clock /
/// mine / evade-pad fix: holonomic accel no longer divides by `sqrt(mass)`,
/// vehicles turn with speed falloff, strokes split by start x, normal rounds
/// never declare a winner (`done=false` here), toss landing damps to 0.35,
/// the clock clamps before the loop, mines arm a rising body and `D()` pads
/// queries by 46 px. Same drawing, seed, 1200 ticks; nothing relaxed.
///
/// Re-recorded 2026-12-16 for the stats/projectile/density/plague/morale fix:
/// Cheetah max speed 380 and Slime run speed 193.75 are now read as stats;
/// Flame rolls its speed and life per shot and uses the flammable-only damped
/// `ct` path; Arrow resolves at life end on the 5 px endpoint test; per-unit
/// density is read (the drawing's Giant and Boar are denser); plague carriers
/// spread at 0.15 with gated morale drain and a cough burst; the ranged
/// backline and Giant now have breakable morale blocks. The same drawing,
/// seed `0x5eed` and 1200 ticks hash to `9938c54156392850`; `done=false` and
/// `winner=None` still hold, and no assertion was relaxed.
///
/// Re-recorded 2026-12-16 with the hat knock-off and eye-shot blind arms: a
/// tossing blast now consumes one extra `rng.next()` for the hat roll
/// (`c3:11160-11163`) and emits `HatOff`, an eye-shot arrow sets `Unit::blind`,
/// and blind bodies use 55 px sight plus the targetless wander branch. The
/// drawing, seed and 1200 ticks are unchanged; the digest moves to
/// `e232232446232e70` with 40 units, `done=false` and `winner=None`. Every
/// earlier assertion still holds, nothing was relaxed.
///
/// Re-recorded 2026-12-17 for the swept bullet hit push and stun: a bullet hit
/// now shoves its victim along the shot by `damage * blocked / mass` and adds
/// `0.22 * blocked` stun at damage >= 50 (`c3:6389-6395`), so the same drawing
/// and seed hash to `fc1b6369baa50c3d`. Positions and health move through the
/// new push; the drawing, seed, 1200 ticks, 40 units, `done=false` and
/// `winner=None` are unchanged and no assertion was relaxed.
/// Re-recorded 2026-12-18 for the Dragon/Giant deflect: a blocked hit now
/// rolls `at` and ricochets, consuming one RNG draw and changing damage/pen/
/// velocity, so the same drawing and seed hash to `e01b76faf95b9ee6`. The
/// drawing, seed, 1200 ticks, 40 units, `done=false` and `winner=None` are
/// unchanged and no assertion was relaxed.
// Re-recorded 2026-12-22 on the uncommitted `fix/perfection-pass` tree, which
// combines two features, so this one digest cannot be attributed to either
// alone: the Roman formation relayout and force (`src/sim/formation.rs`,
// `sync_cohorts` in `world.rs`) and the draw-spawn stream split (one RNG per
// segment, seeded from its endpoints, in `spawn.rs`). Each has its own focused
// tests (`formation_tests.rs`, `spawn_prefix_tests.rs`, the spawn and canvas
// suites); this golden guards their interaction. The drawing, seed, 1200
// ticks, 40 units, done=false and winner=None are unchanged and no assertion
// was relaxed.
// Re-recorded again 2026-12-22 for the stroke-index spawn seed: each stroke's
// index in `Drawing.strokes` now joins its segment seed in `spawn.rs` (index 0
// unchanged), so strokes after the first draw a different stream. The digest
// moved to `148fa57c4e25376f`; drawing, seed, 1200 ticks, 40 units, done=false
// and winner=None are unchanged and no assertion was relaxed.
/// Re-recorded 2026-12-23 for the per-brush contact reaction: the bundle's
/// movement helper `m` now runs at the no-target branch of the brushes whose
/// brains call it (`contact_reaction`), so this drawing's Soldier, Archer and
/// Giant can follow a fresh contact or intel after their own `reactTime`. The
/// Boar's brain never calls `m`, so its movement is unchanged. The digest is
/// `4b4ea29397e8e066`; drawing, seed, 1200 ticks, 40 units, done=false and
/// winner=None are unchanged and no assertion was relaxed.
/// Re-recorded 2026-12-23 for the cohort phase split: one battle tick now runs
/// `groups.update`, then `strategy`, then `formation` before perception and the
/// unit loop (`c3e6031.pretty.js:6841-6843`), so the wheel and layout act on
/// this tick's positions and the brain's contact marks are consumed next tick.
/// The digest is `ee3634710035aa4f`; drawing, seed, 1200 ticks, 40 units,
/// done=false and winner=None are unchanged and no assertion was relaxed.
/// Re-recorded 2026-12-23 for the `m` false branch: each calling brush's
/// no-target branch now writes Idle plus its bundle wander/reload gate instead
/// of the centroid fallback; this drawing's Soldier, Archer and Giant changed
/// path and Giant's wander draws RNG. Digest `e6fa44fa82807eb9`; drawing, seed,
/// 1200 ticks, 40 units, done=false and winner=None unchanged, nothing relaxed.
/// Re-recorded 2026-12-23 for the brain-phase reload tick: a unit in the
/// reaction pause no longer counts its reload down (`c3e6031.pretty.js`
/// `:6178-6181` gates the brain that ticks it, `:12876-12878`), so this
/// drawing's reloading Soldier fires later than before. The Flamethrower and
/// Grenadier fixes do not touch this drawing. Digest `106da3fa2e348d2e`;
/// drawing, seed, 1200 ticks, 40 units, done=false and winner=None unchanged,
/// nothing relaxed.
/// Re-recorded 2026-12-23 for the morale-before-brain split: perception now
/// caches `fear`, `noise`, the threat vector and `odds` only on a unit's think
/// tick (`c3e6031.pretty.js:6089-6093`), and a whole-unit morale pass runs
/// between perception and the brain (`:6098-6146`), so breaks and rallies land
/// before movement and a rally reads the previous tick's `stateTime`. The panic
/// splat also lost its non-bundle HP guard. Digest `999828a35a9edaed`; drawing,
/// seed, 1200 ticks, 40 units, done=false and winner=None unchanged, nothing
/// relaxed.
/// Re-recorded 2026-12-23 for the Archer brain (`archer.rs`,
/// `c3e6031.pretty.js:22308-22416`): the Archer runs its own aim lead and
/// smoothing, draw timer, cohort volley clocks, scatter, `1.3*radius` muzzle,
/// fixed `1.7*0.85` cooldown with no ammo or noise path, plus one appended
/// spawn `init` draw (`:22305-22307`) per Archer. This drawing contains
/// Archers, so movement, shots and the RNG stream move. Digest
/// `e844a4a87d904471`; drawing, seed, ticks, 40 units, done=false and
/// winner=None unchanged, nothing relaxed.
/// Re-recorded 2026-12-23 for the Boar brain (`boar.rs`,
/// `c3e6031.pretty.js:22467-22760`): the Boar now runs its own brain - burn
/// flee with trample, Idle water seek and roam, role pivot and flank Advance,
/// Charge lead pursuit with the 14-damage gore - plus `init` draws
/// (`int(2)`, `range(0,3)`, the 0.35 role) and an `onDamaged` cohort alarm and
/// Charge. This drawing contains Boars, so their paths and the RNG stream move.
/// The skittish startle helper `m.a` is not ported (its `startle` is always 0
/// here, so it is a no-op), and the cohort `radius` field it reads is now
/// computed. Digest `0bd3b94406565cbc`; drawing, seed, ticks, 40 units,
/// done=false and winner=None unchanged, nothing relaxed.
const GOLDEN: u64 = 0x0bd3_b944_0656_5cbc;

fn brush(name: &str) -> u32 {
    let i = index_of(name);
    assert_eq!(UNIT_DEFS[i].name, name, "no unit named {name}");
    i as u32
}

fn side(mirror: bool) -> Drawing {
    let at = |x: f32, y: f32| Vec2 {
        x: if mirror { 1280.0 - x } else { x },
        y,
    };
    let stroke = |brush: u32, a: Vec2, b: Vec2, width: f32| Stroke {
        points: vec![a, b],
        width,
        brush,
    };
    Drawing {
        strokes: vec![
            stroke(brush("Soldier"), at(160.0, 120.0), at(160.0, 300.0), 10.0),
            stroke(brush("Archer"), at(300.0, 140.0), at(300.0, 260.0), 8.0),
            stroke(brush("Giant"), at(420.0, 190.0), at(420.0, 230.0), 20.0),
            stroke(brush("Boar"), at(520.0, 160.0), at(520.0, 200.0), 14.0),
        ],
    }
}

/// FNV-1a over the digest fields: unit count, then every body's position and
/// health in creation order, then the round state. Positions and health are
/// hashed as raw bits, so a changed last place fails.
fn digest(b: &Battle) -> u64 {
    fn put_u32(h: &mut u64, v: u32) {
        for byte in v.to_le_bytes() {
            *h ^= u64::from(byte);
            *h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn put_u64(h: &mut u64, v: u64) {
        for byte in v.to_le_bytes() {
            *h ^= u64::from(byte);
            *h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    let w = &b.world;
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    put_u64(&mut h, w.units.len() as u64);
    for u in &w.units {
        put_u32(&mut h, u.pos.x.to_bits());
        put_u32(&mut h, u.pos.y.to_bits());
        put_u32(&mut h, u.hp.to_bits());
    }
    put_u64(&mut h, w.tick);
    put_u32(&mut h, w.time.to_bits());
    put_u32(&mut h, b.duration.to_bits());
    put_u32(&mut h, u32::from(b.done));
    put_u32(&mut h, u32::from(b.winner.unwrap_or(0xff)));
    put_u32(&mut h, u32::from(b.fielded[0]));
    put_u32(&mut h, u32::from(b.fielded[1]));
    h
}

#[test]
fn golden_trajectory_is_the_same_on_every_platform() {
    let (left, right) = (side(false), side(true));
    let mut b = Battle::new_normal(&left, &right, SEED);
    b.started = true;
    for _ in 0..TICKS {
        b.tick(DT);
    }
    let got = digest(&b);
    println!(
        "golden trajectory digest {got:016x} · {} units · {} ticks · done={} · winner={:?} · {} {}",
        b.world.units.len(),
        b.world.tick,
        b.done,
        b.winner,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    assert_eq!(
        got,
        GOLDEN,
        "the trajectory drifted from the recorded digest; if the change is intended, \
         re-record it and update the platform note ({} {})",
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
}
