//! Peak shaving: every solar system counted with at most a share of its power.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Finding, RunOptions, Street, Study, demo, futures};

const SHAVED: &str = "\n[peak_shaving]\nsolar = 0.7\nsource = \"VDE FNN\"\ndate = \"2017-02\"\n";
const CAP: &str = "\n[feed_in]\nsolar = 0.7\nsource = \"s\"\ndate = \"2027-01\"\n";

fn highest(extra: &str) -> Vec<f64> {
    let study = Study::from_toml(&format!("{}{extra}", demo::STUDY)).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let found: Vec<Finding> = futures(&street, &study, 1..=40, &RunOptions::default()).unwrap();
    found.iter().filter(|f| f.year == 2045).map(|f| f.highest.unwrap().value).collect()
}

#[test]
fn it_lowers_the_noon_voltage_and_is_no_product_with_a_cap() {
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    let (plain, shaved, capped, both) =
        (highest(""), highest(SHAVED), highest(CAP), highest(&format!("{SHAVED}{CAP}")));
    assert!(mean(&shaved) < mean(&plain) - 1e-3, "{} {}", mean(&shaved), mean(&plain));
    // A cap at the connection leaves the home's own use free and so allows more than shaving does;
    // the smaller of the two counts, which is shaving here.
    assert!(mean(&capped) >= mean(&shaved) - 1e-9);
    assert!((mean(&both) - mean(&shaved)).abs() < 1e-9, "{} {}", mean(&both), mean(&shaved));
}

#[test]
fn a_share_above_the_clear_days_peak_changes_nothing() {
    assert_eq!(highest(&SHAVED.replace("0.7", "0.9")), highest(""));
}

#[test]
fn it_is_part_of_the_question_and_has_to_be_a_share() {
    let study = |extra: &str| Study::from_toml(&format!("{}{extra}", demo::STUDY));
    assert_ne!(study(SHAVED).unwrap().question(), study("").unwrap().question());
    let other = study(&SHAVED.replace("VDE FNN", "x")).unwrap();
    assert_eq!(study(SHAVED).unwrap().question(), other.question());
    for wrong in ["0", "70"] {
        let problems = study(&SHAVED.replace("0.7", wrong)).unwrap_err();
        assert_eq!(problems[0].place.en, "peak_shaving.solar");
    }
}
