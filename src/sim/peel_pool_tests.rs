#[cfg(test)]
mod peel_pool_tests {
    use crate::sim::peel_pool::CAPACITY;
    use crate::sim::peel_pool::PeelPool;
    use crate::types::Vec2;

    #[test]
    fn paint_single_point_when_small_radius() {
        let mut p = PeelPool::new();
        let n = p.paint(
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 0.0, y: 0.0 },
            10.0,
            |_, _| true,
        );
        assert_eq!(n, 1);
        assert_eq!(p.count, 1);
    }

    #[test]
    fn clear_resets_but_dropped_persists() {
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 100.0, y: 100.0 },
            30.0,
            |_, _| true,
        );
        let d = p.dropped;
        p.clear();
        assert_eq!(p.count, 0);
        assert_eq!(p.high, 0);
        assert_eq!(p.dropped, d);
    }

    #[test]
    fn step_damps_and_stops() {
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 50.0, y: 50.0 },
            Vec2 { x: 50.0, y: 50.0 },
            10.0,
            |_, _| true,
        );
        // manually set velocity
        p.vx[0] = 100.0;
        p.vy[0] = 0.0;
        p.step(0.1, 1280.0, 720.0, 16.0, |_, _| false);
        assert!(p.vx[0].abs() < 100.0);
    }

    #[test]
    fn fling_adds_velocity() {
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 50.0, y: 50.0 },
            Vec2 { x: 50.0, y: 50.0 },
            10.0,
            |_, _| true,
        );
        p.fling(0, 1.0, 0.0, 50.0);
        assert!((p.vx[0] - 50.0).abs() < 1e-3);
    }

    #[test]
    fn crowded_prevents_close() {
        let mut p = PeelPool::new();
        p.paint(
            Vec2 { x: 50.0, y: 50.0 },
            Vec2 { x: 50.0, y: 50.0 },
            10.0,
            |_, _| true,
        );
        let n = p.paint(
            Vec2 { x: 52.0, y: 52.0 },
            Vec2 { x: 52.0, y: 52.0 },
            10.0,
            |_, _| true,
        );
        assert_eq!(n, 0);
    }
}
