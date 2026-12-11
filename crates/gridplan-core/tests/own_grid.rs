//! A grid as a planning tool exports it: no zero-sequence values, generators, known devices and
//! loads that are no homes.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{RunOptions, Season, Street, Study, demo, futures, run, starter, text};
use serde_json::{Value, json};

const CABLE: &str = "[cable]\nneutral = 1.0\nsource = \"cable register\"\ndate = \"2026-11\"\n\n[voltage]";

fn study(change: impl Fn(String) -> String) -> Study {
    let text = demo::STUDY.split("[[fix]]").next().unwrap().to_owned();
    Study::from_toml(&change(text)).unwrap()
}

fn grid() -> Value {
    serde_json::from_str(demo::STREET).unwrap()
}

fn without_zero_sequence() -> Value {
    let mut grid = grid();
    for line in grid["lines"].as_array_mut().unwrap() {
        line["sequence"]["r0_ohm"] = Value::Null;
        line["sequence"].as_object_mut().unwrap().remove("x0_ohm");
    }
    grid
}

fn with_generator(node: i64, kw: f64) -> Value {
    let mut grid = grid();
    grid["generators"] = json!([{"id": 9001, "node": node, "p_w": kw * 1e3}]);
    grid
}

fn lowest(street: &Street, study: &Study) -> Vec<(u32, f64)> {
    let found = futures(street, study, 1..=5, &RunOptions::default()).unwrap();
    found.iter().map(|f| (f.solar, f.lowest.unwrap().value)).collect()
}

#[test]
fn missing_zero_sequence_values_are_refused_with_what_to_write() {
    let problems = Street::new(&without_zero_sequence().to_string(), &study(|s| s)).unwrap_err();
    let [problem] = problems.as_slice() else { panic!("{problems:?}") };
    assert!(problem.message.en.contains("50 cables") && problem.message.en.contains("[cable]"), "{problem}");
    // What the refusal tells to write is accepted.
    let advice = problem.message.en.split_once("\n\n").unwrap().1;
    let told = study(|s| s.replace("[voltage]", &format!("{advice}\n\n[voltage]")));
    Street::new(&without_zero_sequence().to_string(), &told).unwrap();
}

#[test]
fn a_full_neutral_gives_four_times_the_positive_sequence() {
    let stated = study(|s| s.replace("[voltage]", CABLE));
    let filled = Street::new(&without_zero_sequence().to_string(), &stated).unwrap();
    assert_eq!(filled.filled.len(), 50);
    let given = Street::new(demo::STREET, &stated).unwrap();
    assert!(given.filled.is_empty(), "the file's values win");
    for (a, b) in lowest(&filled, &stated).iter().zip(lowest(&given, &stated)) {
        assert!((a.1 - b.1).abs() < 1e-6, "{a:?} {b:?}");
    }
    let outcome = run(&filled, &stated, &RunOptions::default()).unwrap();
    assert!(outcome.assumptions.iter().any(|a| a.source.en.contains("60909-2")));
    assert!(text::answer(&outcome).contains("cable register"), "{}", text::answer(&outcome));

    // A thinner neutral lowers the voltage.
    let half = study(|s| s.replace("[voltage]", &CABLE.replace("1.0", "0.5")));
    let thin = Street::new(&without_zero_sequence().to_string(), &half).unwrap();
    assert!(lowest(&thin, &half)[0].1 < lowest(&given, &half)[0].1 - 0.001);
}

#[test]
fn a_generator_feeds_in_with_the_sun_only() {
    let study = study(|s| s);
    let [with, without] = [with_generator(120, 60.0), grid()]
        .map(|grid| Street::new(&grid.to_string(), &study).unwrap())
        .map(|street| futures(&street, &study, 1..=10, &RunOptions::default()).unwrap());
    let cold = |f: &gridplan_core::Finding| f.lowest.unwrap().at.season == Season::Winter;
    let both = with.iter().zip(&without).filter(|(a, b)| a.year == 2026 && cold(a) && cold(b));
    assert!(both.clone().count() >= 8);
    for (with, without) in both {
        let near = (with.lowest.unwrap().value - without.lowest.unwrap().value).abs();
        assert!(near < 1e-9, "{with:?}\n{without:?}");
        assert!(with.highest.unwrap().value > without.highest.unwrap().value + 0.01);
    }
    let fixed = self::study(|s| s.replace("count =", "fixed = [9001]\ncount ="));
    let constant = Street::new(&with_generator(110, 60.0).to_string(), &fixed).unwrap();
    assert_eq!(constant.roofs(), 0);
    assert!(lowest(&constant, &fixed)[0].1 > without[0].lowest.unwrap().value);
}

#[test]
fn an_exported_moment_holds_the_solar_system_as_a_generator() {
    let study = study(|s| s);
    let street = Street::new(&with_generator(110, 60.0).to_string(), &study).unwrap();
    let finding = &futures(&street, &study, 1..=1, &RunOptions::default()).unwrap()[0];
    let model = gridplan_core::snapshot(&street, &study, finding, finding.highest.unwrap().at).unwrap();
    let solved = gridflow::Grid::new(model.clone()).unwrap();
    let options = gridflow::Options { symmetry: gridflow::Symmetry::Asymmetric, ..Default::default() };
    let voltage = solved.solve(&options).unwrap().nodes().u_pu().into_iter().fold(0.0, f64::max);
    assert_eq!(model.generators.len(), 1);
    assert!((voltage - finding.highest.unwrap().value).abs() < 1e-6, "{voltage}");
}

#[test]
fn the_chosen_moments_judge_like_all_with_generators_and_a_fixed_load() {
    let mut grid = with_generator(110, 80.0);
    grid["loads"][3]["p_w"] = json!(20_000.0);
    let study = study(|s| s.replace("count =", "fixed = [2104]\ncount ="));
    let street = Street::new(&grid.to_string(), &study).unwrap();
    let of = |every_step| {
        let found = futures(&street, &study, 1..=40, &RunOptions { threads: None, every_step }).unwrap();
        found.into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>()
    };
    assert_eq!(of(false), of(true));
}

#[test]
fn known_devices_are_in_every_future_and_part_of_the_share() {
    let mut study = study(|s| {
        s.replace("count = { 2124 = 6 }", "count = { 2124 = 6 }\nknown.heat_pump = [2101, 2124, 2124]")
    });
    study.growth.solar.share = [("2026".into(), 0.5)].into();
    study.growth.heat_pump.share = [("2026".into(), 0.0), ("2045".into(), 0.4)].into();
    study.years = vec![2026, 2045];
    let street = Street::new(&with_generator(110, 5.0).to_string(), &study).unwrap();
    let found = futures(&street, &study, 1..=1000, &RunOptions::default()).unwrap();
    assert!(found.iter().filter(|f| f.year == 2026).all(|f| f.heat_pumps == 3));
    let homes = f64::from(street.homes());
    let mean = |year, of: fn(&gridplan_core::Finding) -> u32| {
        let year = found.iter().filter(|f| f.year == year);
        year.map(|f| f64::from(of(f))).sum::<f64>() / 1000.0 / homes
    };
    assert!((mean(2045, |f| f.heat_pumps) - 0.4).abs() < 0.01);
    assert!((mean(2026, |f| f.solar) - 0.5).abs() < 0.01);
    // Three known ones, and the study states none for 2026.
    assert!(street.hints.iter().any(|h| h.text.en.contains("have a heat pump today")), "{:?}", street.hints);
}

#[test]
fn a_statement_about_a_home_that_is_none_is_refused() {
    for (known, found) in [
        ("known.car = [1]", "no load with homes"),
        ("known.car = [2101, 2101]", "more homes than it has"),
        ("known.solar = [2110]", "counts already"),
    ] {
        let study = study(|s| s.replace("count = { 2124 = 6 }", known));
        let problems = Street::new(&with_generator(110, 5.0).to_string(), &study).unwrap_err();
        assert!(problems[0].message.en.contains(found), "{problems:?}");
    }
}

#[test]
fn a_load_far_above_the_others_is_named_until_the_study_explains_it() {
    let mut grid = grid();
    for (n, load) in grid["loads"].as_array_mut().unwrap().iter_mut().enumerate() {
        load["p_w"] = json!(if n == 4 { 16_000.0 } else { 4_000.0 });
    }
    let large = |study: &Study| {
        let street = Street::new(&grid.to_string(), study).unwrap();
        street.hints.iter().find(|h| h.text.en.contains("three times")).map(|h| h.elements.clone())
    };
    assert_eq!(large(&study(|s| s)), Some(vec![2105]));
    assert_eq!(large(&study(|s| s.replace("2124 = 6", "2124 = 6, 2105 = 4"))), None);
    assert_eq!(large(&study(|s| s.replace("count =", "fixed = [2105]\ncount ="))), None);
}

#[test]
fn a_starter_is_open_where_the_planner_decides() {
    let name = "a \"street\"\n[growth]\\.json";
    let mut grid = without_zero_sequence();
    grid["generators"] = with_generator(110, 5.0)["generators"].clone();
    let text = starter(&grid.to_string(), name, &[2026, 2035]).unwrap();
    assert!(text.contains("solar systems: 9001"), "{text}");
    let problems = Study::from_toml(&text).unwrap_err();
    let places: Vec<&str> = problems.iter().map(|p| p.place.en.as_str()).collect();
    for place in
        ["accept", "cable.source", "growth.heat_pump.share", "growth.car.source", "growth.solar.date"]
    {
        assert!(places.contains(&place), "{places:?}");
    }
    let filled = text
        .replace("accept = 0.0", "accept = 0.1")
        .replace("share = { }", "share = { 2030 = 0.5 }")
        .replace("source = \"\"", "source = \"mine\"")
        .replace("date = \"\"", "date = \"2026-12\"");
    let study = Study::from_toml(&filled).unwrap();
    assert_eq!(study.grid, name.replace('\n', " "));
    Street::new(&grid.to_string(), &study).unwrap();

    let sound = starter(demo::STREET, "street.json", &[2026]).unwrap();
    assert!(!sound.contains("[cable]") && !sound.contains("solar systems:"), "{sound}");
}
