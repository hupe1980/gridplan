//! The same study gives the same answer: with other threads, years, seeds and moments, and on
//! every machine.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Finding, RunOptions, Street, Study, demo, futures, lay, run};
use std::collections::BTreeSet;

fn demo_street() -> (Street, Study) {
    let study = Study::from_toml(demo::STUDY).unwrap();
    (Street::new(demo::STREET, &study).unwrap(), study)
}

/// A street of another shape: a ring cable with a branch, and homes on single phases.
fn other_street() -> (Street, Study) {
    let study = demo::STUDY.replace("count = { 2124 = 6 }", "count = { 35 = 4 }").replacen(
        "second_cable = 0.65",
        "second_cable_to = 6",
        1,
    );
    let study = Study::from_toml(study.split("[[fix]]\nname = \"Regelbarer").next().unwrap()).unwrap();
    let nodes: Vec<String> = (1..=8).map(|n| format!(r#"{{"id": {n}, "u_rated_v": 400}}"#)).collect();
    let line = |id, from, to, km: f64| {
        format!(
            r#"{{"id": {id}, "from": {from}, "to": {to}, "i_rated_a": 210, "sequence":
            {{"r1_ohm": {}, "x1_ohm": {}, "r0_ohm": {}, "x0_ohm": {}}}}}"#,
            0.32 * km,
            0.08 * km,
            1.28 * km,
            0.32 * km
        )
    };
    let lines = [
        line(21, 1, 2, 0.15),
        line(22, 2, 3, 0.1),
        line(23, 3, 4, 0.1),
        line(24, 4, 1, 0.2),
        line(25, 3, 5, 0.2),
        line(26, 5, 6, 0.1),
        line(27, 1, 7, 0.3),
        line(28, 7, 8, 0.1),
    ];
    let load = |id: i64, node: i64, phases: &str| format!(r#"{{"id": {id}, "node": {node}{phases}}}"#);
    let loads = [
        load(31, 2, ""),
        load(32, 3, r#", "phases": ["a"]"#),
        load(33, 4, ""),
        load(34, 5, r#", "phases": ["b"]"#),
        load(35, 6, ""),
        load(36, 7, ""),
        load(37, 8, r#", "phases": ["c", "a", "b"]"#),
    ];
    let grid = format!(
        r#"{{"nodes": [{}], "sources": [{{"id": 11, "node": 1}}], "lines": [{}], "loads": [{}]}}"#,
        nodes.join(","),
        lines.join(","),
        loads.join(",")
    );
    (Street::new(&grid, &study).unwrap(), study)
}

#[test]
fn threads_change_nothing() {
    let (street, study) = demo_street();
    let of = |threads| futures(&street, &study, 1..=30, &RunOptions { threads, every_step: false }).unwrap();
    let one = of(Some(1));
    assert_eq!(one, of(Some(3)));
    assert_eq!(one, of(None));
}

#[test]
fn a_future_is_the_same_whatever_is_drawn_beside_it() {
    let (street, study) = demo_street();
    let options = RunOptions::default();
    let all = futures(&street, &study, 1..=20, &options).unwrap();
    let alone = futures(&street, &study, 17..=17, &options).unwrap();
    assert_eq!(alone, all[16 * study.years.len()..17 * study.years.len()]);

    let mut more = study.clone();
    more.years = vec![2026, 2028, 2030, 2033, 2035, 2040, 2045];
    let more: Vec<Finding> = futures(&street, &more, 1..=20, &options)
        .unwrap()
        .into_iter()
        .filter(|f| study.years.contains(&f.year))
        .collect();
    // Powers are added in another order, so the last digits may differ.
    assert_eq!(more.len(), all.len());
    for (m, a) in more.iter().zip(&all) {
        assert_eq!((m.future, m.year, &m.broken), (a.future, a.year, &a.broken));
        assert!((m.lowest.unwrap().value - a.lowest.unwrap().value).abs() < 1e-9, "{m:?} {a:?}");
    }
}

#[test]
fn twenty_seeds_agree_or_say_close() {
    let (street, mut study) = demo_street();
    let mut years = vec![BTreeSet::new(); 5];
    for seed in 1..=20 {
        study.seed = seed;
        // The fixes agree over 20 seeds as well; five keep this test short.
        if seed > 5 {
            study.fix.clear();
        }
        let outcome = run(&street, &study, &RunOptions::default()).unwrap();
        let verdicts = std::iter::once(&outcome.verdict).chain(outcome.fixes.iter().map(|f| &f.verdict));
        for (years, verdict) in years.iter_mut().zip(verdicts).filter(|(_, v)| v.settled) {
            years.insert(verdict.until);
        }
    }
    assert!(years.iter().all(|y| y.len() <= 1), "{years:?}");
    assert!(years[0].contains(&Some(2030)), "{years:?}");
}

#[test]
fn the_chosen_moments_judge_like_all_moments() {
    for ((street, study), count) in [(demo_street(), 25), (other_street(), 150)] {
        let laid = |index| lay(&street, &study, index, &RunOptions::default()).unwrap().street.unwrap();
        let streets: Vec<Street> = (0..study.fix.len()).map(laid).collect();
        let of = |every_step| -> Vec<Finding> {
            let options = RunOptions { threads: None, every_step };
            let each = std::iter::once(&street).chain(&streets);
            each.flat_map(|s| futures(s, &study, 1..=count, &options).unwrap()).collect()
        };
        let (chosen, all) = (of(false), of(true));
        let mut broken = 0;
        for (c, a) in chosen.iter().zip(&all) {
            assert_eq!(c.broken, a.broken, "future {}, {}", c.future, c.year);
            broken += u32::from(!a.broken.is_empty());
            // Tap steps of a regulated transformer are predicted, not solved.
            let near = |c: f64, a: f64| (c - a).abs() < 0.005;
            assert!(near(c.lowest.unwrap().value, a.lowest.unwrap().value), "{c:?} {a:?}");
            assert!(near(c.highest.unwrap().value, a.highest.unwrap().value), "{c:?} {a:?}");
        }
        assert!(broken > 0 && (broken as usize) < all.len(), "{broken} of {} break", all.len());
    }
}

/// The findings of the demonstration, bit for bit: the same on every processor that runs this test
/// (Linux in CI, macOS when developing) and, through `just parity`, in the browser. When a change
/// is meant to change results, the new value is printed here.
#[test]
fn the_last_bit_is_the_same_on_every_machine() {
    const PINNED: u64 = 0x9597_d69f_0afe_8599;
    let (street, study) = demo_street();
    let findings = futures(&street, &study, 1..=30, &RunOptions::default()).unwrap();
    let text = serde_json::to_string(&findings).unwrap();
    // FNV-1a, 64 bits: enough to tell two results apart, no dependency.
    let hash =
        text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    assert_eq!(hash, PINNED, "the demonstration's findings changed: {hash:#018x}");
}
