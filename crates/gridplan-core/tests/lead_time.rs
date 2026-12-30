//! When work has to begin: the longest lead time of what is built, before the year in service.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use gridplan_core::area::{self, Area, AreaStreet, Plan};
use gridplan_core::{Outcome, RunOptions, Street, Study, demo, restate, run, text};
use serde_json::json;

fn answer(study: &str) -> Outcome {
    let study = Study::from_toml(study).unwrap();
    run(&Street::new(demo::STREET, &study).unwrap(), &study, &RunOptions::default()).unwrap()
}

/// The demonstration with two years, a decision for `fix` in 2033 and these lead times.
fn study(fix: &str, times: &str) -> String {
    let (before, after) = demo::STUDY.split_once("[lead_time]").unwrap();
    let (_, after) = after.split_once("\n\n").unwrap();
    let short =
        format!("{before}{after}").replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2030, 2035]");
    let times = if times.is_empty() { String::new() } else { format!("{times}\n") };
    format!(
        "{short}\n[decision]\nfix = \"{fix}\"\nyear = 2033\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n{times}"
    )
}

fn times(parts: &str) -> String {
    format!("[lead_time]\n{parts}\nsource = \"Rahmenvertrag\"\ndate = \"2026-12\"")
}

fn street(file: &str, study: &str) -> AreaStreet {
    AreaStreet::of(file, &json!(answer(study))).unwrap()
}

#[test]
fn a_start_needs_the_lead_time_of_every_part() {
    let both = times("cable = 18\ntransformer = 30");
    let of = |fix: &str, times: &str| {
        let street = street("a.toml", &study(fix, times));
        let entries: Vec<String> = street.missing.iter().map(|what| what.entry.clone()).collect();
        (street.plan.unwrap().start, entries)
    };
    // January 2033 less 18, 30 and again 30 months.
    assert_eq!(of("Zweites Kabel", &both), (Some("2031-07".into()), vec![]));
    assert_eq!(of("Regelbarer Trafo", &both), (Some("2030-07".into()), vec![]));
    assert_eq!(of("Kabel und Trafo", &both), (Some("2030-07".into()), vec![]));
    // Twelve months are the January before, none is the month itself.
    assert_eq!(of("Zweites Kabel", &times("cable = 12")).0.unwrap(), "2032-01");
    assert_eq!(of("Zweites Kabel", &times("cable = 0")).0.unwrap(), "2033-01");
    // One part is not enough for two.
    assert_eq!(of("Kabel und Trafo", &times("transformer = 30")), (None, vec!["lead_time.cable".into()]));
    assert_eq!(of("Kabel und Trafo", ""), (None, vec!["lead_time".into()]));
    // What builds nothing has no start and misses none.
    assert_eq!(of("Steuerung nach § 14a", ""), (None, vec![]));
}

#[test]
fn another_lead_time_restates_to_what_a_calculation_gives() {
    let first = answer(&study("Kabel und Trafo", &times("cable = 18\ntransformer = 30")));
    for changed in [times("cable = 40\ntransformer = 30"), times("cable = 40"), String::new()] {
        let calculated = answer(&study("Kabel und Trafo", &changed));
        assert_eq!(calculated.study.question(), first.study.question());
        let mut restated = json!(first);
        restate(&mut restated, &calculated.study).unwrap();
        assert_eq!(restated, json!(calculated));
    }
    let said = text::answer(&first);
    assert!(said.contains("in service from 2033, to be started by 2030-07."), "{said}");
    assert!(said.contains("To be in service from 2035, start by 2033-07."), "{said}");
}

#[test]
fn the_years_of_the_start_add_up_to_the_plans() {
    let both = times("cable = 18\ntransformer = 30");
    let undecided = study("Zweites Kabel", &both);
    let undecided = undecided.split("\n[decision]").next().unwrap().to_owned() + "\n" + &both;
    let streets = vec![
        street("a.toml", &study("Zweites Kabel", &both)),
        street("b.toml", &study("Regelbarer Trafo", &both)),
        street("c.toml", &undecided),
        street("d.toml", &study("Kabel und Trafo", &times("cable = 18"))),
        street("e.toml", &study("Steuerung nach § 14a", &both)),
    ];
    let area = Area::new("test", streets, Vec::new());
    let found: Vec<_> = area.starts.iter().map(|s| (s.year, s.streets, s.decided, s.eur)).collect();
    let undecided = area.streets.iter().find(|s| s.file == "c.toml").unwrap().plan.clone().unwrap();
    assert_eq!(undecided.start_year(), Some(2033));
    assert_eq!(
        found,
        [
            (Some(2030), 1, 1, 37_500.0),
            (Some(2031), 1, 1, 48_000.0),
            (Some(2033), 1, 0, undecided.price.unwrap().eur),
            (None, 1, 1, 78_000.0)
        ]
    );
    let plans = area.streets.iter().filter_map(|s| s.plan.as_ref()).filter(|p: &&Plan| p.work.builds());
    assert_eq!(area.starts.iter().map(|s| s.streets).sum::<u32>(), plans.count() as u32);
    let said = area::text(&area);
    assert!(said.contains("When work has to begin") && said.contains("\n  unknown "), "{said}");
    assert!(area::table(&area).contains(";yes;2033;2031-07;"), "{}", area::table(&area));
}

#[test]
fn lead_times_are_checked_and_followed() {
    let refused = |times: &str| {
        let problems = Study::from_toml(&study("Zweites Kabel", times)).unwrap_err();
        assert!(problems.iter().all(|p| p.message.de != p.message.en), "{problems:?}");
        problems.into_iter().map(|p| p.place.en).collect::<Vec<_>>()
    };
    assert_eq!(refused(&times("cable = 241")), ["lead_time.cable"]);
    assert_eq!(refused(&times("")), ["lead_time"]);
    assert_eq!(refused(&times("cable = 1").replace("Rahmenvertrag", " ")), ["lead_time.source"]);
    assert_eq!(refused(&times("transformer = -1")).len(), 1);

    let other = study("Zweites Kabel", &times("cable = 240"));
    let follows = "name = \"b\"\ngrid = \"b.json\"\nlike = \"a.toml\"\n";
    let followed = Study::from_toml_like(follows, &other).unwrap();
    assert_eq!(followed.lead_time.unwrap().cable, Some(240));
    let own = format!("{follows}{}\n", times("cable = 3"));
    assert_eq!(Study::from_toml_like(&own, &other).unwrap().lead_time.unwrap().cable, Some(3));
}
