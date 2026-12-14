//! `--snap-state` refuses unknown names loudly and accepts every real one.

use super::*;

#[test]
fn every_valid_snap_state_name_parses() {
    for (name, _) in SnapState::valid_names() {
        assert!(
            SnapState::from_str(name).is_some(),
            "valid name {name:?} did not parse"
        );
        assert!(
            SnapState::parse_result(name).is_ok(),
            "valid name {name:?} was refused"
        );
    }
}

#[test]
fn refused_snap_state_names() {
    for bad in ["kitfield", "", "KitField"] {
        assert!(
            SnapState::from_str(bad).is_none(),
            "{bad:?} parsed as a state"
        );
        let err = SnapState::parse_result(bad).expect_err("refusal expected");
        assert!(
            err.contains(&format!("{bad:?}")),
            "message does not name the bad value {bad:?}: {err}"
        );
        // The refusal lists every valid name, including the raised-beast scene, so a caller
        // can see what to type.
        for good in ["kit-field", "risen-beasts"] {
            assert!(
                err.contains(good),
                "message does not list valid names: {err}"
            );
        }
    }
}

#[test]
fn a_refusal_does_not_need_a_window() {
    // Driving the decision function never touches the window or the scene list.
    let err = SnapState::parse_result("kitfield").expect_err("refusal expected");
    assert!(err.contains("kitfield"));
    assert!(err.contains("valid states"));
}
