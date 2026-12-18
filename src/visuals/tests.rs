//! The silhouettes, drawn: one shared body plus per-brush kit, and each beast's own SDF.
//!
//! Two things are asserted here that the old single-ellipse file could not satisfy:
//!
//! 1. **Coverage.** Every brush draws its reference shape: a Monte-Carlo estimate of the reference
//!    SDF (body + kit, evaluated straight from the data file) and the drawn loops agree within 1%
//!    by symmetric difference. A generic ellipse scores far worse on any kit brush, so this fails
//!    on the defect it replaces.
//! 2. **Distinctness.** The number of distinct drawn silhouettes equals the number of distinct
//!    compositions, every kit brush differs from the bare body, and the number of *body* families
//!    stays small because ten brushes reuse the one bean.

mod data;

use super::*;
use data::{Row, compare, idx, rows};

#[test]
fn every_brush_matches_its_reference_sdf() {
    let mut worst = (0.0f32, String::new());
    for row in &rows() {
        let (a, b, delta) = compare(row);
        assert!(
            delta < 0.01,
            "{}: drawn covers {:.1}% against the SDF's {:.1}%, {:.2}% apart",
            row.name,
            b * 100.0,
            a * 100.0,
            delta * 100.0
        );
        if delta > worst.0 {
            worst = (delta, row.name.clone());
        }
    }
    println!(
        "worst coverage delta: {} at {:.2}%",
        worst.1,
        worst.0 * 100.0
    );
}

#[test]
fn the_shared_body_is_the_ellipse_its_constants_say() {
    // BODY_R (1.02, 1.125): the body op is that ellipse, or the shape is not the bean.
    let want = std::f32::consts::PI * 1.02 * 1.125;
    assert!(want > 3.55 && want < 3.62, "ellipse area {want}");

    let row = rows()
        .into_iter()
        .find(|r| r.name == "Soldier")
        .expect("Soldier");
    let body = row.sdf.iter().find(|o| o.tag == "body").expect("a body op");
    // Not the exact centre: the shader's cheap ellipse distance divides 0/0 there (k0 and k1 both
    // 0), which is NaN rather than "inside".
    let d = body.d([0.0, -1.345 + 0.1]);
    assert!(d < 0.0, "a point inside the body reads outside ({d})");
    // Its top and bottom are the ellipse's own half-height either side of the centre.
    assert!(
        body.d([0.0, -1.345 + 1.125]) > -0.02,
        "body does not reach BODY_R.y"
    );
    assert!(
        body.d([0.0, -1.345 - 1.125]) > -0.02,
        "body does not reach -BODY_R.y"
    );
    // The drawn silhouette is at least the body: feet and kit only ever add.
    assert!(
        row.area > 3.5,
        "drawn area {} is under the body's",
        row.area
    );
}

#[test]
fn one_shared_body_across_the_bean_brushes() {
    let rows = rows();
    let body_of = |r: &Row| r.sdf.iter().filter(|o| o.tag == "body").count();
    let mut seen = 0;
    for &i in BEAN_BRUSHES {
        assert_eq!(rows[i].body, "bean", "{} is not a bean", rows[i].name);
        assert_eq!(
            body_of(&rows[i]),
            1,
            "{} has no single body op",
            rows[i].name
        );
        seen += 1;
    }
    assert_eq!(seen, BEAN_BRUSHES.len(), "bean brushes checked {seen}");
    for (i, r) in rows.iter().enumerate() {
        if !BEAN_BRUSHES.contains(&i) {
            assert_ne!(r.body, "bean", "{} is a bean but not listed", r.name);
        }
    }
}

#[test]
fn kits_are_drawn_on_every_bean_brush() {
    let rows = rows();
    for &i in KIT_BRUSHES {
        assert!(
            !rows[i].kit.is_empty(),
            "{} is a kit brush with no kit",
            rows[i].name
        );
    }
    // The reference draws no kit-less bean at all, so a bean brush with no kit is a lost kit.
    for &i in BEAN_BRUSHES {
        assert!(!rows[i].kit.is_empty(), "{} has no kit", rows[i].name);
    }
}

#[test]
fn drawing_allocates_nothing_after_the_first_parse() {
    // The silhouette parse happens once (the `OnceLock`); a `Shape`'s own buffers are its own
    // business. What must not allocate is the lookup: `silhouette` and `desc` return static slices,
    // so ten thousand of them take no allocator traffic.
    let _ = silhouette(BrushId(0)); // force the parse before counting
    let before = crate::test_alloc::count();
    crate::test_alloc::arm(true);
    let mut n = 0usize;
    for i in 0..10_000u32 {
        let b = BrushId(i % 29);
        let d = desc(b);
        n += silhouette(b).len() + d.loops.len();
        n += d.height as usize;
    }
    crate::test_alloc::arm(false);
    assert_eq!(crate::test_alloc::count() - before, 0, "a lookup allocated");
    assert!(n > 0, "nothing was walked");
}

mod compose;

mod giant_eye;
mod layers;
mod pose;
