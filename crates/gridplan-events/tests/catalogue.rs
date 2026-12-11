//! Names, schemas, types and the envelope say the same.
#![cfg(feature = "envelope")]
#![allow(clippy::unwrap_used)]

use gridplan_events::payload::{
    Decided, FirstBreak, Fix, Limit, Reason, StreetAnswered, StreetWithdrawn, Year,
};
use gridplan_events::{ALL, STREET_ANSWERED, STREET_WITHDRAWN, envelope, find, schema};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn answered() -> StreetAnswered {
    StreetAnswered {
        study: "a.toml".into(),
        name: "A".into(),
        homes: 55,
        until: Some(2030),
        settled: true,
        accept: 0.1,
        years: vec![Year { year: 2030, broken: 6, futures: 100 }],
        first_break: Some(FirstBreak { year: 2035, limit: Limit::LowVoltage }),
        cheapest: Some(Fix { name: "Trafo".into(), eur: 37_500.0 }),
        decided: Some(Decided { name: "Kabel".into(), year: 2029, eur: None }),
    }
}

/// The fields of a value are exactly those its closed schema asks for.
fn fits(value: &Value, schema: &Value) {
    match value {
        Value::Object(fields) => {
            assert_eq!(schema["additionalProperties"], false);
            let wanted: BTreeSet<_> =
                schema["required"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            assert_eq!(fields.keys().map(String::as_str).collect::<BTreeSet<_>>(), wanted);
            fields.iter().for_each(|(name, field)| fits(field, &schema["properties"][name]));
        }
        Value::Array(items) => items.iter().for_each(|item| fits(item, &schema["items"])),
        _ => {
            if let Some(allowed) = schema["enum"].as_array() {
                assert!(allowed.contains(value), "{value}");
            }
        }
    }
}

#[test]
fn a_schema_describes_what_is_sent() {
    let samples =
        [json!(answered()), json!(StreetWithdrawn { study: "a.toml".into(), reason: Reason::Refused })];
    for (event, sample) in ALL.iter().zip(samples) {
        let schema: Value = serde_json::from_str(schema(event).unwrap()).unwrap();
        assert_eq!(schema["$id"], event.dataschema);
        assert!(event.dataschema.ends_with(&format!("/v1/{}.json", event.name)));
        assert_eq!(find(event.name), Some(event));
        fits(&sample, &schema);
    }
}

#[test]
fn what_is_incomplete_or_another_type_is_refused() {
    let at = "2026-12-11T06:30:00Z".parse().unwrap();
    let event =
        envelope::build(&STREET_ANSWERED, "1", "urn:gridplan:test", "a.toml", at, &answered()).unwrap();
    let json = envelope::to_json(&event);
    let (read, data) = envelope::open::<StreetAnswered>(&STREET_ANSWERED, &json).unwrap();
    assert_eq!((read.subject(), read.partitionkey(), data), (Some("a.toml"), Some("a.toml"), answered()));
    assert!(envelope::open::<StreetWithdrawn>(&STREET_WITHDRAWN, &json).is_err());
    for missing in ["time", "subject", "partitionkey", "dataschema", "dataclassification", "data"] {
        let mut less: Value = serde_json::from_slice(&json).unwrap();
        less.as_object_mut().unwrap().remove(missing);
        let less = serde_json::to_vec(&less).unwrap();
        assert!(envelope::open::<StreetAnswered>(&STREET_ANSWERED, &less).is_err(), "{missing}");
    }
    let public = String::from_utf8(json).unwrap().replace("\"internal\"", "\"public\"");
    assert!(envelope::open::<StreetAnswered>(&STREET_ANSWERED, public.as_bytes()).is_err());
}
