//! Medium voltage by season: stated, checked, asked, and calculated as it is screened.
#![allow(clippy::unwrap_used)]

use gridplan_core::{RunOptions, Street, Study, demo, futures};

const MV: &str =
    "\n[medium_voltage]\nwinter = 0.99\nsummer = 1.03\nsource = \"Netzleitstelle\"\ndate = \"2026-12\"\n";

fn with(added: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    Study::from_toml(&format!("{}{added}", demo::STUDY.split("[[fix]]").next().unwrap()))
}

fn places(added: &str) -> Vec<String> {
    with(added).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

fn broken(study: &Study, every_step: bool) -> Vec<(u32, u16, Vec<gridplan_core::Limit>)> {
    let street = Street::new(demo::STREET, study).unwrap();
    let found = futures(&street, study, 1..=40, &RunOptions { threads: None, every_step }).unwrap();
    found.into_iter().map(|f| (f.future, f.year, f.broken)).collect()
}

#[test]
fn a_medium_voltage_out_of_range_is_refused_by_its_field() {
    assert_eq!(places(&MV.replace("0.99", "99")), ["medium_voltage.winter"]);
    assert_eq!(places(&MV.replace("1.03", "1.2")), ["medium_voltage.summer"]);
    assert_eq!(places(&MV.replace("\"Netzleitstelle\"", "\"\"")), ["medium_voltage.source"]);
    assert!(with(MV).is_ok());
}

#[test]
fn it_is_asked_without_its_source_and_taken_from_the_study_followed() {
    let question = |added: &str| with(added).unwrap().question();
    assert_ne!(question(MV), question(""));
    assert_ne!(question(MV), question(&MV.replace("0.99", "1.00")));
    assert_eq!(question(MV), question(&MV.replace("Netzleitstelle", "Messung")));
    let other = format!("{}{MV}", demo::STUDY.split("[[fix]]").next().unwrap());
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    assert_eq!(Study::from_toml_like(own, &other).unwrap().medium_voltage.unwrap().winter, 0.99);
}

#[test]
fn the_file_s_own_voltage_stated_changes_nothing() {
    // The demonstration's source is at 1.01.
    let same = MV.replace("0.99", "1.01").replace("1.03", "1.01");
    assert_eq!(broken(&with(&same).unwrap(), false), broken(&with("").unwrap(), false));
}

#[test]
fn a_lower_winter_breaks_more_and_the_chosen_moments_judge_it_like_all_of_them() {
    let study = with(MV).unwrap();
    let screened = broken(&study, false);
    assert_eq!(screened, broken(&study, true));
    let count =
        |found: &[(u32, u16, Vec<gridplan_core::Limit>)]| found.iter().filter(|f| !f.2.is_empty()).count();
    assert!(count(&screened) > count(&broken(&with("").unwrap(), false)));
}

#[test]
fn the_answer_names_it_and_without_it_the_assumption_says_it_stays() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let answered = |study: &Study| {
        gridplan_core::run(&Street::new(demo::STREET, study).unwrap(), study, &options).unwrap()
    };
    let stated = answered(&with(MV).unwrap());
    let said = gridplan_core::text::answer(&stated);
    assert!(
        said.contains(
            "Medium voltage: 99.0 % on the cold days, 103.0 % on the clear day: Netzleitstelle, 2026-12."
        ),
        "{said}"
    );
    let fixed = |o: &gridplan_core::Outcome| {
        o.assumptions.iter().any(|a| a.text.en.starts_with("Medium voltage stays"))
    };
    assert!(!fixed(&stated));
    assert!(fixed(&answered(&with("").unwrap())));
}

#[test]
fn a_regulated_transformer_under_seasonal_medium_voltage_is_screened_as_it_is_judged() {
    let study = Study { fix: Study::from_toml(demo::STUDY).unwrap().fix, ..with(MV).unwrap() };
    let regulated = study.fix.iter().position(|f| f.regulated_voltage.is_some()).unwrap();
    let street = Street::new(demo::STREET, &study)
        .unwrap()
        .with_fix(&study, regulated, &gridplan_core::Rules::default())
        .unwrap();
    let of = |every_step| {
        let found = futures(&street, &study, 1..=40, &RunOptions { threads: None, every_step }).unwrap();
        found.into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>()
    };
    assert_eq!(of(false), of(true));
}
