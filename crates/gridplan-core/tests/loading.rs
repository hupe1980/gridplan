//! The loading a transformer and a cable may carry: stated, checked, asked, and judged against.
#![allow(clippy::unwrap_used)]

use gridplan_core::{RunOptions, Street, Study, demo, futures};

const LOADING: &str =
    "\n[loading]\ntransformer = 1.2\ncable = 1.0\nsource = \"Betriebsanweisung\"\ndate = \"2026-12\"\n";

fn with(added: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    Study::from_toml(&format!("{}{added}", demo::STUDY.split("[[fix]]").next().unwrap()))
}

fn places(added: &str) -> Vec<String> {
    with(added).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

#[test]
fn a_limit_out_of_range_is_refused_by_its_field() {
    assert_eq!(places(&LOADING.replace("= 1.2", "= 120")), ["loading.transformer"]);
    assert_eq!(places(&LOADING.replace("cable = 1.0", "cable = 0.4")), ["loading.cable"]);
    assert_eq!(places(&LOADING.replace("\"Betriebsanweisung\"", "\"\"")), ["loading.source"]);
    assert!(with(LOADING).is_ok());
}

#[test]
fn the_limits_are_asked_the_source_is_not_and_a_study_takes_them_from_the_one_it_follows() {
    let question = |added: &str| with(added).unwrap().question();
    let base = question(LOADING);
    assert_ne!(base, question(""));
    assert_ne!(base, question(&LOADING.replace("= 1.2", "= 1.3")));
    assert_eq!(base, question(&LOADING.replace("Betriebsanweisung", "Netzplanung")));
    let other = format!("{}{LOADING}", demo::STUDY.split("[[fix]]").next().unwrap());
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    assert_eq!(Study::from_toml_like(own, &other).unwrap().loading.unwrap().transformer, 1.2);
}

#[test]
fn a_transformer_allowed_more_breaks_less_and_the_rest_stays() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let broken = |study: &Study| {
        let street = Street::new(demo::STREET, study).unwrap();
        let found = futures(&street, study, 1..=100, &options).unwrap();
        found.into_iter().filter(|f| !f.broken.is_empty()).map(|f| (f.future, f.year)).collect::<Vec<_>>()
    };
    let (strict, cyclic) = (broken(&with("").unwrap()), broken(&with(LOADING).unwrap()));
    assert!(cyclic.len() < strict.len(), "{} against {}", cyclic.len(), strict.len());
    assert!(cyclic.iter().all(|f| strict.contains(f)), "a higher limit breaks nothing new");
}

#[test]
fn the_chosen_moments_judge_stated_limits_like_all_of_them() {
    // A transformer allowed less than its cables makes it the one nearest its limit.
    for limits in [LOADING.to_string(), LOADING.replace("= 1.2", "= 0.8")] {
        let study = with(&limits).unwrap();
        let street = Street::new(demo::STREET, &study).unwrap();
        let of = |every_step| {
            let found = futures(&street, &study, 1..=40, &RunOptions { threads: None, every_step }).unwrap();
            found.into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>()
        };
        assert_eq!(of(false), of(true), "{limits}");
    }
}

#[test]
fn the_answer_names_the_limits() {
    let study = with(LOADING).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome =
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap();
    let answer = gridplan_core::text::answer(&outcome);
    assert!(
        answer.contains(
            "Loading allowed: transformers 120 %, cables 100 % of their rating: Betriebsanweisung, 2026-12."
        ),
        "{answer}"
    );
}
