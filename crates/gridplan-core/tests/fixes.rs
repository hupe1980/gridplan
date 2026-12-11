//! Fixes change the street, not the futures, and are never praised for what they do not do.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{
    Finding, Laid, Limit, Outcome, RunOptions, Street, Study, demo, futures, lay, run, text,
};

/// The demonstration without its fixes, with these in their place.
fn study(fixes: &str) -> Study {
    let before = demo::STUDY.split("[[fix]]").next().unwrap();
    Study::from_toml(&format!("{before}{fixes}")).unwrap()
}

fn answer(grid: &str, study: &Study) -> Outcome {
    let street = Street::new(grid, study).unwrap();
    run(&street, study, &RunOptions::default()).unwrap()
}

fn laid(street: &Street, study: &Study, index: usize) -> Laid {
    lay(street, study, index, &RunOptions::default()).unwrap()
}

fn problems(fixes: &str) -> Vec<String> {
    let before = demo::STUDY.split("[[fix]]").next().unwrap();
    let read = Study::from_toml(&format!("{before}{fixes}")).and_then(|s| Street::new(demo::STREET, &s));
    read.unwrap_err().iter().map(ToString::to_string).collect()
}

/// One cable of 0.5 ohm and one load of 11 kW: with a second cable, half the resistance.
#[test]
fn a_second_cable_agrees_with_the_formula() {
    let grid = r#"{"nodes": [{"id": 1, "u_rated_v": 400}, {"id": 2, "u_rated_v": 400}],
        "sources": [{"id": 3, "node": 1, "sk_va": 1e15}],
        "lines": [{"id": 4, "from": 1, "to": 2, "i_rated_a": 20,
                   "sequence": {"r1_ohm": 0.5, "x1_ohm": 0, "r0_ohm": 0.5, "x0_ohm": 0}}],
        "loads": [{"id": 5, "node": 2, "p_w": 11000, "q_var": 0}, {"id": 6, "node": 1}]}"#;
    let mut study = study("[[fix]]\nname = \"cable\"\nsecond_cable_to = 2\n");
    study.homes.count.clear();
    study.homes.fixed = vec![5];
    let street = Street::new(grid, &study).unwrap();
    let fixed = laid(&street, &study, 0).street.unwrap();
    let finding = &futures(&fixed, &study, 1..=1, &RunOptions::default()).unwrap()[0];
    let by_hand = 0.5 + (0.25_f64 - 11e3 * 0.25 / (400.0 * 400.0)).sqrt();
    assert!((finding.lowest.unwrap().value / by_hand - 1.0).abs() < 0.001);
    let current = 11e3 / (3.0_f64.sqrt() * 400.0 * by_hand);
    let loading = finding.loading.unwrap();
    assert!((loading.value / (current / 40.0) - 1.0).abs() < 0.001, "{loading:?}");
    // The new line has no name of its own in the result.
    assert_eq!(loading.element, 4);
}

#[test]
fn every_fix_meets_the_same_homes() {
    let study = Study::from_toml(demo::STUDY).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let devices = |s: &Street| -> Vec<(u32, u16, u32, u32, u32)> {
        let found: Vec<Finding> = futures(s, &study, 1..=10, &RunOptions::default()).unwrap();
        found.iter().map(|f| (f.future, f.year, f.heat_pumps, f.cars, f.solar)).collect()
    };
    for (index, fix) in study.fix.iter().enumerate() {
        assert_eq!(devices(&laid(&street, &study, index).street.unwrap()), devices(&street), "{}", fix.name);
    }
}

/// The expensive fix in the wrong place: the transformer is too small, not the cable.
#[test]
fn a_cable_buys_nothing_where_the_transformer_is_too_small() {
    let small = demo::STREET.replace("\"sn_va\": 250000", "\"sn_va\": 100000");
    assert_ne!(small, demo::STREET);
    let mut study = study(
        "[[fix]]\nname = \"cable\"\nsecond_cable_to = 124\ncost = { eur = 72000, source = \"test\", date = \"2026-12\" }\n\
         [[fix]]\nname = \"transformer\"\ntransformer_kva = 400\n",
    );
    for seed in 1..=5 {
        study.seed = seed;
        let outcome = answer(&small, &study);
        assert_eq!(outcome.verdict.first_break.as_ref().unwrap().limit, Limit::Overload);
        assert_eq!(outcome.fixes[0].verdict.until, outcome.verdict.until, "seed {seed}");
        assert!(outcome.fixes[1].verdict.until > outcome.verdict.until, "seed {seed}");
        assert_eq!(outcome.cheapest, None);
    }
}

const LIMITS: &str = "[[fix]]\nname = \"limits\"\nlimit_14a = true\n\
                      cost = { eur = 1, source = \"test\", date = \"2026-12\" }\n";

/// Cars alone, on cables they overload together.
#[test]
fn limits_help_where_cars_are_the_cause_and_stay_a_bridge() {
    let weak = demo::STREET.replace("\"i_rated_a\": 270", "\"i_rated_a\": 125");
    let mut study = study(LIMITS);
    study.growth.heat_pump.share.values_mut().for_each(|s| *s = 0.0);
    study.growth.car.kw = Some([11.0, 11.0]);
    let outcome = answer(&weak, &study);
    let limits = &outcome.fixes[0];
    assert!(limits.verdict.until > outcome.verdict.until, "{}", text::answer(&outcome));
    assert!(limits.is_bridge());
    assert_eq!(outcome.cheapest, None, "a bridge is never the cheapest fix");
    assert!(text::answer(&outcome).contains("a bridge, the duty to reinforce stays"));
}

#[test]
fn limits_buy_nothing_without_devices_to_limit() {
    let mut study = study(LIMITS);
    study.growth.car.share.values_mut().for_each(|s| *s = 0.0);
    study.growth.heat_pump.share.values_mut().for_each(|s| *s = 0.0);
    let outcome = answer(demo::STREET, &study);
    assert_eq!(outcome.findings, outcome.fixes[0].findings[..outcome.findings.len()]);
    assert_eq!(outcome.verdict.until, outcome.fixes[0].verdict.until);
}

#[test]
fn a_fix_without_a_price_is_not_compared_by_price() {
    let study = study(
        "[[fix]]\nname = \"free\"\nsecond_cable_to = 116\ntransformer_kva = 400\n\
         [[fix]]\nname = \"paid\"\nsecond_cable_to = 120\ntransformer_kva = 400\n\
         cost = { eur = 84000, source = \"test\", date = \"2026-12\" }\n",
    );
    let mut study = study;
    study.prices = None;
    let outcome = answer(demo::STREET, &study);
    assert_eq!(outcome.cheapest.as_deref(), Some("paid"));
    let text = text::answer(&outcome);
    assert!(text.contains("no cost known") && text.contains("84,000 EUR"), "{text}");
}

#[test]
fn mistakes_in_fixes_are_named() {
    for (fix, expected) in [
        ("name = \"a\"", "does nothing"),
        ("name = \"\"\nlimit_14a = true", "give it a name"),
        ("name = \"a\\u001b[2J\"\nlimit_14a = true", "control character"),
        ("name = \"a\"\nsecond_cable_to = 9999", "no node that lines reach"),
        ("name = \"a\"\nsecond_cable_to = 2", "no node that lines reach"),
        ("name = \"a\"\ntransformer_kva = 250", "above the present 250 kVA"),
        ("name = \"a\"\nregulated_voltage = 102", "share of the rated voltage"),
        (
            "name = \"a\"\nlimit_14a = true\ncost = { eur = -1, source = \"x\", date = \"2026-12\" }",
            "cost.eur",
        ),
        (
            "name = \"a\"\nlimit_14a = true\ncost = { eur = 1, source = \"\", date = \"2026-12\" }",
            "cost.source",
        ),
        (
            "name = \"a\"\nlimit_14a = true\ncost = { eur = 1, source = \"\\u001b\", date = \"now\" }",
            "cost.date",
        ),
    ] {
        let found = problems(&format!("[[fix]]\n{fix}\n"));
        assert!(found.iter().any(|p| p.starts_with("fix \"") && p.contains(expected)), "{fix}: {found:?}");
        assert!(found.iter().all(|p| !p.contains('\u{1b}')));
    }
    let nine: Vec<String> = (0..9).map(|n| format!("[[fix]]\nname = \"{n}\"\nlimit_14a = true\n")).collect();
    assert!(problems(&nine.concat())[0].contains("at most 8"));
    let twice = "[[fix]]\nname = \"a\"\nlimit_14a = true\n".repeat(2);
    assert!(problems(&twice)[0].contains("same name"));
}

/// A grid with two feeders of 300 and 100 m and four homes at each end.
fn two_feeders(kva: u32) -> String {
    let line = |id: u32, from: u32, to: u32| {
        format!(
            r#"{{"id": {id}, "from": {from}, "to": {to}, "i_rated_a": 270, "length_m": 100,
                "sequence": {{"r1_ohm": 0.0206, "x1_ohm": 0.008, "r0_ohm": 0.0824, "x0_ohm": 0.032}}}}"#
        )
    };
    let lines = [line(31, 2, 11), line(32, 11, 12), line(33, 12, 13), line(34, 2, 21)].join(",");
    let nodes = [11, 12, 13, 21].map(|id| format!(r#",{{"id": {id}, "u_rated_v": 400}}"#)).concat();
    format!(
        r#"{{"nodes": [{{"id": 1, "u_rated_v": 20000}}, {{"id": 2, "u_rated_v": 400}}{nodes}],
        "sources": [{{"id": 3, "node": 1}}], "lines": [{lines}],
        "transformers": [{{"id": 4, "from": 1, "to": 2, "u1_v": 20000, "u2_v": 400, "sn_va": {kva}000, "uk": 0.04,
            "pk_w": 3250, "winding_from": "d", "winding_to": "yn", "clock": 5}}],
        "loads": [{{"id": 41, "node": 13}}, {{"id": 42, "node": 21}}]}}"#
    )
}

const RULES: &str = "[[fix]]\nname = \"cable\"\nsecond_cable = 0.65\n\
                     [[fix]]\nname = \"larger\"\ntransformer_steps = 1\n\
                     [[fix]]\nname = \"both\"\nsecond_cable = 0.3\ntransformer_steps = 2\n";

fn with_homes(homes: &str, accept: &str, sizes: &str) -> Study {
    let mut study = demo::STUDY.split("[[fix]]").next().unwrap().to_owned();
    for (from, to) in [
        ("{ 2124 = 6 }", homes),
        ("accept = 0.10", accept),
        ("{ 400 = 30000 }", sizes),
        ("years = [2026, 2030, 2035, 2040, 2045]", "years = [2045]"),
    ] {
        assert!(study.contains(from));
        study = study.replace(from, to);
    }
    Study::from_toml(&(study + RULES)).unwrap()
}

/// The rule lays a cable where a limit breaks and nowhere else, and as far as it says.
#[test]
fn a_rule_finds_the_feeders_that_need_a_cable() {
    let cables = |homes: &str, index: usize| {
        let study = with_homes(homes, "accept = 0.10", "{ 400 = 30000, 630 = 40000, 800 = 50000 }");
        let street = Street::new(&two_feeders(400), &study).unwrap();
        laid(&street, &study, index)
    };
    let one = cables("{ 41 = 60, 42 = 1 }", 0);
    assert_eq!((&one.work.cable_to, one.work.cable_m), (&vec![12], Some(200.0)), "two thirds of 300 m");
    assert_eq!(one.price.unwrap().eur, 30_000.0);
    let both = cables("{ 41 = 60, 42 = 110 }", 2);
    assert_eq!((both.work.cable_to, both.work.cable_m), (vec![11, 21], Some(200.0)));
    assert_eq!(both.work.transformer_kva, Some(800.0), "two sizes up from 400");

    // Nothing breaks: the cable has nothing to do, and a fix with another measure is that one alone.
    let none = cables("{ 41 = 1, 42 = 1 }", 0);
    assert!(none.street.unwrap_err().en.contains("no feeder breaks"));
    let rest = cables("{ 41 = 1, 42 = 1 }", 2);
    assert!(rest.street.is_ok() && !rest.work.cable && rest.work.transformer_kva == Some(800.0));
}

#[test]
fn a_fix_that_does_nothing_stays_in_the_answer_with_its_reason() {
    let study = with_homes("{ 41 = 60, 42 = 1 }", "accept = 0.10", "{ 400 = 30000, 630 = 40000 }");
    let outcome = answer(&two_feeders(630), &study);
    let larger = &outcome.fixes[1];
    let why = larger.left_out.as_ref().unwrap();
    assert!(why.en.contains("no size above the present 630 kVA") && why.de.contains("630 kVA"), "{why:?}");
    assert_eq!((&larger.price, &larger.verdict), (&None, &outcome.verdict));
    assert!(!larger.work.builds() && larger.findings.is_empty());
    assert_ne!(outcome.cheapest.as_deref(), Some("larger"));
    assert!(text::answer(&outcome).contains("larger  does nothing here: the price list"));

    // A grid without a transformer has none to enlarge.
    let bare = two_feeders(630).split("\"transformers\"").next().unwrap().to_owned()
        + r#""loads": [{"id": 41, "node": 13}, {"id": 42, "node": 21}]}"#;
    let bare =
        bare.replace(r#""node": 1}"#, r#""node": 2}"#).replace(r#"{"id": 1, "u_rated_v": 20000}, "#, "");
    let outcome = answer(&bare, &study);
    assert!(outcome.fixes[1].left_out.as_ref().unwrap().en.contains("no transformer"));
    assert_eq!(outcome.fixes[0].work.cable_to, [12]);
}

#[test]
fn a_rule_says_one_thing_within_bounds() {
    for (fix, said) in [
        ("second_cable = 0.65\nsecond_cable_to = 116", "same thing twice"),
        ("transformer_kva = 400\ntransformer_steps = 1", "same thing twice"),
        ("second_cable = 65", "from 0.1 to 1"),
        ("transformer_steps = 0", "from 1 to 5"),
        ("transformer_steps = 9", "from 1 to 5"),
    ] {
        let found = problems(&format!("[[fix]]\nname = \"x\"\n{fix}\n"));
        assert!(found.iter().any(|p| p.contains(said)), "{fix}: {found:?}");
    }
}
