//! Snapshot rebuild: the empty world and the optional kill list.

use super::super::world::World;
use super::*;

#[test]
fn rebuild_empty() {
    let w = World::new(10.0, 10.0, 1);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(s.units.is_empty());
    assert!(s.kills.is_empty());
}

/// The kill list reaches the snapshot only while it is enabled, and it keeps
/// the attacker's brush, the victim's brush and the time.
#[test]
fn the_kill_list_is_published_only_when_enabled() {
    let mut w = World::new(100.0, 100.0, 1);
    w.units.push(super::super::world::mk_unit(
        0,
        0,
        super::super::defs::index_of("Soldier"),
        crate::types::Vec2 { x: 10.0, y: 10.0 },
    ));
    w.units.push(super::super::world::mk_unit(
        1,
        1,
        super::super::defs::index_of("Giant"),
        crate::types::Vec2 { x: 12.0, y: 10.0 },
    ));
    w.time = 3.5;
    super::super::damage::apply(&mut w, 1, 10_000.0, 0);
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(s.kills.is_empty(), "recorded while disabled");

    w.records.kills.enabled = true;
    super::super::damage::apply(&mut w, 0, 10_000.0, 1);
    s.rebuild(&w);
    let k = s.kills.last().expect("no kill published");
    assert_eq!(k.attacker, super::super::defs::index_of("Giant") as u16);
    assert_eq!(k.victim, super::super::defs::index_of("Soldier") as u16);
    assert_eq!(k.time, 3.5);
}
