//! The data of the events.

use serde::{Deserialize, Serialize};

/// The data of [`crate::STREET_ANSWERED`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreetAnswered {
    /// The study's file, the street's identity in its folder.
    pub study: String,
    /// The street's name.
    pub name: String,
    /// Homes in the street.
    pub homes: u32,
    /// The last year up to which it holds without a fix; `None` if it does not hold in the first.
    pub until: Option<u16>,
    /// Whether more futures could not plausibly change `until`.
    pub settled: bool,
    /// The share of futures that may break a limit.
    pub accept: f64,
    /// The counts behind it.
    pub years: Vec<Year>,
    /// What breaks first; `None` if the street holds to the end.
    pub first_break: Option<FirstBreak>,
    /// The cheapest stated fix that lasts to the last year, if one is known.
    pub cheapest: Option<Fix>,
    /// What was decided for the street. Who decided and why stays in the study.
    pub decided: Option<Decided>,
}

/// The count of one year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Year {
    /// The year.
    pub year: u16,
    /// Futures in which a limit breaks.
    pub broken: u32,
    /// Futures drawn.
    pub futures: u32,
}

/// What breaks first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FirstBreak {
    /// The first year in which more futures break a limit than accepted.
    pub year: u16,
    /// The limit broken in most of them.
    pub limit: Limit,
}

/// A limit of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limit {
    /// A voltage below the band.
    LowVoltage,
    /// A voltage above the band.
    HighVoltage,
    /// A cable or transformer above its rating.
    Overload,
    /// The power flow has no solution.
    NoSolution,
}

/// A fix and its cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fix {
    /// Its name in the study.
    pub name: String,
    /// Its cost in euros.
    pub eur: f64,
}

/// A decided fix.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decided {
    /// Its name in the study.
    pub name: String,
    /// The year from which it is in service.
    pub year: u16,
    /// Its cost in euros, if it is known.
    pub eur: Option<f64>,
}

/// The data of [`crate::STREET_WITHDRAWN`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreetWithdrawn {
    /// The study's file.
    pub study: String,
    /// Why its answer no longer stands.
    pub reason: Reason,
}

/// Why an answer no longer stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The study or its grid is refused as it is now.
    Refused,
    /// The study is gone.
    Removed,
}
