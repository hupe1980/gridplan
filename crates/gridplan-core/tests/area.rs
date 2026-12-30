//! Many streets: their order, their sums, and what is said about those without an answer.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use gridplan_core::area::{self, Area, AreaStreet, Refused};
use gridplan_core::{Outcome, Problem, RunOptions, Street, Study, Text, demo, like, run};
use serde_json::json;

/// The demonstration with lines `length` times as long.
fn grid(length: f64) -> String {
    let mut grid: serde_json::Value = serde_json::from_str(demo::STREET).unwrap();
    for line in grid["lines"].as_array_mut().unwrap() {
        line["length_m"] = (line["length_m"].as_f64().unwrap() * length).into();
        for ohm in line["sequence"].as_object_mut().unwrap().values_mut() {
            *ohm = (ohm.as_f64().unwrap() * length).into();
        }
    }
    grid.to_string()
}

fn answer(grid: &str, study: &str) -> Outcome {
    let study = Study::from_toml(study).unwrap();
    run(&Street::new(grid, &study).unwrap(), &study, &RunOptions::default()).unwrap()
}

#[test]
fn the_first_street_to_break_leads_and_its_costs_count_in_that_year() {
    let outcomes = [("near.toml", 0.9), ("far.toml", 1.6), ("same.toml", 1.0)]
        .map(|(file, length)| (file, answer(&grid(length), demo::STUDY)));
    let streets: Vec<AreaStreet> =
        outcomes.iter().map(|(file, o)| AreaStreet::of(file, &json!(o)).unwrap()).collect();
    let refused = Refused {
        file: "gone.toml".into(),
        problems: vec![Problem::new("file", Text::new("not found", "nicht gefunden"))],
    };
    let area = Area::new("test", streets, vec![refused]);
    let order: Vec<&str> = area.streets.iter().map(|s| s.file.as_str()).collect();
    assert_eq!(order, ["far.toml", "same.toml", "near.toml"]);

    // Every street counts once, with its own answer.
    for (file, outcome) in &outcomes {
        let street = area.streets.iter().find(|s| s.file == *file).unwrap();
        assert_eq!(street.verdict, outcome.verdict);
        assert_eq!(street.cheapest.as_ref().map(|f| &f.name), outcome.cheapest.as_ref());
    }
    assert_eq!(area.years.iter().map(|y| y.first).sum::<u32>(), 3);
    // A street without a fix that lasts counts with the one that holds longest.
    let costs: f64 = area.streets.iter().filter_map(|s| Some(s.plan.as_ref()?.price.as_ref()?.eur)).sum();
    assert_eq!(area.years.iter().map(|y| y.eur).sum::<f64>(), costs);
    let longest = area.streets.iter().filter(|s| s.cheapest.is_none() && s.plan.is_some()).count();
    assert!(longest > 0);
    assert!(area.streets.iter().filter_map(|s| s.plan.as_ref()).any(|plan| plan.ends));
    let open = area.streets.iter().filter(|s| s.plan.is_none() && s.verdict.first_break.is_some());
    assert_eq!(area.years.iter().map(|y| y.open).sum::<u32>(), open.count() as u32);
    assert!(area.years.windows(2).all(|pair| pair[0].broken <= pair[1].broken));

    assert!(area.others.is_empty());
    assert!(area::text(&area).contains("1 could not be, see below"));
    assert!(area::text(&area).contains("gone.toml: file: not found"));
    let table = area::table(&area);
    assert!(table.ends_with(";\"file: not found\";;;;;\n"), "{table}");
    assert!(table.starts_with(&format!("{};broken % 2026;", area::TABLE_HEAD)), "{table}");
    let columns = |line: &str| line.matches(';').count();
    assert!(table.lines().all(|line| columns(line) == columns(area::TABLE_HEAD) + 5), "{table}");
}

#[test]
fn what_is_counted_without_a_price_is_said() {
    let decided = format!(
        "{}\n[decision]\nfix = \"Kabel und Trafo\"\nyear = 2030\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n",
        demo::STUDY.lines().filter(|l| !l.starts_with("cable_m")).collect::<Vec<_>>().join("\n")
    );
    let street = AreaStreet::of("a.toml", &json!(answer(demo::STREET, &decided))).unwrap();
    let area = Area::new("test", vec![street], Vec::new());
    let period = area.build.iter().find(|p| p.streets == 1).unwrap();
    assert_eq!((period.transformers.values().sum::<u32>(), period.unpriced_transformers), (1, 1));
    assert!(
        period.transformer_eur == 0.0 && period.cable_m > 0.0 && period.unpriced_cable_m >= period.cable_m
    );
}

#[test]
fn a_decision_that_wins_no_year_says_so() {
    // § 14a holds the demonstration as long as nothing does.
    let decided = format!(
        "{}\n[decision]\nfix = \"Steuerung nach § 14a\"\nyear = 2027\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n",
        demo::STUDY
    );
    let street = AreaStreet::of("a.toml", &json!(answer(demo::STREET, &decided))).unwrap();
    assert!(street.plan.as_ref().unwrap().idle);
    assert!(area::text(&Area::new("test", vec![street], Vec::new())).contains("no longer than without it"));
}

#[test]
fn other_assumptions_are_named_and_a_formula_stays_text() {
    let short = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2045]");
    let short = short.split("[[fix]]").next().unwrap();
    let named = short.replace("Musterstraße", "=1+1\\\"x");
    let strict = short.replace("accept = 0.10", "accept = 0.05");
    let streets = [("a.toml", &strict), ("b.toml", &named), ("c.toml", &short.to_owned())]
        .map(|(file, study)| AreaStreet::of(file, &json!(answer(demo::STREET, study))).unwrap());
    let area = Area::new("test", streets.into(), Vec::new());
    assert_eq!(area.others, ["a.toml"]);
    assert!(area::text(&area).contains("so their place says less: a.toml."));
    assert!(area::table(&area).contains("\"b.toml\";\"'=1+1\"\"x\";55;"), "{}", area::table(&area));
}

#[test]
fn a_study_like_another_follows_it() {
    let first = Study::from_toml(demo::STUDY).unwrap();
    let text = like(demo::STREET, "Neuer Weg.json", &first, "study.toml").unwrap();
    assert_eq!(Study::likeness(&text).as_deref(), Some("study.toml"));
    assert!(!text.contains("[growth") && !text.contains("accept"), "{text}");
    assert_eq!(Study::from_toml(&text).unwrap_err()[0].place.en, "like");

    let new = Study::from_toml_like(&text, demo::STUDY).unwrap();
    assert_eq!((new.name.as_str(), new.grid.as_str()), ("Neuer Weg", "Neuer Weg.json"));
    assert_eq!((&new.years, new.accept, new.seed), (&first.years, first.accept, first.seed));
    assert_eq!((&new.growth, new.voltage), (&first.growth, first.voltage));
    assert!(new.homes.count.is_empty());
    assert!(!text.contains("[[fix]]"), "{text}");
    assert_eq!(new.fix, first.fix);
    assert!(Street::new(demo::STREET, &new).is_ok());

    // What names a node, a size or a cost there stays there; what has the same name here counts here.
    let named = demo::STUDY.replacen("second_cable = 0.65", "second_cable_to = 116", 1);
    let text_of_named =
        like(demo::STREET, "x.json", &Study::from_toml(&named).unwrap(), "study.toml").unwrap();
    assert!(text_of_named.contains("cost there: \"Zweites Kabel\""), "{text_of_named}");
    let own = text.clone() + "\n[[fix]]\nname = \"Regelbarer Trafo\"\nregulated_voltage = 1.05\n";
    let own = Study::from_toml_like(&own, &named).unwrap();
    let fixes: Vec<_> = own.fix.iter().map(|f| (f.name.as_str(), f.regulated_voltage)).collect();
    assert_eq!(
        fixes,
        [("Kabel und Trafo", None), ("Steuerung nach § 14a", None), ("Regelbarer Trafo", Some(1.05))]
    );
    // Own and followed fixes are bounded together.
    let many = |of: &str, to: u32| -> String {
        (1..=to)
            .map(|n| format!("\n[[fix]]\nname = \"{of} {n}\"\nlimit_14a = true\n"))
            .collect::<Vec<_>>()
            .concat()
    };
    let problems =
        Study::from_toml_like(&(text.clone() + &many("own", 5)), &(demo::STUDY.to_owned() + &many("a", 4)));
    assert!(problems.unwrap_err()[0].to_string().contains("13 fixes; at most 8"));

    // What the study states itself counts, one device at a time.
    let car = "[growth.car]\nshare = { 2045 = 0.5 }\nsource = \"own\"\ndate = \"2026-12\"\n";
    let own = format!("accept = 0.2\n{text}\n{car}");
    let own = Study::from_toml_like(&own, demo::STUDY).unwrap();
    assert_eq!((own.accept, own.growth.car.source.as_str()), (0.2, "own"));
    assert_eq!(own.growth.heat_pump, first.growth.heat_pump);

    for (other, reason) in [(text.as_str(), "itself like another"), ("x", "line 1"), ("", "missing field")] {
        let problems = Study::from_toml_like(&text, other).unwrap_err();
        assert!(problems[0].to_string().contains(reason), "{problems:?}");
    }
}
