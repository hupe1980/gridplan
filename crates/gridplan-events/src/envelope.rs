//! Events as [CloudEvents 1.0](https://github.com/cloudevents/spec/blob/v1.0.2/cloudevents/spec.md).
//!
//! ```
//! use gridplan_events::{STREET_WITHDRAWN, envelope, payload::{Reason, StreetWithdrawn}};
//!
//! let at = "2026-12-11T06:30:00Z".parse().unwrap();
//! let data = StreetWithdrawn { study: "kirchweg.toml".into(), reason: Reason::Removed };
//! let event = envelope::build(&STREET_WITHDRAWN, "1", "https://plan.example", "kirchweg.toml", at, &data).unwrap();
//! let read: StreetWithdrawn = envelope::open(&STREET_WITHDRAWN, &envelope::to_json(&event)).unwrap().1;
//! assert_eq!(read, data);
//! ```

use crate::{Classification, EventType};
use cloudevents_kit::ext::CLASSIFICATION_LEVELS;
use cloudevents_kit::{Classifications, Data, Profile};
pub use cloudevents_kit::{Event, Refusal};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// What every event of gridplan carries.
const COMPLETE: Profile = Profile::new()
    .require(&["time", "subject", "partitionkey", "dataschema"])
    .classification(Classifications { levels: CLASSIFICATION_LEVELS, regulations: &[], categories: &[] });

/// An event of this type about `subject`, which is also its partition key. `id` is unique within
/// `source`.
///
/// # Errors
/// An attribute `CloudEvents` does not allow.
pub fn build(
    kind: &EventType,
    id: &str,
    source: &str,
    subject: &str,
    time: jiff::Timestamp,
    data: &impl Serialize,
) -> Result<Event, Refusal> {
    Event::builder(id, source, kind.name)
        .dataschema(kind.dataschema)
        .subject(subject)
        .partitionkey(subject)
        .time(time)
        .datacontenttype("application/json")
        .data(Data::json(data)?)
        .dataclassification(kind.classification.as_str())
        .build()
}

/// The event as one JSON document, `application/cloudevents+json`.
pub fn to_json(event: &Event) -> Vec<u8> {
    cloudevents_kit::json::to_vec(event)
}

/// Reads one JSON document as an event of this type.
///
/// # Errors
/// Another type or schema, a missing attribute, a classification below the type's, or data that
/// does not fit.
pub fn open<T: DeserializeOwned>(kind: &EventType, json: &[u8]) -> Result<(Event, T), Refusal> {
    let event = cloudevents_kit::json::from_slice(json)?;
    let unknown =
        |attribute: &str, value: &str| Refusal::Unknown { attribute: attribute.into(), value: value.into() };
    if event.ty() != kind.name {
        return Err(unknown("type", event.ty()));
    }
    COMPLETE.check(&event)?;
    if event.dataschema() != Some(kind.dataschema) {
        return Err(unknown("dataschema", event.dataschema().unwrap_or_default()));
    }
    let level = event.classification()?.and_then(|c| Classification::parse(c.level));
    if level.is_none_or(|level| level < kind.classification) {
        let reason = "is below the level of the type";
        return Err(Refusal::Invalid { attribute: "dataclassification".into(), reason });
    }
    let data = serde_json::from_slice(event.data().map_or(&[], Data::as_bytes));
    let data =
        data.map_err(|_| Refusal::Invalid { attribute: "data".into(), reason: "does not fit its schema" })?;
    Ok((event, data))
}
