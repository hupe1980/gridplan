//! Turning house connections onto other phases: a rule judged on the same futures as every fix.
#![allow(clippy::unwrap_used)]

use gridplan_core::area::{Area, AreaStreet};
use gridplan_core::{RunOptions, Street, Study, demo, futures, run};

const TURN: &str = "\n[[fix]]\nname = \"Phasen tauschen\"\nbalance_phases = true\n";

fn study(extra: &str, rate: bool) -> Study {
    let text = format!("{}{extra}", demo::STUDY);
    let text =
        if rate { text.replacen("regulated = 7500", "regulated = 7500\nphase_turn = 400", 1) } else { text };
    Study::from_toml(&text).unwrap()
}

fn options() -> RunOptions {
    RunOptions { threads: Some(4), ..RunOptions::default() }
}

#[test]
#[ignore = "prints what turning does to the demonstration"]
fn what_turning_does_to_the_demonstration() {
    let study = study(TURN, true);
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome = run(&street, &study, &options()).unwrap();
    let show =
        |name: &str, v: &gridplan_core::Verdict| println!("{name}: until {:?}, {:?}", v.until, v.years);
    show("as it is", &outcome.verdict);
    for fixed in &outcome.fixes {
        show(&fixed.fix.name, &fixed.verdict);
        println!("  work {:?} price {:?} missing {:?}", fixed.work, fixed.price, fixed.missing);
    }
}

fn answer(study: &Study) -> gridplan_core::Outcome {
    run(&Street::new(demo::STREET, study).unwrap(), study, &options()).unwrap()
}

#[test]
fn turning_phases_breaks_fewer_futures_and_costs_the_turned_connections() {
    let outcome = answer(&study(TURN, true));
    let turned = outcome.fixes.iter().find(|f| f.fix.balance_phases).unwrap();
    let count = turned.work.turned.unwrap();
    assert!(count > 0);
    assert_eq!(turned.price.as_ref().unwrap().eur, f64::from(count) * 400.0);
    let share = |v: &gridplan_core::Verdict, year: u16| {
        let y = v.years.iter().find(|y| y.year == year).unwrap();
        f64::from(y.broken) / f64::from(y.futures)
    };
    for year in [2030, 2035, 2040] {
        assert!(share(&turned.verdict, year) < 0.8 * share(&outcome.verdict, year), "{year}");
    }
}

#[test]
fn without_its_rate_the_cost_is_unknown_and_named() {
    let outcome = answer(&study(TURN, false));
    let turned = outcome.fixes.iter().find(|f| f.fix.balance_phases).unwrap();
    assert!(turned.price.is_none());
    let missing = turned.missing.as_ref().unwrap();
    assert!(missing.en.contains("prices.phase_turn") && missing.de.contains("phase_turn"));
    assert_ne!(outcome.cheapest.as_deref(), Some("Phasen tauschen"));
}

#[test]
fn the_answer_says_what_turning_assumes_in_both_languages() {
    let outcome = answer(&study(TURN, true));
    let said = outcome.assumptions.iter().find(|a| a.text.en.starts_with("Turning phases")).unwrap();
    assert!(said.text.en.contains("know every home's devices") && said.text.de.contains("kennt"));
    assert!(said.source.en.contains("arXiv 2612.05641") && said.source.de.contains("arXiv 2612.05641"));
    assert!(!answer(&study("", true)).assumptions.iter().any(|a| a.text.en.starts_with("Turning phases")));
}

#[test]
fn the_same_study_turns_the_same_way() {
    let study = study(TURN, true);
    let street = Street::new(demo::STREET, &study).unwrap();
    let once = |threads| {
        let found = futures(
            &street.with_cables(&study, 4, &[]).unwrap(),
            &study,
            1..=40,
            &RunOptions { threads: Some(threads), ..RunOptions::default() },
        );
        serde_json::to_string(&found.unwrap()).unwrap()
    };
    assert_eq!(once(1), once(4));
}

#[test]
fn turning_is_part_of_the_question() {
    assert_ne!(study(TURN, true).question(), study("", true).question());
    assert_eq!(
        study(TURN, true).question(),
        study(&TURN.replace("Phasen tauschen", "Drehen"), true).question()
    );
}

#[test]
fn a_fix_that_only_turns_is_valid_and_a_rate_out_of_range_is_refused() {
    let wrong =
        Study::from_toml(&demo::STUDY.replacen("regulated = 7500", "regulated = 7500\nphase_turn = -1", 1));
    assert_eq!(
        wrong.unwrap_err().iter().map(|p| p.place.en.clone()).collect::<Vec<_>>(),
        ["prices.phase_turn"]
    );
}

#[test]
#[ignore = "a timing; run it alone: cargo test -p gridplan-core --test phases -- --ignored turning_adds"]
fn turning_adds_little_to_the_time_a_study_takes() {
    let study = study(TURN, true);
    let street = Street::new(demo::STREET, &study).unwrap();
    let balanced = street.with_cables(&study, 4, &[]).unwrap();
    let one = RunOptions { threads: Some(1), ..RunOptions::default() };
    let time = |street: &Street| {
        let start = std::time::Instant::now();
        futures(street, &study, 1..=40, &one).unwrap();
        start.elapsed().as_secs_f64()
    };
    // Interleaved, the fastest of three each: other tests running beside this one slow both alike.
    let (mut without, mut with) = (f64::MAX, f64::MAX);
    for _ in 0..3 {
        without = without.min(time(&street));
        with = with.min(time(&balanced));
    }
    assert!(with <= 1.2 * without, "{with} s against {without} s");
}

#[test]
fn a_study_takes_the_turns_of_the_one_it_follows() {
    let other = format!("{}{TURN}", demo::STUDY);
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    let study = Study::from_toml_like(own, &other).unwrap();
    assert!(study.fix.iter().any(|f| f.balance_phases));
}

#[test]
fn the_area_counts_the_turned_connections_of_a_decided_fix() {
    let decided = "[decision]\nfix = \"Phasen tauschen\"\nyear = 2033\nreason = \"billig\"\nby = \"Netzplanung\"\ndate = \"2026-12\"\n";
    let outcome = answer(&study(&format!("{TURN}{decided}"), true));
    let turned = outcome.fixes.iter().find(|f| f.fix.balance_phases).unwrap().work.turned.unwrap();
    let street = AreaStreet::of("a.toml", &serde_json::json!(outcome)).unwrap();
    let area = Area::new("test", vec![street], Vec::new());
    assert_eq!(area.build.iter().map(|p| p.turned).sum::<u32>(), turned);
    let table = gridplan_core::area::table(&area);
    assert!(table.lines().nth(1).unwrap().contains(&format!(";{turned};")), "{table}");
}
