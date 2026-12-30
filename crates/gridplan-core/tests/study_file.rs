//! Bad input is answered with its problems, never with a guess or a crash.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{MAX_ELEMENTS, MAX_HOMES, Problem, RunOptions, Street, Study, demo, run, text};

/// The places of all problems, each of which is told in German too.
fn places(result: Result<impl std::fmt::Debug, Vec<Problem>>) -> Vec<String> {
    let problems = result.unwrap_err();
    for Problem { message, .. } in &problems {
        assert!(!message.de.is_empty() && message.de != message.en, "{message:?}");
        assert!(!message.de.contains("give ") && !message.de.contains("Die Meldung"), "{message:?}");
    }
    problems.into_iter().map(|p| p.place.en).collect()
}

fn read(study: &str, grid: &str) -> Result<Street, Vec<Problem>> {
    let study = Study::from_toml(study)?;
    Street::new(grid, &study)
}

fn without_fixes() -> &'static str {
    demo::STUDY.split("[[fix]]").next().unwrap()
}

#[test]
fn ten_planted_mistakes_are_named_with_their_place() {
    for (right, wrong, place) in [
        ("accept = 0.10", "accept = 10", "accept"),
        ("years = [2026, 2030,", "years = [2030, 2026,", "years"),
        ("min = 0.90", "min = 90", "voltage.min"),
        ("max = 1.10", "max = 0.95", "voltage.max"),
        ("2045 = 0.80", "2045 = 65", "growth.heat_pump.share"),
        ("2045 = 0.90", "2045 = 0.01", "growth.car.share"),
        ("2124 = 6", "2124 = 0", "homes.count.2124"),
        ("2124 = 6", "9999 = 6", "homes.count.9999"),
        ("2030 = 0.30", "203 = 0.30", "growth.heat_pump.share"),
        ("accept = 0.10", "acept = 0.10", "line 7, acept"),
    ] {
        assert!(demo::STUDY.contains(right), "{right}");
        let found = places(read(&demo::STUDY.replacen(right, wrong, 1), demo::STREET));
        assert!(found.iter().any(|p| p == place), "{wrong}: {found:?}");
    }
}

#[test]
fn all_problems_are_reported_at_once() {
    let study = demo::STUDY
        .replace("accept = 0.10", "accept = 0")
        .replace("min = 0.90", "min = 2")
        .replace("\"2026-12\"", "\"soon\"");
    let expected = [
        "accept",
        "voltage.min",
        "growth.heat_pump.date",
        "growth.car.date",
        "growth.solar.date",
        "lead_time.date",
    ];
    assert_eq!(places(Study::from_toml(&study)), expected);
}

#[test]
fn a_value_of_the_wrong_kind_is_named_by_line_and_field_in_plain_words() {
    let wrong = demo::STUDY.replacen("min = 0.90", "min = \"low\"", 1);
    let problem = &Study::from_toml(&wrong).unwrap_err()[0];
    let line = wrong.lines().position(|l| l.contains("\"low\"")).unwrap() + 1;
    assert_eq!(problem.place.en, format!("line {line}, voltage.min"));
    assert_eq!(problem.place.de, format!("Zeile {line}, voltage.min"));
    assert_eq!(problem.message.en, "give a number, not text \"low\"");
    assert_eq!(problem.message.de, "Gib eine Zahl an, nicht Text \"low\".");
    let wrong = demo::STUDY.replacen("seed = ", "seed = 1.5 #", 1);
    let problem = &Study::from_toml(&wrong).unwrap_err()[0];
    assert!(problem.place.en.ends_with(", seed"), "{problem}");
    assert_eq!(problem.message.de, "Gib eine ganze Zahl an, nicht 1.5.");
}

#[test]
fn a_source_is_required_and_holds_no_control_characters() {
    let from = "source = \"erfunden, nur zur Vorführung\"";
    for bad in ["source = \"\"", "source = \"a\\u001b[31m\""] {
        let problems = Study::from_toml(&demo::STUDY.replacen(from, bad, 1)).unwrap_err();
        assert_eq!(problems[0].place.en, "growth.heat_pump.source");
        assert!(!problems[0].to_string().contains('\u{1b}'));
    }
    // An unknown field may hold anything; its name is printed without control characters.
    let odd = format!("\"a\\u001b[31m\" = 1\n{}", demo::STUDY);
    let problem = &Study::from_toml(&odd).unwrap_err()[0];
    for text in [&problem.place.en, &problem.place.de, &problem.message.en, &problem.message.de] {
        assert!(!text.contains('\u{1b}'), "{text:?}");
    }
}

#[test]
fn damaged_files_never_crash() {
    let small = r#"{"nodes": [{"id": 1, "u_rated_v": 400}, {"id": 2, "u_rated_v": 400}],
        "sources": [{"id": 3, "node": 1}], "loads": [{"id": 5, "node": 2}],
        "lines": [{"id": 4, "from": 1, "to": 2, "i_rated_a": 100,
        "sequence": {"r1_ohm": 0.1, "x1_ohm": 0.1, "r0_ohm": 0.1, "x0_ohm": 0.1}}]}"#;
    let fix = "[[fix]]\nname = \"all\"\nsecond_cable_to = 2\nlimit_14a = true\n\
               cost = { eur = 1, source = \"a\", date = \"2026-12\" }\n";
    let plain = format!("{}{fix}", without_fixes().replace("{ 2124 = 6 }", "{ 5 = 6 }"));
    assert!(read(&plain, small).is_ok());
    for (of, grid) in [(plain.as_str(), false), (small, true)] {
        for at in (0..of.len()).filter(|at| of.is_char_boundary(*at) && of.is_char_boundary(*at + 1)) {
            for put in ["", "9", "-", "\"", "}", "e9"] {
                let damaged = format!("{}{put}{}", &of[..at], &of[at + 1..]);
                let result = if grid { read(&plain, &damaged) } else { read(&damaged, small) };
                if let Err(problems) = result {
                    assert!(!problems.is_empty());
                }
            }
        }
    }
}

#[test]
fn too_much_is_refused_before_work_starts() {
    let homes = demo::STUDY.replace("2124 = 6", &format!("2124 = {}", MAX_HOMES + 1));
    assert_eq!(places(read(&homes, demo::STREET)), ["homes"]);
    let years: Vec<String> = (2026..2039).map(|y| y.to_string()).collect();
    let years = demo::STUDY.replace("2026, 2030, 2035, 2040, 2045", &years.join(", "));
    assert_eq!(places(Study::from_toml(&years)), ["years"]);
    let nodes: Vec<String> =
        (0..=MAX_ELEMENTS).map(|i| format!("{{\"id\": {i}, \"u_rated_v\": 400}}")).collect();
    let grid = format!("{{\"nodes\": [{}]}}", nodes.join(","));
    assert_eq!(places(read(demo::STUDY, &grid)), ["grid"]);
}

#[test]
fn a_home_without_supply_is_refused() {
    let cut = demo::STREET.replacen(
        "\"from\": 101, \"to\": 102,",
        "\"from\": 101, \"to\": 102, \"to_status\": false,",
        1,
    );
    assert_ne!(cut, demo::STREET);
    let found = places(read(demo::STUDY, &cut));
    assert_eq!(found.len(), 23, "{found:?}");
    assert_eq!(found[0], "grid, load 2102");
}

#[test]
fn a_line_without_rating_is_named_as_not_judged() {
    let grid = demo::STREET.replacen("\"i_rated_a\": 270, ", "", 1);
    let study = Study::from_toml(without_fixes()).unwrap();
    let street = Street::new(&grid, &study).unwrap();
    let outcome = run(&street, &study, &RunOptions::default()).unwrap();
    assert_eq!(outcome.not_judged, [1101]);
    assert!(text::answer(&outcome).contains("no rating: lines 1101."));
    assert!(serde_json::to_string(&outcome).unwrap().contains("\"not_judged\":[1101]"));
}

#[test]
fn the_outcome_carries_everything_it_rests_on() {
    let study = Study::from_toml(without_fixes()).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome = run(&street, &study, &RunOptions::default()).unwrap();
    let json = serde_json::to_value(&outcome).unwrap();
    assert_eq!(json["study"]["seed"], 1);
    assert_eq!(json["study"]["growth"]["car"]["source"], "erfunden, nur zur Vorführung");
    assert!(
        json["assumptions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| !a["source"]["en"].as_str().unwrap().is_empty())
    );
    assert_eq!(json["versions"]["gridflow"], gridflow::VERSION);
    let futures = outcome.verdict.years[0].futures as usize;
    assert_eq!(json["findings"].as_array().unwrap().len(), futures * study.years.len());
}
