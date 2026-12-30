//! What is missing: every figure that keeps something unknown, once, with its streets.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use gridplan_core::area::{self, Area, AreaStreet};
use gridplan_core::{RunOptions, Street, Study, demo, run};
use serde_json::{Value, json};

/// The demonstration, which states all, with two years.
fn whole() -> String {
    demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2030, 2035]")
}

fn street(file: &str, grid: &str, study: &str) -> AreaStreet {
    let study = Study::from_toml(study).unwrap();
    let outcome = run(&Street::new(grid, &study).unwrap(), &study, &RunOptions::default()).unwrap();
    AreaStreet::of(file, &json!(outcome)).unwrap()
}

fn entries(street: &AreaStreet) -> Vec<&str> {
    street.missing.iter().map(|what| what.entry.as_str()).collect()
}

#[test]
fn a_rate_missing_for_a_fix_that_helps_is_listed_once() {
    // The cable alone is the cheapest known fix; what the one with a regulated transformer costs is
    // unknown.
    let unpriced: String = whole()
        .replace(
            "name = \"Kabel und Trafo\"",
            "name = \"Kabel und Trafo\"
regulated_voltage = 1.02",
        )
        .lines()
        .filter(|l| !l.starts_with("regulated = "))
        .fold(String::new(), |all, line| all + line + "\n");
    let (a, b) = (street("a.toml", demo::STREET, &unpriced), street("b.toml", demo::STREET, &unpriced));
    assert!(a.cheapest.is_some());
    assert_eq!(entries(&a), ["prices.regulated"]);
    let mut b = b;
    b.like = Some("a.toml".into());
    let area = Area::new("test", vec![a, b, street("c.toml", demo::STREET, &whole())], Vec::new());
    let found: Vec<_> =
        area.missing.iter().map(|g| (g.what.entry.as_str(), g.streets, g.study.as_deref())).collect();
    assert_eq!(found, [("prices.regulated", 2, Some("a.toml"))]);
    let said = area::text(&area);
    assert!(said.contains("2 streets: cost unknown: prices.regulated is missing"), "{said}");
    assert!(said.contains("; belongs into a.toml"), "{said}");
    assert!(area::table(&area).contains(";\"prices.regulated\";"));

    // Once another fix is decided, only that one counts.
    let decided = format!(
        "{unpriced}\n[decision]\nfix = \"Zweites Kabel\"\nyear = 2033\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n"
    );
    assert!(entries(&street("d.toml", demo::STREET, &decided)).is_empty());
}

#[test]
fn nothing_is_missing_where_everything_is_stated() {
    let area = Area::new("test", vec![street("a.toml", demo::STREET, &whole())], Vec::new());
    assert!(area.missing.is_empty(), "{:?}", area.missing);
    assert!(!area::text(&area).contains("Missing"));
}

#[test]
fn a_study_without_prices_and_a_grid_without_figures_name_all_of_it() {
    let (before, after) = demo::STUDY.split_once("[prices]").unwrap();
    let after = after.split_once("[[fix]]").unwrap().1;
    let none = format!("{before}[[fix]]{after}");
    let found = street("a.toml", demo::STREET, &none);
    assert!(found.plan.is_none(), "no fix has a cost, so none is the cheapest");
    // Without a price list there is no size above either.
    assert_eq!(entries(&found), ["prices", "prices.transformer"]);

    let mut grid: Value = serde_json::from_str(demo::STREET).unwrap();
    for line in grid["lines"].as_array_mut().unwrap() {
        line.as_object_mut().unwrap().remove("length_m");
        line.as_object_mut().unwrap().remove("i_rated_a");
    }
    grid["transformers"][0]["uk"] = 0.1.into();
    let own = whole().replacen(
        "second_cable = 0.65",
        "second_cable = 0.65\ncost = { eur = 9, source = \"Angebot\", date = \"2026-12\" }",
        1,
    );
    let own = own
        + "\n[decision]\nfix = \"Zweites Kabel\"\nyear = 2033\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n";
    let found = street("a.toml", &grid.to_string(), &own);
    assert_eq!(entries(&found), ["grid.length", "grid.rating", "grid.hints"]);
    let area = Area::new("test", vec![found], Vec::new());
    assert!(area.missing.iter().all(|gap| gap.study.is_none()), "a grid is not completed in a study");
}
