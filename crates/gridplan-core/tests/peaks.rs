//! The peaks behind an answer, and the loads that never change.
#![allow(clippy::unwrap_used)]

use gridplan_core::{Group, Outcome, RunOptions, Street, Study, demo, run};

fn answer(study: &str, threads: usize) -> Outcome {
    let study = Study::from_toml(study).unwrap();
    let options = RunOptions { threads: Some(threads), ..RunOptions::default() };
    run(&Street::new(demo::STREET, &study).unwrap(), &study, &options).unwrap()
}

#[test]
fn groups_peak_apart_grow_and_do_not_depend_on_the_threads() {
    let study = demo::STUDY.split("[[fix]]").next().unwrap();
    let outcome = answer(study, 8);
    assert_eq!(outcome.peaks, answer(study, 1).peaks);
    let of = |group: Group| outcome.peaks.iter().filter(move |p| p.group == group);
    for group in [Group::HeatPump, Group::Car] {
        let all: Vec<_> = of(group).collect();
        assert!(all.windows(2).all(|p| p[0].count <= p[1].count && p[0].kw <= p[1].kw), "{all:?}");
        assert!(all.iter().all(|p| p.simultaneity.is_none_or(|g| g > 0.0 && g <= 1.0)), "{all:?}");
    }
    // Many cars charge less at once than few: what a planner's simultaneity factor says.
    let cars: Vec<_> = of(Group::Car).filter_map(|p| p.simultaneity).collect();
    assert!(cars.first() > cars.last(), "{cars:?}");
    let all = of(Group::All).next_back().unwrap();
    let apart: f64 =
        [Group::Household, Group::HeatPump, Group::Car].map(|g| of(g).next_back().unwrap().kw).iter().sum();
    assert!(all.kw <= apart && all.count == outcome.homes, "{all:?} {apart}");
}

#[test]
fn fixed_loads_are_named_with_their_power() {
    let mut grid: serde_json::Value = serde_json::from_str(demo::STREET).unwrap();
    grid["loads"][0]["p_w"] = 7500.into();
    let id = grid["loads"][0]["id"].as_u64().unwrap();
    let study =
        demo::STUDY.replace("count = { 2124 = 6 }", &format!("count = {{ 2124 = 6 }}\nfixed = [{id}]"));
    let study = Study::from_toml(study.split("[[fix]]").next().unwrap()).unwrap();
    let outcome =
        run(&Street::new(&grid.to_string(), &study).unwrap(), &study, &RunOptions::default()).unwrap();
    assert_eq!(outcome.fixed.len(), 1);
    assert!((outcome.fixed[0].kw - 7.5).abs() < 1e-9, "{:?}", outcome.fixed);
}
