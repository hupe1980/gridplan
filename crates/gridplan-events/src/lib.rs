//! The events of gridplan: their names, schemas and classification.
//!
//! An event says that the answer of a street is another than before, or no longer stands. A reader
//! that keeps the last event of every street knows all answers.
//!
//! ```
//! let answered = gridplan_events::find("de.gridplan.street.answered").unwrap();
//! assert_eq!(answered, &gridplan_events::STREET_ANSWERED);
//! assert!(gridplan_events::schema(answered).unwrap().contains(answered.dataschema));
//! ```
//!
//! Without features the crate has no dependencies. `serde` adds the `payload` types, `envelope`
//! builds and opens them as [CloudEvents 1.0](https://cloudevents.io).
#![cfg_attr(not(feature = "serde"), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "envelope")]
pub mod envelope;
#[cfg(feature = "serde")]
pub mod payload;

/// How widely an event may be passed on, lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Classification {
    /// Anyone may read it.
    Public,
    /// Inside the organisation.
    Internal,
    /// Whoever needs it.
    Confidential,
    /// The narrowest circle.
    Restricted,
}

impl Classification {
    /// Every level, lowest first.
    pub const ALL: [Classification; 4] = [Self::Public, Self::Internal, Self::Confidential, Self::Restricted];

    /// The value of the attribute `dataclassification`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
            Self::Confidential => "confidential",
            Self::Restricted => "restricted",
        }
    }

    /// The level of an attribute value; an unknown one has none.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.as_str() == value)
    }
}

/// One type of event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct EventType {
    /// The attribute `type`.
    pub name: &'static str,
    /// The attribute `dataschema`: where the schema of the data is published, with its major version.
    pub dataschema: &'static str,
    /// The lowest classification an event of this type may have.
    pub classification: Classification,
    /// Whether it is about a person.
    pub personal: bool,
}

/// The answer of a street is its first or another than before. Subject: the study's file.
pub const STREET_ANSWERED: EventType = EventType {
    name: "de.gridplan.street.answered",
    dataschema: "https://hupe1980.github.io/gridplan/schemas/events/v1/de.gridplan.street.answered.json",
    classification: Classification::Internal,
    personal: false,
};

/// The last answer of a street no longer stands. Subject: the study's file.
pub const STREET_WITHDRAWN: EventType = EventType {
    name: "de.gridplan.street.withdrawn",
    dataschema: "https://hupe1980.github.io/gridplan/schemas/events/v1/de.gridplan.street.withdrawn.json",
    classification: Classification::Internal,
    personal: false,
};

/// Every type.
pub const ALL: [EventType; 2] = [STREET_ANSWERED, STREET_WITHDRAWN];

/// The type of this name.
pub fn find(name: &str) -> Option<&'static EventType> {
    ALL.iter().find(|event| event.name == name)
}

/// The JSON Schema of the data of one of [`ALL`].
pub fn schema(event: &EventType) -> Option<&'static str> {
    match event.name {
        "de.gridplan.street.answered" => Some(include_str!("../schemas/v1/de.gridplan.street.answered.json")),
        "de.gridplan.street.withdrawn" => {
            Some(include_str!("../schemas/v1/de.gridplan.street.withdrawn.json"))
        }
        _ => None,
    }
}
