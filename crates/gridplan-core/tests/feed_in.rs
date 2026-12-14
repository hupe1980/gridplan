//! A cap on what new solar systems feed in: stated, checked, asked, and held at each connection.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Limit, RunOptions, Street, Study, demo, futures};

const CAP: &str = "\n[feed_in]\nsolar = 0.5\nsource = \"EEG 2027\"\ndate = \"2027-01\"\n";

/// The demonstration without fixes; summer breaks once the band ends at 104 %.
fn with(added: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    let study = demo::STUDY.split("[[fix]]").next().unwrap().replace("max = 1.10", "max = 1.04");
    Study::from_toml(&format!("{study}{added}"))
}

fn places(added: &str) -> Vec<String> {
    with(added).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

#[test]
fn a_cap_out_of_range_is_refused_by_its_field() {
    assert_eq!(places(&CAP.replace("= 0.5", "= 50")), ["feed_in.solar"]);
    assert_eq!(places(&CAP.replace("\"EEG 2027\"", "\"\"")), ["feed_in.source"]);
    assert!(with(CAP).is_ok() && with(&CAP.replace("= 0.5", "= 0.0")).is_ok());
}

#[test]
fn the_cap_is_asked_its_source_is_not_and_a_study_takes_it_from_the_one_it_follows() {
    let question = |added: &str| with(added).unwrap().question();
    let base = question(CAP);
    assert_ne!(base, question(""));
    assert_ne!(base, question(&CAP.replace("= 0.5", "= 0.6")));
    assert_eq!(base, question(&CAP.replace("EEG 2027", "Netzbetreiber")));
    let other = format!("{}{CAP}", demo::STUDY.split("[[fix]]").next().unwrap());
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    assert_eq!(Study::from_toml_like(own, &other).unwrap().feed_in.unwrap().solar, 0.5);
}

fn found(study: &Study, every_step: bool) -> Vec<gridplan_core::Finding> {
    let street = Street::new(demo::STREET, study).unwrap();
    futures(&street, study, 1..=40, &RunOptions { threads: None, every_step }).unwrap()
}

#[test]
fn a_cap_lowers_the_summer_voltage_and_leaves_the_cold_days_alone() {
    let (free, capped) = (found(&with("").unwrap(), false), found(&with(CAP).unwrap(), false));
    let high = |found: &[gridplan_core::Finding]| {
        found.iter().filter(|f| f.broken.contains(&Limit::HighVoltage)).count()
    };
    assert!(high(&free) > 0, "the band at 104 % breaks in summer");
    assert!(high(&capped) < high(&free), "{} against {}", high(&capped), high(&free));
    for (a, b) in free.iter().zip(&capped) {
        assert_eq!(a.lowest, b.lowest, "no sun on the cold days");
        assert!(b.highest.unwrap().value <= a.highest.unwrap().value + 1e-12);
    }
    // A cap of the whole rated power is never reached: own use and 85 % sun stay below it.
    assert_eq!(found(&with(&CAP.replace("= 0.5", "= 1.0")).unwrap(), false), free);
}

#[test]
fn the_chosen_moments_judge_a_cap_like_all_of_them() {
    let study = with(CAP).unwrap();
    let of =
        |every| found(&study, every).into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>();
    assert_eq!(of(false), of(true));
}

#[test]
fn the_answer_names_the_cap_and_without_it_says_solar_feeds_in_all() {
    let answer = |added: &str| {
        let study = with(added).unwrap();
        let street = Street::new(demo::STREET, &study).unwrap();
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap()
    };
    let capped = answer(CAP);
    assert!(gridplan_core::text::answer(&capped).contains(
        "New solar systems send at most 50 % of their rated power into the street: EEG 2027, 2027-01."
    ));
    assert!(capped.assumptions.iter().any(|a| a.text.en.contains("capped at the stated share")));
    let free = answer("");
    assert!(free.assumptions.iter().any(|a| a.text.en.contains("no cap at the connection")));
}

#[test]
fn a_cap_that_ends_frees_the_systems_that_arrived_before_it() {
    let lasting = |years: &str| CAP.replace("solar = 0.5\n", &format!("solar = 0.5\nyears = {years}\n"));
    assert_eq!(places(&lasting("0")), ["feed_in.years"]);
    assert_eq!(places(&lasting("51")), ["feed_in.years"]);
    let high = |added: &str| {
        let found = found(&with(added).unwrap(), false);
        found.iter().filter(|f| f.broken.contains(&Limit::HighVoltage)).count()
    };
    let (free, capped, brief) = (high(""), high(CAP), high(&lasting("1")));
    assert!(capped < brief && brief < free, "{capped} < {brief} < {free}");
    // A cap that lasts beyond the last year examined is a cap for good.
    assert_eq!(high(&lasting("50")), capped);
    let study = with(&lasting("2")).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let answer =
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() });
    assert!(gridplan_core::text::answer(&answer.unwrap()).contains(
        "send at most 50 % of their rated power into the street for 2 years after they arrive: EEG 2027"
    ));
}
