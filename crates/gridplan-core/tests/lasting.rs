//! How long a limit stays broken: calculated at every step, and the same however it is run.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Limit, RunOptions, SAMPLE, Street, Study, demo, futures, lasting, measure, run};

fn demo() -> (Street, Study) {
    let study = Study::from_toml(demo::STUDY).unwrap();
    (Street::new(demo::STREET, &study).unwrap(), study)
}

fn threads(n: usize) -> RunOptions {
    RunOptions { threads: Some(n), ..RunOptions::default() }
}

#[test]
fn a_measure_breaks_what_a_judgement_at_every_step_breaks() {
    let (street, study) = demo();
    let every = RunOptions { every_step: true, ..threads(4) };
    for finding in futures(&street, &study, 1..=12, &every).unwrap() {
        let measured = measure(&street, &study, finding.future, finding.year, &threads(4)).unwrap().unwrap();
        let mut limits: Vec<Limit> = measured.spells.iter().map(|s| s.limit).collect();
        let mut broken = finding.broken.clone();
        limits.sort_unstable();
        broken.sort_unstable();
        assert_eq!(limits, broken, "future {} in {}", finding.future, finding.year);
        for spell in &measured.spells {
            assert!(spell.minutes % 10 == 0 && spell.longest % 10 == 0 && spell.longest <= spell.minutes);
            assert!(spell.longest >= 10);
        }
        assert!((0.0..=1.0).contains(&measured.within));
    }
}

#[test]
fn the_first_break_is_measured_on_a_bounded_sample_the_same_on_any_number_of_threads() {
    let (street, study) = demo();
    let outcome = run(&street, &study, &threads(4)).unwrap();
    let lasting = outcome.lasting.clone().unwrap();
    assert_eq!(Some(lasting.year), outcome.verdict.first_break.as_ref().map(|f| f.year));
    assert_eq!(lasting.futures as usize, SAMPLE);
    assert!(lasting.longest[0] >= 10 && lasting.longest[0] <= lasting.longest[1]);
    assert!(lasting.en50160 <= lasting.futures);
    // 20 of 20 pass: all broken futures would, 83 % at least (Clopper-Pearson: 0.025^(1/20)).
    if lasting.en50160 == lasting.futures {
        assert!((lasting.passing[0] - 0.831_566).abs() < 1e-5, "{:?}", lasting.passing);
        assert!((lasting.passing[1] - 1.0).abs() < 1e-9);
    }
    assert!(lasting.passing[0] <= f64::from(lasting.en50160) / f64::from(lasting.futures));
    let again =
        gridplan_core::lasting(&street, &study, &outcome.verdict, &outcome.findings, &threads(1)).unwrap();
    assert_eq!(again, Some(lasting));
}

#[test]
fn a_street_that_holds_has_nothing_to_measure() {
    let mut study = Study::from_toml(demo::STUDY).unwrap();
    for device in [&mut study.growth.heat_pump, &mut study.growth.car, &mut study.growth.solar] {
        device.share.values_mut().for_each(|share| *share = 0.0);
    }
    let street = Street::new(demo::STREET, &study).unwrap();
    let found = futures(&street, &study, 1..=100, &threads(4)).unwrap();
    let verdict = gridplan_core::Verdict::of(&found, &study.years, study.accept);
    assert!(verdict.first_break.is_none());
    assert_eq!(lasting(&street, &study, &verdict, &found, &threads(4)).unwrap(), None);
}

#[test]
fn a_year_the_study_does_not_have_is_none() {
    let (street, study) = demo();
    assert_eq!(measure(&street, &study, 1, 2031, &threads(1)).unwrap(), None);
}
