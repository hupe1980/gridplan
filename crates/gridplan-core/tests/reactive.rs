//! The reactive power of new solar systems, cos φ(P) and Q(U) of VDE-AR-N 4105: stated, checked,
//! asked, and drawn in the power flow.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Limit, RunOptions, Street, Study, demo, futures};

const COS: &str =
    "\n[reactive]\ncurve = \"cos_phi_p\"\nsolar = 0.9\nsource = \"TAB 2025\"\ndate = \"2025-04\"\n";
const Q_U: &str =
    "\n[reactive]\ncurve = \"q_u\"\nsolar = 0.9\nsource = \"VDE-AR-N 4105:2026\"\ndate = \"2026-03\"\n";
const CAP: &str = "\n[feed_in]\nsolar = 0.6\nsource = \"EEG 2027\"\ndate = \"2027-01\"\n";

/// The demonstration without fixes; summer breaks once the band ends at 104 %.
fn with(added: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    let study = demo::STUDY.split("[[fix]]").next().unwrap().replace("max = 1.10", "max = 1.04");
    Study::from_toml(&format!("{study}{added}"))
}

fn places(added: &str) -> Vec<String> {
    with(added).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

#[test]
fn a_cos_phi_out_of_range_is_refused_by_its_field() {
    assert_eq!(places(&COS.replace("= 0.9", "= 0.7")), ["reactive.solar"]);
    assert_eq!(places(&COS.replace("= 0.9", "= 1.1")), ["reactive.solar"]);
    assert_eq!(places(&COS.replace("\"2025-04\"", "\"\"")), ["reactive.date"]);
    assert!(with(COS).is_ok() && with(&COS.replace("= 0.9", "= 1.0")).is_ok());
    assert!(places(&COS.replace("cos_phi_p", "fixed"))[0].ends_with("reactive.curve"));
    assert!(with(&COS.replace("curve = \"cos_phi_p\"\n", "")).is_err(), "the curve is stated");
}

#[test]
fn the_cos_phi_is_asked_its_source_is_not_and_a_study_takes_it_from_the_one_it_follows() {
    let question = |added: &str| with(added).unwrap().question();
    let base = question(COS);
    assert_ne!(base, question(""));
    assert_ne!(base, question(&COS.replace("= 0.9", "= 0.95")));
    assert_eq!(base, question(&COS.replace("TAB 2025", "Netzbetreiber")));
    let other = format!("{}{COS}", demo::STUDY.split("[[fix]]").next().unwrap());
    let own = "grid = \"street.json\"\nlike = \"other.toml\"\n";
    assert_eq!(Study::from_toml_like(own, &other).unwrap().reactive.unwrap().solar, 0.9);
}

fn found(study: &Study, every_step: bool) -> Vec<gridplan_core::Finding> {
    let street = Street::new(demo::STREET, study).unwrap();
    futures(&street, study, 1..=40, &RunOptions { threads: None, every_step }).unwrap()
}

fn high(found: &[gridplan_core::Finding]) -> usize {
    found.iter().filter(|f| f.broken.contains(&Limit::HighVoltage)).count()
}

#[test]
fn reactive_power_lowers_the_summer_voltage_and_leaves_the_cold_days_alone() {
    use gridplan_core::Season;
    let (free, drawn) = (found(&with("").unwrap(), false), found(&with(COS).unwrap(), false));
    assert!(high(&free) > 0, "the band at 104 % breaks in summer");
    assert!(high(&drawn) < high(&free), "{} against {}", high(&drawn), high(&free));
    for (a, b) in free.iter().zip(&drawn) {
        let (lowest, now) = (a.lowest.unwrap(), b.lowest.unwrap());
        if lowest.at.season == Season::Winter && now.at.season == Season::Winter {
            assert_eq!(lowest, now, "no sun on the cold days");
        }
        assert!(now.value <= lowest.value + 1e-12, "drawn reactive power lowers voltages");
        assert!(b.highest.unwrap().value <= a.highest.unwrap().value + 1e-12);
    }
    // cos φ 1 draws nothing.
    assert_eq!(found(&with(&COS.replace("= 0.9", "= 1.0")).unwrap(), false), free);
}

#[test]
fn under_a_cap_the_systems_make_less_and_so_draw_less() {
    let capped = found(&with(CAP).unwrap(), false);
    let both = found(&with(&format!("{CAP}{COS}")).unwrap(), false);
    for (a, b) in capped.iter().zip(&both) {
        assert!(b.highest.unwrap().value <= a.highest.unwrap().value + 1e-12);
    }
}

#[test]
fn the_chosen_moments_judge_reactive_power_like_all_of_them() {
    let study = with(COS).unwrap();
    let of =
        |every| found(&study, every).into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>();
    assert_eq!(of(false), of(true));
}

#[test]
fn the_answer_names_the_cos_phi_and_without_it_says_solar_draws_none() {
    let answer = |added: &str| {
        let study = with(added).unwrap();
        let street = Street::new(demo::STREET, &study).unwrap();
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap()
    };
    let drawn = answer(COS);
    assert!(gridplan_core::text::answer(&drawn).contains(
        "New solar systems draw reactive power by cos φ(P), down to cos φ 0.90 at rated power: TAB 2025, 2025-04."
    ));
    assert!(drawn.assumptions.iter().any(|a| a.source.en.contains("VDE-AR-N 4105")));
    let free = answer("");
    assert!(free.assumptions.iter().any(|a| a.text.en.starts_with("Solar systems draw no reactive power")));
}

#[test]
fn q_u_lowers_only_voltages_above_its_dead_band_and_less_than_cos_phi_p() {
    let free = found(&with("").unwrap(), false);
    let (q_u, cos) = (found(&with(Q_U).unwrap(), false), found(&with(COS).unwrap(), false));
    let mut lowered = 0;
    for ((a, b), c) in free.iter().zip(&q_u).zip(&cos) {
        let (free, q_u, cos) = (a.highest.unwrap().value, b.highest.unwrap().value, c.highest.unwrap().value);
        assert!(q_u <= free + 1e-9, "Q(U) only draws: {q_u} against {free}");
        if free < 1.03 {
            assert!((q_u - free).abs() < 1e-9, "nothing within the dead band: {q_u} against {free}");
        }
        // Q(U) acts only beyond 1.03, cos φ(P) at every sunny moment.
        assert!(cos <= q_u + 1e-9, "{cos} against {q_u}");
        lowered += usize::from(q_u < free - 1e-4);
        // The cold days' evenings are low, but the inverters make nothing then and stay off.
        let (lowest, now) = (a.lowest.unwrap(), b.lowest.unwrap());
        if lowest.at.season == gridplan_core::Season::Winter && now.at == lowest.at {
            assert!((lowest.value - now.value).abs() < 1e-9);
        }
    }
    assert!(lowered > 0);
}

#[test]
fn q_u_is_judged_alike_at_the_chosen_moments_and_at_all_of_them() {
    let study = with(Q_U).unwrap();
    let of =
        |every| found(&study, every).into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>();
    assert_eq!(of(false), of(true));
}

#[test]
fn the_answer_names_q_u_and_states_its_assumption() {
    let study = with(Q_U).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome =
        gridplan_core::run(&street, &study, &RunOptions { threads: Some(4), ..RunOptions::default() })
            .unwrap();
    assert!(gridplan_core::text::answer(&outcome).contains(
        "New solar systems draw reactive power by Q(U), from 1.03 of the rated voltage up, down to cos φ 0.90 at rated power: VDE-AR-N 4105:2026, 2026-03."
    ));
    assert!(outcome.assumptions.iter().any(|a| a.source.en.contains("Fig. 7")));
}

#[test]
fn the_inverters_take_ids_no_element_of_the_grid_or_a_fix_has() {
    // The demonstration's fixes add a regulator and cables; every inverter still has its own id.
    let study = Study::from_toml(&format!("{}{Q_U}", demo::STUDY)).unwrap();
    assert!(Street::new(demo::STREET, &study).is_ok());
}
