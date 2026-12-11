//! Mistakes planted in a sound grid are named, and a sound grid is left in peace.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{Street, Study, demo, text};

fn street(grid: &str) -> Street {
    let study = demo::STUDY.split("[[fix]]").next().unwrap();
    Street::new(grid, &Study::from_toml(study).unwrap()).unwrap()
}

#[test]
fn a_sound_grid_gives_no_hint() {
    assert_eq!(street(demo::STREET).hints, []);
}

#[test]
fn every_planted_mistake_is_named() {
    let grid: serde_json::Value = serde_json::from_str(demo::STREET).unwrap();
    for (place, value, found, element) in [
        ("/lines/3/sequence/r1_ohm", 0.6, "more than 0.5 ohm", 1104),
        ("/lines/3/sequence/x1_ohm", 0.02, "twice as much reactance", 1104),
        ("/lines/3/sequence/r0_ohm", 0.004_12, "zero-sequence", 1104),
        ("/lines/3/i_rated_a", 27.0, "rated below 30 A", 1104),
        ("/transformers/0/sn_va", 5_000_000.0, "smaller than 30 kVA", 20),
        ("/transformers/0/uk", 0.4, "short-circuit voltage", 20),
        ("/sources/0/u_ref_pu", 1.1, "Without any load", 1),
    ] {
        let mut wrong = grid.clone();
        *wrong.pointer_mut(place).unwrap() = value.into();
        let street = street(&wrong.to_string());
        let hint = street.hints.iter().find(|h| h.text.en.contains(found));
        let hint = hint.unwrap_or_else(|| panic!("{place}: {:?}", street.hints));
        assert_eq!(hint.elements, [element], "{place}");
        assert!(text::street(&street).contains(found), "{place}");
    }
}

/// A slip so large that nothing can be calculated is named beside the failure.
#[test]
fn a_street_that_cannot_be_solved_says_what_looks_wrong() {
    let grid = demo::STREET.replacen("\"r1_ohm\": 0.00412", "\"r1_ohm\": 4.12", 1);
    assert_ne!(grid, demo::STREET);
    let problems = Street::new(&grid, &Study::from_toml(demo::STUDY).unwrap()).unwrap_err();
    assert!(problems[0].message.en.contains("more than 0.5 ohm"), "{problems:?}");
}

#[test]
fn homes_crowded_on_one_phase_are_one_hint() {
    let mut grid: serde_json::Value = serde_json::from_str(demo::STREET).unwrap();
    let loads = grid["loads"].as_array_mut().unwrap();
    for load in loads.iter_mut() {
        load["phases"] = serde_json::json!(["a"]);
    }
    let street = street(&grid.to_string());
    let [hint] = street.hints.as_slice() else { panic!("{:?}", street.hints) };
    assert_eq!(hint.elements.len(), street.connections.len());
    assert!(text::street(&street).contains(" and 40 more"), "{}", text::street(&street));
}
