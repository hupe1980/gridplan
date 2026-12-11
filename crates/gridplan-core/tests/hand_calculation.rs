//! A street small enough to calculate by hand: one source, one line, one load.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{Limit, RunOptions, Street, Study, futures};

const R: f64 = 0.5;
const KW: f64 = 11.0;

/// A source without impedance to speak of, 0.5 ohm of cable, one fixed load of 11 kW and a home
/// whose load is far below it.
fn grid(i_rated: f64) -> String {
    format!(
        r#"{{"nodes": [{{"id": 1, "u_rated_v": 400}}, {{"id": 2, "u_rated_v": 400}}],
        "sources": [{{"id": 3, "node": 1, "sk_va": 1e15}}],
        "lines": [{{"id": 4, "from": 1, "to": 2, "i_rated_a": {i_rated},
                    "sequence": {{"r1_ohm": {R}, "x1_ohm": 0, "r0_ohm": {R}, "x0_ohm": 0}}}}],
        "loads": [{{"id": 5, "node": 2, "p_w": {}, "q_var": 0}}, {{"id": 6, "node": 1}}]}}"#,
        KW * 1e3
    )
}

fn study() -> Study {
    let demo = gridplan_core::demo::STUDY.split("[[fix]]").next().unwrap();
    let demo = demo.replace("count = { 2124 = 6 }", "fixed = [5]");
    Study::from_toml(&demo).unwrap()
}

/// `u = 1/2 + sqrt(1/4 - P R / U²)`, from `I = P / (3 U u)` and `u U = U - R I` per phase.
fn by_hand() -> f64 {
    0.5 + (0.25 - KW * 1e3 * R / (400.0 * 400.0)).sqrt()
}

#[test]
fn voltage_and_loading_agree_with_the_formula() {
    let study = study();
    let street = Street::new(&grid(20.0), &study).unwrap();
    let findings = futures(&street, &study, 1..=1, &RunOptions::default()).unwrap();
    let lowest = findings[0].lowest.unwrap();
    assert_eq!(lowest.element, 2);
    assert!((lowest.value / by_hand() - 1.0).abs() < 0.001, "{} {}", lowest.value, by_hand());
    let current = KW * 1e3 / (3.0_f64.sqrt() * 400.0 * by_hand());
    let loading = findings[0].loading.unwrap();
    assert!((loading.value / (current / 20.0) - 1.0).abs() < 0.001, "{}", loading.value);
    assert!(findings[0].broken.is_empty());
}

#[test]
fn a_limit_breaks_where_the_formula_says() {
    let current = KW * 1e3 / (3.0_f64.sqrt() * 400.0 * by_hand());
    for (rating, broken) in [(current * 1.01, vec![]), (current * 0.99, vec![Limit::Overload])] {
        let study = study();
        let street = Street::new(&grid(rating), &study).unwrap();
        let findings = futures(&street, &study, 1..=1, &RunOptions::default()).unwrap();
        assert_eq!(findings[0].broken, broken);
    }
    let mut study = study();
    study.voltage.min = by_hand() + 0.0005;
    let street = Street::new(&grid(20.0), &study).unwrap();
    let findings = futures(&street, &study, 1..=1, &RunOptions::default()).unwrap();
    assert_eq!(findings[0].broken, [Limit::LowVoltage]);
}

#[test]
fn a_load_the_cable_cannot_carry_breaks_the_future() {
    let study = study();
    let grid = grid(20.0).replace("\"p_w\": 11000", "\"p_w\": 500000");
    let street = Street::new(&grid, &study).unwrap();
    let findings = futures(&street, &study, 1..=3, &RunOptions::default()).unwrap();
    assert!(findings.iter().all(|f| f.broken.contains(&Limit::NoSolution)));
}
