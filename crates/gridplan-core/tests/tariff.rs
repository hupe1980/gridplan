//! Cars that wait for a cheap window: stated, checked, part of the question, and drawn apart.
#![allow(clippy::unwrap_used)]

use gridplan_core::{RunOptions, Street, Study, demo, futures};

const TARIFF: &str =
    "\n[tariff]\nshare = 0.5\nfrom = \"22:00\"\nspread = 0\nsource = \"Szenario\"\ndate = \"2026-12\"\n";

fn with(tariff: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    Study::from_toml(&format!("{}{tariff}", demo::STUDY.split("[[fix]]").next().unwrap()))
}

fn places(tariff: &str) -> Vec<String> {
    with(tariff).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

#[test]
fn a_tariff_out_of_range_is_refused_by_its_field() {
    assert_eq!(places(&TARIFF.replace("22:00", "22:05")), ["tariff.from"]);
    assert_eq!(places(&TARIFF.replace("22:00", "06:00")), ["tariff.from"]);
    assert_eq!(places(&TARIFF.replace("22:00", "9:00")), ["tariff.from"]);
    assert_eq!(places(&TARIFF.replace("share = 0.5", "share = 1.5")), ["tariff.share"]);
    assert_eq!(places(&TARIFF.replace("spread = 0", "spread = 481")), ["tariff.spread"]);
    assert_eq!(places(&TARIFF.replace("\"Szenario\"", "\"\"")), ["tariff.source"]);
    assert!(with(TARIFF).is_ok());
}

#[test]
fn the_share_window_and_spread_are_asked_the_source_is_not() {
    let question = |tariff: &str| with(tariff).unwrap().question();
    let base = question(TARIFF);
    assert_ne!(base, question(&TARIFF.replace("0.5", "0.6")));
    assert_ne!(base, question(&TARIFF.replace("22:00", "21:00")));
    assert_ne!(base, question(&TARIFF.replace("spread = 0", "spread = 60")));
    assert_ne!(base, question(""));
    assert_eq!(
        base,
        question(&TARIFF.replace("Szenario", "Netzentgelt Modul 3").replace("2026-12", "2027-01"))
    );
}

#[test]
fn a_study_takes_the_tariff_of_the_one_it_follows_unless_it_states_its_own() {
    let other = format!("{}{TARIFF}", demo::STUDY.split("[[fix]]").next().unwrap());
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    assert_eq!(Study::from_toml_like(own, &other).unwrap().tariff.unwrap().share, 0.5);
    let stated = format!("{own}{}", TARIFF.replace("0.5", "0.2"));
    assert_eq!(Study::from_toml_like(&stated, &other).unwrap().tariff.unwrap().share, 0.2);
}

#[test]
fn cars_that_wait_load_the_transformer_more_at_its_worst_moment() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let worst = |study: &Study| {
        let street = Street::new(demo::STREET, study).unwrap();
        let found = futures(&street, study, 1..=100, &options).unwrap();
        let of_2035 = found.iter().filter(|f| f.year == 2035).filter_map(|f| f.loading.map(|r| r.value));
        of_2035.sum::<f64>()
    };
    let without = worst(&with("").unwrap());
    let waiting = worst(&with(TARIFF).unwrap());
    assert!(waiting > without * 1.05, "{waiting} against {without}");
}

#[test]
fn nobody_waiting_is_the_study_without_a_tariff() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let answer =
        |study: &Study| futures(&Street::new(demo::STREET, study).unwrap(), study, 1..=20, &options).unwrap();
    let none = with(&TARIFF.replace("share = 0.5", "share = 0.0")).unwrap();
    assert_eq!(answer(&none), answer(&with("").unwrap()));
}

#[test]
fn an_answer_under_a_tariff_says_so_with_source_and_date() {
    let study = with(TARIFF).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome =
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap();
    let text = gridplan_core::text::answer(&outcome);
    assert!(text.contains(
        "50 % of cars wait for a cheap window from 22:00, their starts spread over 0 min: Szenario, 2026-12."
    ));
    assert!(outcome.assumptions.iter().any(|a| a.text.en.contains("Heat pumps do not follow the tariff")));
}

#[test]
fn where_an_overload_breaks_first_the_weekly_test_is_said_to_judge_the_voltage_only() {
    let study = with(TARIFF).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome =
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap();
    let first = outcome.verdict.first_break.as_ref().unwrap();
    assert_eq!(first.limit, gridplan_core::Limit::Overload);
    let text = gridplan_core::text::answer(&outcome);
    assert!(text.contains("EN 50160's weekly test (it judges the voltage only), so "), "{text}");
}
