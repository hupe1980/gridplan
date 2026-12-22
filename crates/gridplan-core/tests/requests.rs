//! Connection requests: whether they fit, the most that does, and how long a limit would act.
#![allow(clippy::unwrap_used)]

use gridplan_core::{RunOptions, Street, Study, demo, run};

fn study(requests: &str) -> Study {
    Study::from_toml(&format!("{}{requests}", demo::STUDY.split("[[fix]]").next().unwrap())).unwrap()
}

fn request(name: &str, node: i64, kw: f64, kind: &str, year: u16) -> String {
    format!("\n[[request]]\nname = \"{name}\"\nnode = {node}\nkw = {kw}\nkind = \"{kind}\"\nyear = {year}\n")
}

fn options() -> RunOptions {
    RunOptions { threads: Some(4), ..RunOptions::default() }
}

#[test]
#[ignore = "prints what requests get on the demonstration"]
fn what_requests_get_on_the_demonstration() {
    let asked = [
        request("Ladepark", 124, 200.0, "load", 2026),
        request("Wallbox", 124, 11.0, "load", 2026),
        request("Scheune", 124, 100.0, "solar", 2026),
    ]
    .concat();
    let study = study(&asked);
    let outcome = run(&Street::new(demo::STREET, &study).unwrap(), &study, &options()).unwrap();
    for offer in &outcome.offers {
        println!("{offer:?}");
    }
}

fn offers(asked: &str) -> Vec<gridplan_core::Offer> {
    let study = study(asked);
    run(&Street::new(demo::STREET, &study).unwrap(), &study, &options()).unwrap().offers
}

#[test]
fn a_small_request_fits_and_a_large_one_gets_the_most_that_does() {
    let [small, large] = offers(
        &[request("Wallbox", 124, 11.0, "load", 2026), request("Ladepark", 124, 200.0, "load", 2026)]
            .concat(),
    )
    .try_into()
    .unwrap();
    assert!(small.fits && small.most_kw.is_none() && small.minutes.is_none());
    assert!(!large.fits && large.already == 0 && large.examined == 200);
    let most = large.most_kw.unwrap();
    assert!(most > 0.0 && most < 200.0 && (most * 2.0).fract() == 0.0, "{most}");
    let [middle, longest] = large.minutes.unwrap();
    assert!(middle > 0 && middle <= longest && longest <= 6 * 24 * 60);
    assert_eq!(large.futures, 20);
    // What it offers fits when asked for.
    let again = offers(&request("Ladepark", 124, most, "load", 2026)).remove(0);
    assert!(again.fits, "{again:?}");
}

#[test]
fn what_breaks_without_it_is_not_blamed_on_it() {
    let [load, solar] = offers(
        &[request("Wallbox", 124, 50.0, "load", 2045), request("Dach", 124, 5.0, "solar", 2045)].concat(),
    )
    .try_into()
    .unwrap();
    // The street breaks in 2045 in most futures already; the answer says how many and judges the
    // request on what it adds.
    assert!(load.already > 100 && load.already == solar.already && load.examined == 200, "{load:?}");
    assert!(!load.fits && load.most_kw.is_some());
    assert!(solar.fits, "{solar:?}");
}

#[test]
fn a_request_states_what_it_assumes_and_changes_nothing_else() {
    let plain = study("");
    let asked = study(&request("Wallbox", 124, 11.0, "load", 2026));
    let street = |s: &Study| Street::new(demo::STREET, s).unwrap();
    let [with, without] = [
        run(&street(&asked), &asked, &options()).unwrap(),
        run(&street(&plain), &plain, &options()).unwrap(),
    ];
    assert_eq!(serde_json::to_value(&with.verdict).unwrap(), serde_json::to_value(&without.verdict).unwrap());
    let said = with.assumptions.iter().find(|a| a.source.en.contains("§ 17 (2) S. 2")).unwrap();
    assert!(said.text.de.contains("Anschlussanfrage"));
    assert!(!without.assumptions.iter().any(|a| a.source.en.contains("§ 17 (2) S. 2")));
}

#[test]
fn a_request_at_no_node_or_in_no_examined_year_is_refused() {
    let wrong =
        Study::from_toml(&format!("{}{}", demo::STUDY, request("X", 124, 11.0, "load", 2027))).unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("year is one of the years")));
    let wrong =
        Study::from_toml(&format!("{}{}", demo::STUDY, request("X", 124, 0.0, "load", 2026))).unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("kw is the power")));
    let study = study(&request("X", 999_999, 11.0, "load", 2026));
    let problems = Street::new(demo::STREET, &study).unwrap_err();
    assert!(problems.iter().any(|p| p.message.en.contains("no low-voltage node")), "{problems:?}");
}

#[test]
fn a_name_that_is_not_one_line_too_many_requests_and_the_same_name_twice_are_refused() {
    let wrong = Study::from_toml(&format!(
        "{}\n[[request]]\nname = \"a\\u001b[31mb\"\nnode = 124\nkw = 11\nkind = \"load\"\nyear = 2026\n",
        demo::STUDY
    ))
    .unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("one line")), "{wrong:?}");
    let many: String = (0..9).map(|n| request(&format!("R{n}"), 124, 1.0, "load", 2026)).collect();
    let wrong = Study::from_toml(&format!("{}{many}", demo::STUDY)).unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("at most 8")), "{wrong:?}");
    let twice = [request("R", 124, 1.0, "load", 2026), request("R", 124, 2.0, "load", 2026)].concat();
    let wrong = Study::from_toml(&format!("{}{twice}", demo::STUDY)).unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("same name")), "{wrong:?}");
    let wrong =
        Study::from_toml(&format!("{}{}", demo::STUDY, request("X", 124, 11.0, "load", 2027))).unwrap_err();
    assert!(wrong.iter().any(|p| p.message.en.contains("2026, 2030")), "{wrong:?}");
}

#[test]
fn another_request_is_another_question() {
    let one = study(&request("Wallbox", 124, 11.0, "load", 2026));
    let other = study(&request("Wallbox", 124, 22.0, "load", 2026));
    assert_ne!(one.question(), other.question());
    assert_ne!(one.question(), study("").question());
}
