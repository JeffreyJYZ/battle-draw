use super::*;

#[test]
fn all_brushes_nonempty() {
    for i in 0..29 {
        assert!(
            !silhouette(BrushId(i as u32)).is_empty(),
            "brush {} empty",
            i
        );
    }
}

#[test]
fn one_shared_body() {
    let base = silhouette(BrushId(1));
    for &i in BEAN_BRUSHES {
        assert_eq!(
            silhouette(BrushId(i as u32))[0].points,
            base[0].points,
            "brush {} body differs",
            i
        );
    }
}

#[test]
fn three_special_shapes() {
    let bean = &silhouette(BrushId(1))[0].points;
    for &i in SPECIAL_BRUSHES {
        assert_ne!(
            &silhouette(BrushId(i as u32))[0].points,
            bean,
            "special {} identical to bean",
            i
        );
    }
    assert_ne!(
        silhouette(BrushId(14))[0].points,
        silhouette(BrushId(25))[0].points
    );
    assert_ne!(
        silhouette(BrushId(14))[0].points,
        silhouette(BrushId(26))[0].points
    );
    assert_ne!(
        silhouette(BrushId(25))[0].points,
        silhouette(BrushId(26))[0].points
    );
}

#[test]
fn kits_on_nine() {
    for &i in KIT_BRUSHES {
        assert!(
            silhouette(BrushId(i as u32)).len() > silhouette(BrushId(1)).len(),
            "brush {} missing kit",
            i
        );
    }
    for i in 0..29usize {
        if !KIT_BRUSHES.contains(&i) && !SPECIAL_BRUSHES.contains(&i) {
            assert_eq!(
                silhouette(BrushId(i as u32)).len(),
                silhouette(BrushId(1)).len(),
                "brush {} unexpected kit",
                i
            );
        }
    }
}

#[test]
fn json_parses_all() {
    let entries: Vec<GeoEntry> = serde_json::from_str(RAW).expect("parse");
    assert_eq!(entries.len(), 29);
    let kits = entries.iter().filter(|e| e.kit).count();
    assert_eq!(kits, 9);
}
