//! A street built four-wire from its stated earthing: checked, asked, calculated against the neutral.
#![allow(clippy::unwrap_used)]

use gridplan_core::{RunOptions, Street, Study, demo, futures, measure};

const CABLE: &str = "\n[cable]\nneutral = 1.0\nsource = \"NAYY 4x150\"\ndate = \"2026-12\"\n";
const EARTHING: &str = "\n[earthing]\ncustomer_ohm = 10\nsource = \"Fundamenterder\"\ndate = \"2026-12\"\n";

fn with(added: &str) -> Result<Study, Vec<gridplan_core::Problem>> {
    Study::from_toml(&format!("{}{added}", demo::STUDY.split("[[fix]]").next().unwrap()))
}

fn places(added: &str) -> Vec<String> {
    with(added).unwrap_err().iter().map(|p| p.place.en.clone()).collect()
}

#[test]
fn an_earthing_out_of_range_or_without_its_neutral_is_refused() {
    let four = format!("{CABLE}{EARTHING}");
    assert_eq!(places(&four.replace("customer_ohm = 10", "customer_ohm = -1")), ["earthing.customer_ohm"]);
    assert_eq!(places(&four.replace("customer_ohm = 10", "customer_ohm = 1001")), ["earthing.customer_ohm"]);
    assert_eq!(places(&four.replace("\"Fundamenterder\"", "\"\"")), ["earthing.source"]);
    assert_eq!(places(EARTHING), ["earthing"]);
    let stated = |field: &str| {
        four.replace("source = \"Fundamenterder\"", &format!("{field}\nsource = \"Fundamenterder\""))
    };
    assert_eq!(places(&stated("transformer_ohm = 101")), ["earthing.transformer_ohm"]);
    assert_eq!(places(&stated("earth_ohm_m = 0.5")), ["earthing.earth_ohm_m"]);
    assert!(with(&stated("transformer_ohm = 2\nearth_ohm_m = 1000")).is_ok());
    assert!(with(&four).is_ok());
}

#[test]
fn the_resistance_is_asked_the_source_is_not() {
    let question = |added: &str| with(&format!("{CABLE}{added}")).unwrap().question();
    let base = question(EARTHING);
    assert_ne!(base, question(""));
    assert_ne!(base, question(&EARTHING.replace("= 10", "= 30")));
    assert_eq!(base, question(&EARTHING.replace("Fundamenterder", "Messung").replace("2026-12", "2027-01")));
}

#[test]
fn a_four_wire_street_judges_against_the_neutral_and_says_how_far_it_rises() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let three = with(CABLE).unwrap();
    let four = with(&format!("{CABLE}{EARTHING}")).unwrap();
    let (street3, street4) =
        (Street::new(demo::STREET, &three).unwrap(), Street::new(demo::STREET, &four).unwrap());
    assert!(!street3.four_wire());
    assert!(street4.four_wire());
    let measured3 = measure(&street3, &three, 3, 2040, &options).unwrap().unwrap();
    let measured4 = measure(&street4, &four, 3, 2040, &options).unwrap().unwrap();
    assert_eq!(measured3.neutral_v, None);
    let rise = measured4.neutral_v.unwrap();
    assert!(rise > 0.5 && rise < 50.0, "the neutral rises by {rise} V");
    // Earthed at every home, the neutral carries less than the folded-in zero sequence.
    assert!(measured4.within >= measured3.within - 0.05);
}

#[test]
fn a_four_wire_street_needs_an_earthed_star_point() {
    let four = with(&format!("{CABLE}{EARTHING}")).unwrap();
    let ungrounded = demo::STREET.replace("\"winding_to\": \"yn\"", "\"winding_to\": \"y\"");
    assert_ne!(ungrounded, demo::STREET);
    let problems = Street::new(&ungrounded, &four).err().unwrap();
    assert!(problems.iter().any(|p| p.message.en.contains("star point")), "{problems:?}");
}

#[test]
fn the_answer_states_the_four_wire_build() {
    let study = with(&format!("{CABLE}{EARTHING}")).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let outcome = gridplan_core::run(&street, &study, &options).unwrap();
    assert!(outcome.assumptions.iter().any(|a| a.text.en.contains("four-wire, TN-C-S")));
    assert!(!outcome.assumptions.iter().any(|a| a.text.en.contains("R0 = R1 + 3 RN")));
    let answer = gridplan_core::text::answer(&outcome);
    assert!(answer.contains("Four-wire: every cable's neutral 1 of a phase"), "{answer}");
    assert!(answer.contains("solidly at the transformer, over earth of 100 Ω·m"), "{answer}");
}

#[test]
fn an_earthed_transformer_and_the_earth_move_the_neutral_and_are_named() {
    let options = RunOptions { threads: Some(4), ..RunOptions::default() };
    let rise = |field: &str| {
        let earthing = EARTHING.replace("source", &format!("{field}\nsource"));
        let study = with(&format!("{CABLE}{earthing}")).unwrap();
        let street = Street::new(demo::STREET, &study).unwrap();
        (measure(&street, &study, 3, 2040, &options).unwrap().unwrap().neutral_v.unwrap(), study)
    };
    let (solid, _) = rise("");
    let (earthed, study) = rise("transformer_ohm = 2\nearth_ohm_m = 1000");
    assert!((earthed - solid).abs() > 1e-6, "{earthed} against {solid}");
    let street = Street::new(demo::STREET, &study).unwrap();
    let outcome = gridplan_core::run(&street, &study, &options).unwrap();
    let answer = gridplan_core::text::answer(&outcome);
    assert!(answer.contains("2 Ω at the transformer, over earth of 1000 Ω·m"), "{answer}");
}

#[test]
fn the_chosen_moments_judge_a_four_wire_street_like_all_of_them() {
    let study = with(&format!("{CABLE}{EARTHING}")).unwrap();
    let street = Street::new(demo::STREET, &study).unwrap();
    let of = |every_step| {
        let found = futures(&street, &study, 1..=40, &RunOptions { threads: None, every_step }).unwrap();
        found.into_iter().map(|f| (f.future, f.year, f.broken)).collect::<Vec<_>>()
    };
    assert_eq!(of(false), of(true));
}
