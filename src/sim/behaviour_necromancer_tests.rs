//! The Necromancer's raise, driven through `Battle::tick`: a body inside its
//! range rises as a Zombie owned by the Necromancer's team, and the risen body
//! then fights that team's war.
//!
//! The extracted brain is `c3e6031.pretty.js:18240-18668`: the role gate, the
//! 1.2 s wind-up and the 90 px raise radius are in [`crate::sim::necromancer`].

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::state;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;
/// The role gate waits 8 s of quiet while two factions stand
/// (`c3e6031.pretty.js:18483-18525`), then a 1.2 s wind-up; 15 s covers both.
const QUIET_TICKS: u32 = 15 * 60;

fn battle(seed: u64) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b
}

fn add(b: &mut Battle, team: u8, brush: &str, x: f32, y: f32) -> usize {
    let i = b.world.units.len();
    b.world.units.push(mk_unit(
        i as u32,
        team,
        defs::index_of(brush),
        Vec2 { x, y },
    ));
    i
}

#[test]
fn a_raised_body_rises_and_then_fights_for_the_necromancer() {
    let mut b = battle(5);
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 210.0, 300.0);
    // One enemy, far away and stunned, so the field holds two factions (the
    // role gate then needs the full 8 s of quiet) and nothing else fights while
    // the wind-up runs.
    let enemy = add(&mut b, 1, "Soldier", 900.0, 300.0);
    b.world.units[enemy].hp = 1e6;
    b.world.units[enemy].max_hp = 1e6;
    b.world.units[enemy].stun = 1e9;
    b.world.units[enemy].next_think = u64::MAX;
    crate::sim::damage::apply(&mut b.world, corpse, 10_000.0, -1);
    assert!(!b.world.units[corpse].alive, "the body never died");

    let z_def = defs::index_of("Zombie");
    let mut risen = None;
    for _ in 0..QUIET_TICKS {
        b.tick(DT);
        if let Some(i) = b.world.units.iter().position(|u| u.alive && u.def == z_def) {
            risen = Some(i);
            break;
        }
    }
    let zombie = risen.expect("nothing rose from the corpse in the range");
    assert!(
        b.world.units[corpse].corpse.raised,
        "the corpse is not marked raised"
    );
    assert!(
        b.world.units[zombie].skeleton,
        "a risen body carries the extracted skeleton bit"
    );

    // Bring the enemy into the risen body's reach. It stays stunned, so every
    // point of damage it takes is the Zombie's.
    let at = b.world.units[zombie].pos;
    b.world.units[enemy].pos = Vec2 {
        x: at.x + 35.0,
        y: at.y,
    };
    let before = b.world.units[enemy].hp;
    for _ in 0..600 {
        b.tick(DT);
        if b.world.units[enemy].hp < before {
            break;
        }
    }
    assert!(
        b.world.units[enemy].hp < before,
        "the risen body never fought the Necromancer's enemy"
    );
    let killer = b.world.units[enemy].last_attacker;
    assert!(killer >= 0, "the blow credited nobody");
    let killer = killer as usize;
    assert_eq!(
        b.world.units[killer].team, 0,
        "the blow was not on the risen team"
    );
    assert_eq!(
        b.world.units[killer].def, z_def,
        "the blow came from someone other than the risen Zombie"
    );
    assert_eq!(
        b.world.units[zombie].state,
        state::ENGAGE,
        "the risen body never engaged"
    );
}
