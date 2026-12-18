#[cfg(test)]
mod peel_pool_integration_tests {
    use crate::sim::peel_pool;
    use crate::sim::peel_pool::PeelPool;
    use crate::sim::snapshot::Snapshot;
    use crate::sim::terrain_hazards;
    use crate::sim::world;
    use crate::types::Vec2;

    #[test]
    fn fling_all_reaches_inside_radius() {
        let mut w = world::World::new(200.0, 200.0, 1);
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 { x: 100.0, y: 100.0 },
            10.0,
            |_, _| true,
        );
        w.peels = p;
        let center = Vec2 { x: 100.0, y: 100.0 };
        peel_pool::fling_all(&mut w, center, 10.0);
        assert!(
            w.peels.vx[0].abs() > 0.0,
            "peel inside reach should be flung"
        );
    }

    #[test]
    fn apply_collision_kicks_peel_and_unit() {
        let mut w = world::World::new(200.0, 200.0, 2);
        w.rebuild_water();
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 { x: 100.0, y: 100.0 },
            10.0,
            |_, _| true,
        );
        w.peels = p;
        w.units.push(world::mk_unit(
            0,
            0,
            crate::sim::defs::index_of("Soldier"),
            Vec2 { x: 100.0, y: 100.0 },
        ));
        if let Some(u) = w.units.last_mut() {
            u.vel.x = 50.0;
            u.vel.y = 0.0;
            u.alive = true;
            u.hp = 10.0;
        }
        terrain_hazards::apply(&mut w);
        assert!(w.peels.cool[0] >= 0.6 - 1e-6, "peel should enter cool");
        assert!(w.units[0].stun >= 0.8, "unit should be stunned");
    }

    #[test]
    fn apply_collision_tosses_victim() {
        let mut w = world::World::new(200.0, 200.0, 7);
        w.rebuild_water();
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 { x: 100.0, y: 100.0 },
            10.0,
            |_, _| true,
        );
        w.peels = p;
        w.units.push(world::mk_unit(
            0,
            0,
            crate::sim::defs::index_of("Soldier"),
            Vec2 { x: 100.0, y: 100.0 },
        ));
        if let Some(u) = w.units.last_mut() {
            u.vel.x = 50.0;
            u.vel.y = 0.0;
            u.alive = true;
            u.hp = 10.0;
            u.z = 0.0;
            u.vz = 0.0;
        }
        terrain_hazards::apply(&mut w);
        assert!(w.units[0].vz > 0.0, "victim should be tossed (vz>0)");
        assert!(w.units[0].stun >= 0.9, "victim should be stunned >=0.9");
    }

    #[test]
    fn afloat_transition_on_deep_water() {
        let mut w = world::World::new(200.0, 200.0, 3);
        w.terrains.push(world::mk_terrain(
            crate::sim::terrain::TerrainKind::Water,
            Vec2 { x: 100.0, y: 100.0 },
            120.0,
        ));
        w.rebuild_water();
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 { x: 100.0, y: 100.0 },
            10.0,
            |_, _| true,
        );
        w.peels = p;
        assert!(
            w.depth_at(Vec2 { x: 100.0, y: 100.0 }) >= 0.75,
            "expected deep water"
        );
        let dust_before = w.dust.written();
        terrain_hazards::apply(&mut w);
        assert_eq!(
            w.peels.afloat[0], 1,
            "peel should become afloat on deep water"
        );
        assert!(
            w.dust.written() > dust_before,
            "splash dust should be queued"
        );
        // leave water
        let mut w2 = world::World::new(200.0, 200.0, 4);
        let mut p2 = PeelPool::new();
        p2.paint(
            Vec2 { x: 100.0, y: 100.0 },
            Vec2 { x: 100.0, y: 100.0 },
            10.0,
            |_, _| true,
        );
        p2.afloat[0] = 1;
        w2.peels = p2;
        terrain_hazards::apply(&mut w2);
        assert_eq!(w2.peels.afloat[0], 0, "peel should leave afloat off water");
    }

    #[test]
    fn snapshot_roundtrip_peels() {
        let mut w = world::World::new(200.0, 200.0, 5);
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 10.0, y: 20.0 },
            Vec2 { x: 10.0, y: 20.0 },
            10.0,
            |_, _| true,
        );
        w.peels = p;
        let mut snap = Snapshot::default();
        snap.rebuild(&w);
        assert_eq!(snap.peels.len(), 1);
        assert!((snap.peels[0].x - 10.0).abs() < 1e-6);
        assert!((snap.peels[0].y - 20.0).abs() < 1e-6);
    }
}
