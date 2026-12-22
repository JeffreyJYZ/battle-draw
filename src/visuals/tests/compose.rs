//! Composition and distinctness: how many brushes really look alike, and that each kit brush is
//! not the bare body.

use super::*;
use data::{in_drawn, rows, signature};

#[test]
fn distinct_silhouettes_equal_distinct_compositions() {
    let rows = rows();
    let comps: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.comp.as_str()).collect();
    let sigs: std::collections::BTreeSet<String> = rows.iter().map(signature).collect();
    assert_eq!(
        sigs.len(),
        comps.len(),
        "{} distinct silhouettes for {} compositions",
        sigs.len(),
        comps.len()
    );
}

#[test]
fn every_brush_is_its_own_silhouette_but_bodies_are_few() {
    // 29 distinct silhouettes is correct: ten brushes share one body but carry ten different kits,
    // so no two draws coincide. What must stay small is the number of *body* families, which is
    // what an accidental "one ellipse stamped 29 times" would collapse.
    let rows = rows();
    let bodies: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.body.as_str()).collect();
    assert_eq!(bodies.len(), 18, "body families: {bodies:?}");
    assert!(
        bodies.len() < 29,
        "{} bodies: no brush kept its own shape",
        bodies.len()
    );
    assert!(bodies.contains("bean"), "no bean body at all");
    let bean: Vec<&str> = rows
        .iter()
        .filter(|r| r.body == "bean")
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(bean.len(), 10, "bean brushes: {bean:?}");
}

#[test]
fn kit_brushes_differ_from_the_body_alone() {
    let rows = rows();
    let soldier = rows.iter().find(|r| r.name == "Soldier").expect("Soldier");
    let body = soldier
        .sdf
        .iter()
        .find(|o| o.tag == "body")
        .expect("a body op");
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for l in &soldier.loops {
        for p in &l.pts {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    let at = |i: usize, j: usize| {
        [
            x0 + (i as f32 + 0.5) / 24.0 * (x1 - x0),
            y0 + (j as f32 + 0.5) / 24.0 * (y1 - y0),
        ]
    };
    let mut bare = String::with_capacity(24 * 24);
    for j in 0..24 {
        for i in 0..24 {
            bare.push(if body.d(at(i, j)) < 0.0 { '1' } else { '0' });
        }
    }
    let mut differ = 0;
    for &i in KIT_BRUSHES {
        let mut s = String::with_capacity(24 * 24);
        for j in 0..24 {
            for k in 0..24 {
                s.push(if in_drawn(&rows[i].loops, at(k, j)) {
                    '1'
                } else {
                    '0'
                });
            }
        }
        assert_ne!(s, bare, "{} draws the bare body", rows[i].name);
        differ += 1;
    }
    assert_eq!(differ, KIT_BRUSHES.len(), "kit brushes checked {differ}");
}

#[test]
fn the_own_shapes_are_their_own_sdf() {
    let rows = rows();
    for &i in OWN_SHAPE_BRUSHES {
        assert!(
            !BEAN_BRUSHES.contains(&i),
            "{} listed as a bean too",
            rows[i].name
        );
        assert_ne!(rows[i].body, "bean", "{} is drawn as a bean", rows[i].name);
    }
    let names: Vec<&str> = OWN_SHAPE_BRUSHES
        .iter()
        .map(|&i| rows[i].name.as_str())
        .collect();
    for want in [
        "Boar",
        "Snake",
        "Cheetah",
        "Dragon",
        "Ape",
        "Alligator",
        "Piranha",
        "Giant",
        "Rat",
        "Ant",
    ] {
        assert!(
            names.contains(&want),
            "{want} missing from the own-shape list"
        );
    }
    // The three the verdict calls separate are among them.
    for &i in &[14usize, 25, 26] {
        assert!(rows[i].body != "bean", "brush {i} should be its own shape");
    }
}

#[test]
fn parse_is_once_and_returns_static_slices() {
    let a = silhouette(BrushId(0)).as_ptr();
    let b = silhouette(BrushId(0)).as_ptr();
    assert_eq!(a, b, "the silhouette was rebuilt");
    for i in 0..29usize {
        assert!(!silhouette(BrushId(i as u32)).is_empty(), "brush {i} empty");
        assert!(
            !desc(BrushId(i as u32)).loops.is_empty(),
            "brush {i} has no desc"
        );
        assert_eq!(
            silhouette_by_index(i).len(),
            silhouette(BrushId(i as u32)).len(),
            "brush {i} differs by index"
        );
    }
    assert!(
        silhouette(BrushId(999)).is_empty(),
        "an unknown brush must be empty"
    );
    const {
        assert!(
            VERTEX_BUDGET >= 64,
            "the quad budget shrank below the old one"
        )
    };
    let rows = rows();
    for (i, b) in crate::data::BRUSHES.iter().enumerate() {
        assert_eq!(b.name, rows[i].name, "brush {i} is out of order");
    }
}

#[test]
fn every_brush_fits_the_quad() {
    // Nothing may reach higher than the generator's own bound (the Mage's hat and the Roman's crest
    // are the tallest, about 3.3 radii); a brush over 4.0 would clip the reference's quad.
    for i in 0..29u32 {
        let d = desc(BrushId(i));
        assert!(
            d.height > 0.2 && d.height < 4.0,
            "brush {i} height {}",
            d.height
        );
    }
}

#[test]
fn the_catalogue_names_all_four_kinds() {
    // The lists must partition the catalogue: a brush in none of them is one nobody drew.
    for i in 0..29usize {
        let n = [BEAN_BRUSHES, OWN_SHAPE_BRUSHES, LAYER_BRUSHES, PROP_BRUSHES]
            .iter()
            .filter(|l| l.contains(&i))
            .count();
        assert_eq!(n, 1, "brush {i} is in {n} kind lists");
    }
}

#[test]
fn every_brush_has_a_name_in_the_catalogue() {
    // idx() panics on a name the catalogue lacks, so this walks all 29 through it.
    for i in 0..29usize {
        let row = &rows()[i];
        assert_eq!(idx(&row.name), i, "{} maps to a different index", row.name);
    }
}
