//! Mines and barrels under a real `Battle::tick`: a body that steps on a mine
//! takes the mine blast once with the extracted falloff and the mine is spent;
//! a barrel touched by a body blasts its 70 px radius, hurting what lies inside
//! it and nothing outside.
//!
//! Extracted at `c3:18086-18097` (barrel 70/110/0.2 plus the shared arms) and
//! `c3:20041-20052` (mine blast 46/130/0.2, trigger radius 9.45). The mine's
//! damage assertion was re-recorded 2026-12-16 for the Barrel/Mine blast fix,
//! from flat 110 to `130 * max(0.2, 1 - d/(46 + bodyRadius))`. Re-recorded again
//! 2026-12-16 for the Mine arm fuse (`docs/reports/2026-12-16-mine-fuse-fixes.md`):
//! contact arms with `m = 0.4` (`c3:20037`) and the blast lands 24 ticks later,
//! so the test ticks 24 times before measuring the same falloff. Re-recorded
//! again 2026-12-16 for the fixed-3.5 s Barrel fuse slice: its contact arms a
//! fixed 3.5 s fuse (`S()`, `c3:18255-18263`) and the blast lands after 211 fuse
//! decrements, on tick 212. Nothing was relaxed.

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::specials::{BARREL_BLAST_DAMAGE, MINE_BLAST_RADIUS};
use crate::sim::terrain::{MINE_RADIUS, TerrainKind};
use crate::sim::terrain_consts::{BARREL_RADIUS, MINE_DAMAGE};
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle(seed: u64) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b
}

fn add(b: &mut Battle, x: f32, y: f32) -> usize {
    let i = b.world.units.len();
    let mut u = mk_unit(i as u32, 0, defs::index_of("Soldier"), Vec2 { x, y });
    // Tough enough to survive one hazard, so the measured loss is the hazard's
    // own number rather than the body's short HP bar.
    u.hp = 1e6;
    u.max_hp = 1e6;
    // Stunned: it stands where the hazard is instead of walking away.
    u.stun = 1e9;
    b.world.units.push(u);
    i
}

#[test]
fn a_body_that_steps_on_a_mine_takes_the_damage_once() {
    let mut b = battle(1);
    let i = add(&mut b, 400.0, 360.0);
    b.world.terrains.push(mk_terrain(
        TerrainKind::Mines,
        Vec2 { x: 401.0, y: 360.0 },
        MINE_RADIUS,
    ));
    let hp0 = b.world.units[i].hp;
    // The body stands 1 px from the plate; `Q` reaches `46 + bodyRadius` and
    // scales 130 by `max(0.2, 1 - d/reach)` (`c3:11133-11139`).
    let reach = MINE_BLAST_RADIUS + b.world.units[i].radius;
    let expected = MINE_DAMAGE * (1.0 - 1.0 / reach).max(0.2);
    // 2026-12-16 Mine fuse re-record: tick 1 arms after the fuse pass, so the
    // 0.4 s (24-tick) fuse detonates on tick 25. Nothing was relaxed.
    for _ in 0..25 {
        b.tick(DT);
    }
    let lost = hp0 - b.world.units[i].hp;
    assert!(
        (lost - expected).abs() < 1.0,
        "the mine did {lost}, not the extracted falloff {expected}"
    );
    assert!(
        !b.world
            .terrains
            .iter()
            .any(|t| t.kind == TerrainKind::Mines),
        "a triggered mine must be consumed"
    );
    // Nothing else is in the field: the same body must not be hit again.
    let after = b.world.units[i].hp;
    for _ in 0..60 {
        b.tick(DT);
    }
    assert_eq!(
        b.world.units[i].hp, after,
        "the spent mine damaged the body a second time"
    );
}

#[test]
fn a_barrel_blasts_its_radius_and_spares_what_is_outside() {
    let mut b = battle(2);
    let centre = Vec2 { x: 400.0, y: 360.0 };
    let near = add(&mut b, centre.x, centre.y);
    let mid = add(&mut b, centre.x + 55.0, centre.y);
    let far = add(&mut b, centre.x + BARREL_RADIUS + 50.0, centre.y);
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Barrel, centre, 9.0));
    let before = [
        b.world.units[near].hp,
        b.world.units[mid].hp,
        b.world.units[far].hp,
    ];
    // 2026-12-16 fuse re-record: tick 1 arms after the fuse pass, so the fixed
    // 3.5 s fuse detonates after 211 decrements, on tick 212. Bodies are
    // stunned in place by `add`, so the same falloff geometry is measured.
    for _ in 0..212 {
        b.tick(DT);
    }
    assert!(
        !b.world
            .terrains
            .iter()
            .any(|t| t.kind == TerrainKind::Barrel),
        "the touched barrel stayed in the world"
    );
    let near_lost = before[0] - b.world.units[near].hp;
    let mid_lost = before[1] - b.world.units[mid].hp;
    let far_lost = before[2] - b.world.units[far].hp;
    assert!(near_lost > 0.0, "the body on the barrel took nothing");
    assert!(
        mid_lost > 0.0 && mid_lost < near_lost,
        "a body 55 px out took {mid_lost} against {near_lost} at the centre"
    );
    assert_eq!(far_lost, 0.0, "the blast reached outside its radius");
    assert!(
        near_lost <= BARREL_BLAST_DAMAGE + 1.0,
        "the barrel did {near_lost}, over its {BARREL_BLAST_DAMAGE} base"
    );
}
