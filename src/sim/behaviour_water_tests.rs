//! Deep water versus shallow, through `Battle::tick`: the wade pace is the
//! cell's own depth (`c3e6031.pretty.js:12131-12138`), so the deep middle slows a
//! non-swimmer most, the shallow band slows it less, and a cell below the wet
//! threshold does not slow it at all.
//!
//! There is no drowning rule for an ordinary body in the extraction; only an
//! AntHill loses HP in water (`:870-883`, covered by `water_life`).

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_hazards::wade_pace;
use crate::sim::terrain_mask::{DEEP_LEVEL, WET_LEVEL};
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

#[test]
fn deep_water_slows_a_body_more_than_the_shallow_band() {
    let centre = Vec2 { x: 400.0, y: 360.0 };
    let mut b = Battle::new_normal(&Drawing::default(), &Drawing::default(), 13);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, centre, 120.0));
    b.world.rebuild_water();
    assert!(
        b.world.depth_at(centre) >= DEEP_LEVEL,
        "the pond's middle is not deep"
    );

    // Find the shallow band by measuring the field, never by guessing the
    // lattice: the first wet cell inside the shore as the depth is stepped.
    let mut shallow = None;
    for k in 1..120 {
        let p = Vec2 {
            x: centre.x + k as f32,
            y: centre.y,
        };
        let depth = b.world.depth_at(p);
        if (WET_LEVEL..0.5).contains(&depth) {
            shallow = Some((p, depth));
            break;
        }
    }
    let (shallow_p, shallow_depth) = shallow.expect("the pond has no shallow band");
    let dry = Vec2 {
        x: centre.x + 124.0,
        y: centre.y,
    };
    assert_eq!(b.world.depth_at(dry), 0.0, "the dry rim carries depth");

    for (k, p) in [centre, shallow_p, dry].into_iter().enumerate() {
        let mut u = mk_unit(k as u32, 0, defs::index_of("Soldier"), p);
        // Stunned: it is paced where it stands instead of walking out of the pond.
        u.stun = 10.0;
        b.world.units.push(u);
    }
    b.tick(DT);

    let deep = b.world.units[0];
    let shoal = b.world.units[1];
    let rim = b.world.units[2];
    assert!(
        deep.water_pace < 1.0,
        "deep water left the body at full speed"
    );
    assert!(
        shoal.water_pace > deep.water_pace,
        "the shallow band paced {} against the deep {}",
        shoal.water_pace,
        deep.water_pace
    );
    assert!(
        shoal.water_pace < 1.0,
        "shallow water is still wet, so it must slow somewhat"
    );
    assert_eq!(rim.water_pace, 1.0, "the dry rim waded");
    // The deep value is the extracted size formula at that cell's depth.
    let want = wade_pace(deep.def, deep.radius, b.world.depth_at(centre));
    assert!((deep.water_pace - want).abs() < 1e-5);
    // Shallower is faster, and the two depths really did differ.
    assert!(shallow_depth < b.world.depth_at(centre));
}
