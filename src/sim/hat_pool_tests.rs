#[cfg(test)]
mod tests {
    use crate::sim::hat_pool::{CAPACITY, Hat, HatPool};

    #[test]
    fn add_and_get() {
        let mut p = HatPool::new();
        let h = Hat {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            size: 4.0,
            vx: 5.0,
            vy: 6.0,
            vz: 7.0,
            spin: 8.0,
            shape: 9,
            color: (0.1, 0.2, 0.3),
            time: 10.0,
        };
        p.add(h);
        assert_eq!(p.len(), 1);
        assert_eq!(p.get(0), Some(&h));
    }

    #[test]
    fn ring_capacity_overwrites_oldest() {
        let mut p = HatPool::new();
        for i in 0..(CAPACITY + 3) {
            p.add(Hat {
                x: i as f32,
                ..Hat::default()
            });
        }
        assert_eq!(p.len(), CAPACITY);
        // oldest now index 3
        assert_eq!(p.get(0).unwrap().x, 3.0);
        assert_eq!(p.get(CAPACITY - 1).unwrap().x, (CAPACITY + 2) as f32);
    }

    #[test]
    fn clear_resets() {
        let mut p = HatPool::new();
        p.add(Hat::default());
        p.clear();
        assert!(p.is_empty());
        assert_eq!(p.len(), 0);
    }

    #[test]
    fn slot_oldest_first() {
        let mut p = HatPool::new();
        p.add(Hat {
            x: 1.0,
            ..Hat::default()
        });
        p.add(Hat {
            x: 2.0,
            ..Hat::default()
        });
        assert_eq!(p.slot(0), Some(0));
        assert_eq!(p.slot(1), Some(1));
        assert_eq!(p.slot(2), None);
    }
}
