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

fn offers(asked: &str) -> Vec<gridplan_core::Offer> {
    let study = study(asked);
    run(&Street::new(demo::STREET, &study).unwrap(), &study, &options()).unwrap().offers
}

fn asked(kw: &str, kind: &str, year: u16) -> String {
    format!(
        "\n[[request]]\nname = \"R {kw} {kind} {year}\"\nnode = 124\n{kw}\nkind = \"{kind}\"\nyear = {year}\n"
    )
}

#[test]
fn a_small_request_fits_and_a_large_one_gets_the_most_that_does() {
    let [small, large] = offers(
        &[request("Wallbox", 124, 11.0, "load", 2026), request("Ladepark", 124, 200.0, "load", 2026)]
            .concat(),
    )
    .try_into()
    .unwrap();
    assert!(small.fits && small.most_kw.is_none() && small.minutes.is_none() && small.ways.is_none());
    assert!(!large.fits && large.examined == 500 && large.settled, "{large:?}");
    let most = large.most_kw.unwrap();
    assert!(most > 0.0 && most < 200.0 && (most * 2.0).fract() == 0.0, "{most}");
    let [middle, longest] = large.minutes.unwrap();
    assert!(middle > 0 && middle <= longest && longest <= 6 * 24 * 60);
    assert_eq!(large.futures, 20);
    // What it offers fits when asked for, the next step does not, and asking how much says the same.
    let again = [
        asked(&format!("kw = {most}"), "load", 2026),
        asked(&format!("kw = {}", most + 0.5), "load", 2026),
        asked("", "load", 2026),
    ];
    let [fits, more, open] = offers(&again.concat()).try_into().unwrap();
    assert!(fits.fits && !more.fits, "{fits:?} {more:?}");
    assert_eq!((open.fits, open.most_kw), (true, Some(most)));
}

#[test]
fn a_request_is_held_to_the_risk_the_study_accepts() {
    // In 2030 the street holds with a few broken futures; it may break a few more with a request.
    let small = offers(&request("Wallbox", 124, 1.0, "load", 2030)).remove(0);
    let [without, with] = small.broken;
    assert!(without > 0 && with >= without && with <= 50 && small.fits, "{small:?}");
}

#[test]
fn what_fits_never_grows_as_the_street_fills() {
    let years = [2026, 2030, 2035, 2045];
    let all: String = years.iter().map(|year| asked("", "load", *year)).collect();
    let most: Vec<f64> = offers(&all).iter().map(|offer| offer.most_kw.unwrap()).collect();
    assert!(most.windows(2).all(|pair| pair[0] >= pair[1]), "{most:?}");
    assert!(most[0] > 0.0 && most[2..] == [0.0, 0.0], "{most:?}");
}

#[test]
fn a_street_that_breaks_already_takes_no_load_but_a_roof_that_changes_no_winter_evening() {
    let [load, solar] = offers(
        &[request("Wallbox", 124, 0.5, "load", 2045), request("Dach", 124, 5.0, "solar", 2035)].concat(),
    )
    .try_into()
    .unwrap();
    assert!(load.broken[0] > 250 && !load.fits && load.most_kw == Some(0.0), "{load:?}");
    assert!(solar.broken[0] > 50 && solar.fits, "{solar:?}");
}

#[test]
fn a_refused_request_names_the_fixes_that_make_it_fit() {
    let ask = |decision: &str| {
        let text = format!("{}{}{decision}", demo::STUDY, request("Ladepunkt", 124, 11.0, "load", 2035));
        let study = Study::from_toml(&text).unwrap();
        run(&Street::new(demo::STREET, &study).unwrap(), &study, &options()).unwrap().offers.remove(0)
    };
    let decision = |year: u16| {
        format!(
            "\n[decision]\nfix = \"Kabel und Trafo\"\nyear = {year}\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n"
        )
    };
    let open = ask("");
    let ways = open.ways.clone().unwrap();
    assert!(!open.fits && ways.iter().any(|w| w.fix == "Kabel und Trafo" && w.from == 2035), "{open:?}");
    assert!(ways.windows(2).all(|w| w[0].bridge || w[1].bridge || w[0].eur <= w[1].eur), "{ways:?}");
    assert!(
        open.said.de.contains("ab 2035 mit „") && open.said.en.contains("from 2035 with"),
        "{:?}",
        open.said
    );
    // Decided for later: it fits from then on. In service already: it is judged with it.
    let later = ask(&decision(2038));
    let first = &later.ways.as_ref().unwrap()[0];
    assert!(!later.fits && first.decided && first.from == 2040, "{later:?}");
    let there = ask(&decision(2033));
    assert!(there.fits && there.counted.as_deref() == Some("Kabel und Trafo"), "{there:?}");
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
