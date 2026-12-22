//! The committed-canvas cache: a 64-bit key alone is not proof the content is the same.

use super::*;
use crate::types::Vec2;

fn line(x0: f32, x1: f32) -> Stroke {
    Stroke {
        points: vec![Vec2 { x: x0, y: 0.0 }, Vec2 { x: x1, y: 0.0 }],
        width: 10.0,
        brush: 0,
    }
}

#[test]
fn a_matching_hash_with_different_content_is_not_served() {
    let a = line(0.0, 100.0);
    let b = line(0.0, 101.0);
    let key = canvas_key(std::slice::from_ref(&b), 400.0, 300.0, &theme::LIGHT);
    let entry = Cached {
        key,
        strokes: vec![a.clone()],
        shape: Shape::new(),
    };
    assert!(
        !entry.serves(key, &[b]),
        "a hash collision must not serve stale geometry"
    );
    assert!(entry.serves(key, &[a]), "identical content is served");
}

#[test]
fn a_forced_collision_rebuilds_the_canvas() {
    let stale = line(0.0, 100.0);
    let real = line(0.0, 200.0);
    let key = canvas_key(std::slice::from_ref(&real), 400.0, 300.0, &theme::LIGHT);
    COMMITTED.with(|c| {
        *c.borrow_mut() = Some(Cached {
            key,
            strokes: vec![stale],
            shape: Shape::new(),
        });
    });
    let _ = canvas_shape(std::slice::from_ref(&real), None, 400.0, 300.0);
    COMMITTED.with(|c| {
        let c = c.borrow();
        let cached = c.as_ref().expect("the rebuild stores an entry");
        assert_eq!(
            cached.strokes,
            vec![real.clone()],
            "the colliding entry was rebuilt from the real content"
        );
        assert!(cached.serves(key, &[real]), "the rebuilt entry is reusable");
    });
}
