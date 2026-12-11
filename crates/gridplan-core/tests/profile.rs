//! The voltage along the street belongs to the finding it is drawn for.
#![allow(clippy::unwrap_used, clippy::panic)]

use gridplan_core::{Finding, RunOptions, Street, Study, demo, futures, lay, profile};

#[test]
fn the_profile_holds_the_lowest_voltage_where_and_when_it_was_found() {
    let study = Study::from_toml(demo::STUDY).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let options = RunOptions::default();
    let fixed =
        (0..study.fix.len()).map(|index| lay(&street, &study, index, &options).unwrap().street.unwrap());
    for street in std::iter::once(street.clone()).chain(fixed) {
        let finding = &futures(&street, &study, 3..=3, &RunOptions::default()).unwrap()[2];
        // As the report does: the finding comes back from JSON.
        let finding: Finding = serde_json::from_str(&serde_json::to_string(finding).unwrap()).unwrap();
        for reading in [finding.lowest.unwrap(), finding.highest.unwrap()] {
            let profile = profile(&street, &study, &finding, reading.at).unwrap();
            assert_eq!((profile.nodes.len(), profile.lines.len()), (51, 50));
            let at = profile.nodes.iter().find(|n| n.node == reading.element).unwrap();
            let phase = ["a", "b", "c"]
                .iter()
                .position(|p| serde_json::to_value(reading.phase).unwrap().as_str() == Some(*p));
            let value = at.voltage[phase.unwrap()].unwrap();
            assert!((value - reading.value).abs() < 1e-6, "{value} {reading:?}");
        }
    }
}

#[test]
fn the_way_to_a_house_is_the_length_or_else_the_resistance_of_its_cable() {
    let study = Study::from_toml(demo::STUDY).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let finding = &futures(&street, &study, 1..=1, &RunOptions::default()).unwrap()[0];
    // 24 sections of 20 m with 0.206 ohm per km. One line without a length, and all count as ohm.
    let unknown = Street::new(&demo::STREET.replacen("\"length_m\": 35, ", "", 1), &study).unwrap();
    for (street, metres, way) in [(&street, true, 480.0), (&unknown, false, 24.0 * 0.020 * 0.206)] {
        let profile = profile(street, &study, finding, finding.lowest.unwrap().at).unwrap();
        assert_eq!((profile.metres, profile.nodes[0].before, profile.nodes[0].distance), (metres, None, 0.0));
        let last = profile.nodes.iter().find(|n| n.node == 124).unwrap();
        assert!((last.distance - way).abs() < 1e-9, "{}", last.distance);
        assert_eq!(last.before, Some(123));
    }
}

#[test]
fn a_study_reads_the_same_from_json() {
    let study = Study::from_toml(demo::STUDY).unwrap();
    assert_eq!(Study::from_json(&serde_json::to_string(&study).unwrap()).unwrap(), study);
    assert!(Study::from_json("{}").is_err());
    let wrong = serde_json::to_string(&Study { accept: 2.0, ..study }).unwrap();
    assert_eq!(Study::from_json(&wrong).unwrap_err()[0].place.en, "accept");
}
