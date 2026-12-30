//! Costs follow from quantities and rates, decisions stay with the street, and neither draws a
//! future again.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use gridplan_core::area::{self, Area, AreaStreet, Period};
use gridplan_core::{Outcome, RunOptions, Street, Study, demo, restate, run, text};
use serde_json::{Value, json};

const DECISION: &str = "[decision]\nfix = \"Kabel und Trafo\"\nyear = 2033\n\
                        reason = \"<b>Trafo</b> wird erneuert\"\nby = \"Netzplanung\"\ndate = \"2026-12\"\n";

fn answer(grid: &str, study: &str) -> Outcome {
    let study = Study::from_toml(study).unwrap();
    run(&Street::new(grid, &study).unwrap(), &study, &RunOptions::default()).unwrap()
}

/// The demonstration with few years, to be quick.
fn short() -> String {
    demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2030, 2035]")
}

fn refused(study: &str) -> Vec<String> {
    let problems = Study::from_toml(study).unwrap_err();
    assert!(problems.iter().all(|p| p.message.de != p.message.en), "{problems:?}");
    problems.into_iter().map(|p| p.place.en).collect()
}

#[test]
fn another_price_name_source_or_decision_restates_to_what_a_calculation_gives() {
    let first = answer(demo::STREET, &short());
    let study = short()
        .replace("cable_m = 150", "cable_m = 80")
        .replace("name = \"Musterstraße\"", "name = \"Nebenweg\"")
        .replace("erfunden, nur zur Vorführung", "Regionalszenario")
        .replace("name = \"Kabel und Trafo\"", "name = \"Beides\"")
        + &DECISION.replace("Kabel und Trafo", "Beides");
    let calculated = json!(answer(demo::STREET, &study));
    let study = Study::from_toml(&study).unwrap();
    assert_eq!(study.question(), first.study.question());
    let mut restated = json!(first);
    restate(&mut restated, &study).unwrap();
    assert_eq!(restated, calculated);
    assert_ne!(json!(first)["fixes"][0]["price"], restated["fixes"][0]["price"]);

    // Whatever a future depends on is another question.
    for (from, to) in [
        ("accept = 0.10", "accept = 0.11"),
        ("seed = 1", "seed = 2"),
        ("2045 = 0.80", "2045 = 0.81"),
        ("second_cable = 0.65", "second_cable = 0.7"),
        ("{ 400 = 30000 }", "{ 400 = 30000, 630 = 40000 }"),
        ("2124 = 6", "2124 = 5"),
        ("min = 0.90", "min = 0.91"),
        ("limit_14a = true", "regulated_voltage = 1.0"),
    ] {
        let other = Study::from_toml(&short().replace(from, to)).unwrap();
        assert_ne!(other.question(), first.study.question(), "{to}");
    }
    assert!(restate(&mut json!({"verdict": 1}), &study).is_none());
}

#[test]
fn another_price_or_name_of_a_fix_reaches_the_answers_to_requests() {
    let asked = "\n[[request]]\nname = \"Ladepunkt\"\nnode = 124\nkw = 40\nkind = \"load\"\nyear = 2035\n";
    let first = answer(demo::STREET, &(short() + asked));
    let study = short()
        .replace("cable_m = 150", "cable_m = 80")
        .replace("name = \"Kabel und Trafo\"", "name = \"Beides\"")
        + asked;
    let calculated = answer(demo::STREET, &study);
    let ways = calculated.offers[0].ways.as_ref().unwrap();
    assert!(ways.iter().any(|way| way.fix == "Beides"), "{ways:?}");
    let mut restated = json!(first);
    restate(&mut restated, &Study::from_toml(&study).unwrap()).unwrap();
    assert_eq!(restated, json!(calculated));
}

#[test]
fn a_cost_needs_every_figure_and_an_own_one_counts_before_the_rates() {
    let outcome = answer(demo::STREET, &short());
    let eur = |index: usize| outcome.fixes[index].price.as_ref().map(|price| price.eur);
    assert_eq!([eur(0), eur(1), eur(2), eur(3)], [Some(48_000.0), Some(37_500.0), Some(78_000.0), None]);
    assert!(outcome.fixes.iter().all(|fixed| fixed.missing.is_none()), "§ 14a builds nothing");

    // A size without a rate, and a size whose fix states its own cost.
    let own = "transformer_kva = 400\nregulated_voltage = 1.02\ncost = { eur = 9, source = \"Angebot\", date = \"2026-12\" }";
    let study = short().replace("{ 400 = 30000 }", "{ 630 = 30000 }").replacen(
        "transformer_steps = 1\nregulated_voltage = 1.02",
        own,
        1,
    );
    let study = study.replace("transformer_steps = 1", "transformer_kva = 400");
    let outcome = answer(demo::STREET, &study);
    assert_eq!(outcome.fixes[1].price.as_ref().unwrap().transformer_eur, Some(9.0));
    assert!(outcome.fixes[2].price.is_none());
    assert!(outcome.fixes[2].missing.as_ref().unwrap().text.de.contains("für 400 kVA"));
    assert!(text::answer(&outcome).contains("the rate for 400 kVA"), "{}", text::answer(&outcome));

    let places = refused(
        &short()
            .replace("cable_m = 150", "cable_m = -1")
            .replace("{ 400 = 30000 }", "{ big = 1 }")
            .replace("source = \"Agora", "source = \"\\u001bAgora"),
    );
    assert_eq!(places, ["prices.cable_m", "prices.transformer", "prices.source"]);
}

#[test]
fn rates_are_taken_over_and_a_decision_never_is() {
    let other = short() + DECISION;
    let text = "name = \"b\"\ngrid = \"b.json\"\nlike = \"a.toml\"\n";
    let study = Study::from_toml_like(text, &other).unwrap();
    assert_eq!(study.prices, Study::from_toml(&other).unwrap().prices);
    assert!(study.decision.is_none() && study.fix.len() == 4);
    let own = format!("{text}[prices]\ncable_m = 1\nsource = \"own\"\ndate = \"2026-12\"\n");
    let own = Study::from_toml_like(&own, &other).unwrap().prices.unwrap();
    assert_eq!((own.cable_m, own.transformer.len()), (Some(1.0), 0));
    // Without sizes a larger transformer does nothing; the street is answered all the same.
    let mut study = study;
    study.prices = Some(own);
    let street = gridplan_core::Street::new(demo::STREET, &study).unwrap();
    let laid = gridplan_core::lay(&street, &study, 1, &RunOptions::default()).unwrap();
    assert!(laid.street.unwrap_err().en.contains("no size above"));
}

#[test]
fn a_decision_is_checked_and_says_what_it_does_not_achieve() {
    let answered = answer(demo::STREET, &(short() + DECISION));
    let said = text::answer(&answered);
    assert!(
        said.contains("Decided: Kabel und Trafo, in service from 2033, to be started by 2031-01."),
        "{said}"
    );
    assert!(said.starts_with("Holds until 2030."), "the street as it is stays the first sentence");
    let late = DECISION.replace("2033", "2040").replace("Kabel und Trafo", "Steuerung nach § 14a");
    let said = text::answer(&answer(demo::STREET, &(short() + &late)));
    assert!(said.contains("The street breaks in 2035, before it is in service."), "{said}");
    assert!(said.contains("It is a bridge; the duty to reinforce stays."), "{said}");

    for (from, to, place) in [
        ("Kabel und Trafo", "Something", "decision.fix"),
        ("2033", "33", "decision.year"),
        ("<b>Trafo</b> wird erneuert", "", "decision.reason"),
        ("wird erneuert", "a\\nb", "decision.reason"),
        ("Netzplanung", &"x".repeat(61), "decision.by"),
        ("2026-12", "now", "decision.date"),
    ] {
        assert_eq!(refused(&(short() + &DECISION.replace(from, to))), [place]);
    }
}

#[test]
fn the_periods_add_up_to_the_streets_and_count_what_is_missing() {
    let mut unknown: Value = serde_json::from_str(demo::STREET).unwrap();
    for line in unknown["lines"].as_array_mut().unwrap() {
        line.as_object_mut().unwrap().remove("length_m");
    }
    let named =
        |fix: &str, year: &str| short() + &DECISION.replace("Kabel und Trafo", fix).replace("2033", year);
    let cable = "Zweites Kabel";
    let streets = [
        ("a.toml", answer(demo::STREET, &short())),
        ("b.toml", answer(demo::STREET, &named("Kabel und Trafo", "2029"))),
        ("c.toml", answer(&unknown.to_string(), &named(cable, "2035"))),
        ("d.toml", answer(demo::STREET, &named("Regelbarer Trafo", "2050"))),
        ("e.toml", answer(demo::STREET, short().split("[[fix]]").next().unwrap())),
    ]
    .map(|(file, outcome)| AreaStreet::of(file, &json!(outcome)).unwrap());
    let area = Area::new("test", streets.into(), Vec::new());
    let plan = |file: &str| area.streets.iter().find(|s| s.file == file).unwrap().plan.clone();
    assert!(!plan("a.toml").unwrap().decided && plan("b.toml").unwrap().decided && plan("e.toml").is_none());

    let spans: Vec<_> = area.build.iter().map(|p| (p.from, p.to, p.streets, p.decided, p.open)).collect();
    assert_eq!(
        spans,
        [(None, Some(2030), 1, 1, 0), (Some(2031), Some(2035), 2, 1, 1), (Some(2036), None, 1, 1, 0)]
    );
    assert_eq!((area.build[1].no_length, area.build[1].no_cost), (1, 1));
    assert_eq!(area.build[2].regulated, 1);
    assert_eq!([area.period(2026), area.period(2031), area.period(2036)], [Some(2030), Some(2035), None]);

    // Kind by kind, periods and streets say the same.
    let plans: Vec<_> = area.streets.iter().filter_map(|s| s.plan.as_ref()).collect();
    let sum = |of: fn(&Period) -> f64| area.build.iter().map(of).sum::<f64>();
    let eur: f64 = plans.iter().filter_map(|p| p.price.as_ref()).map(|p| p.eur).sum();
    assert_eq!(sum(Period::eur), eur);
    assert_eq!(sum(|p| p.cable_m), plans.iter().filter_map(|p| p.work.cable_m).sum::<f64>());
    let stations = sum(|p| f64::from(p.transformers.values().sum::<u32>()));
    assert_eq!(stations as usize, plans.iter().filter(|p| p.work.transformer_kva.is_some()).count());

    let said = area::text(&area);
    for gap in ["1 street with a cable of unknown length", "1 street with a measure of unknown cost"] {
        assert!(said.contains(gap), "{said}");
    }
    assert!(said.contains("1 street that breaks without a measure of known cost"), "{said}");
}

#[test]
fn a_fix_named_like_a_formula_stays_text_in_the_table() {
    let study = short().replace("name = \"Kabel und Trafo\"", "name = \"=1+1\"")
        + &DECISION.replace("Kabel und Trafo", "=1+1");
    let street = AreaStreet::of("a.toml", &json!(answer(demo::STREET, &study))).unwrap();
    let table = area::table(&Area::new("test", vec![street], Vec::new()));
    assert!(table.contains(";\"'=1+1\";yes;2033;2031-01;2035;320;400;;;48000;30000;78000;"), "{table}");
}

#[test]
fn where_no_fix_lasts_the_one_that_holds_longest_is_named_and_counted() {
    // Without "Kabel und Trafo", no fix holds to 2045: the second cable holds longest.
    let study = demo::STUDY
        .replace("[[fix]]\nname = \"Kabel und Trafo\"\nsecond_cable = 0.65\ntransformer_steps = 1\n", "");
    let study = study.split("\n[decision]").next().unwrap().to_string();
    let outcome = answer(demo::STREET, &study);
    assert_eq!(outcome.cheapest, None);
    assert_eq!(outcome.longest.as_deref(), Some("Zweites Kabel"));
    let said = text::answer(&outcome);
    assert!(
        said.contains("Longest: Zweites Kabel until 2035, 48,000 EUR; after that it needs more."),
        "{said}"
    );
    let street = AreaStreet::of("a.toml", &json!(outcome)).unwrap();
    let plan = street.plan.unwrap();
    assert_eq!((plan.name.as_str(), plan.until, plan.ends), ("Zweites Kabel", Some(2035), true));
    assert_eq!(plan.price.unwrap().eur, 48_000.0);
    // With a fix that lasts, the cheapest is named and none is the longest.
    assert_eq!(answer(demo::STREET, demo::STUDY.split("\n[decision]").next().unwrap()).longest, None);
}

#[test]
fn a_tariff_or_four_wire_variant_is_named_among_other_assumptions() {
    let tariff =
        "\n[tariff]\nshare = 0.5\nfrom = \"22:00\"\nspread = 0\nsource = \"Szenario\"\ndate = \"2026-12\"\n";
    let four = "\n[cable]\nneutral = 1.0\nsource = \"NAYY\"\ndate = \"2026-12\"\n\n[earthing]\ncustomer_ohm = 10\nsource = \"Fundamenterder\"\ndate = \"2026-12\"\n";
    let base = short().split("[[fix]]").next().unwrap().to_string();
    let streets: Vec<AreaStreet> = [
        ("a.toml", String::new()),
        ("b.toml", String::new()),
        ("tariff.toml", tariff.into()),
        ("four.toml", four.into()),
    ]
    .iter()
    .map(|(file, added)| {
        AreaStreet::of(file, &json!(answer(demo::STREET, &format!("{base}{added}")))).unwrap()
    })
    .collect();
    let area = Area::new("test", streets, Vec::new());
    let mut others = area.others.clone();
    others.sort();
    assert_eq!(others, ["four.toml", "tariff.toml"]);
}
