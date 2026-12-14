//! `gridplan-core` as the WebAssembly module inside a report: JSON in, JSON out.
//!
//! | Export | Takes | Returns |
//! |---|---|---|
//! | `input(len)` | the length of a request in bytes | where to write it |
//! | `call()` | nothing | where the answer is: pointer in the high 32 bits, length in the low |
//!
//! Both buffers belong to the module; an answer stands until the next call. The module imports
//! nothing. A request is a [`Request`]; the answer is `{"ok": …}` or `{"problems": […]}`.
#![deny(unsafe_code)]

use gridplan_core::{Finding, LOOKS, Laid, Moment, Problem, RunOptions, Street, Study, Text, Verdict};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// What the page asks.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    /// Reads the grid for a study. Everything after works on it.
    Open {
        /// The grid file.
        grid: String,
        /// The study.
        study: Box<Study>,
    },
    /// Puts a fix into the street: the nodes its second cables lead to, what it builds and costs,
    /// or why it does nothing. This study and those of all later requests may differ from the one
    /// opened in growth, accepted share, voltage band and seed.
    Lay {
        /// The study.
        study: Box<Study>,
        /// The fix, by its place in the study.
        fix: usize,
    },
    /// Judges futures `from` to `to`.
    Futures {
        /// The study.
        study: Box<Study>,
        /// The fix, by its place in the study; none for the street as it is.
        fix: Option<usize>,
        /// The nodes its second cables lead to by a rule, as `lay` said.
        #[serde(default)]
        cables: Vec<i64>,
        /// First future, from 1.
        from: u32,
        /// Last future.
        to: u32,
    },
    /// The verdict over findings.
    Verdict {
        /// The study.
        study: Box<Study>,
        /// The findings.
        findings: Vec<Finding>,
    },
    /// The cheapest fix that holds to the last year, and where none does the one that holds longest.
    Cheapest {
        /// The study.
        study: Box<Study>,
        /// The verdict of the street as it is.
        without: Verdict,
        /// The verdict of every fix, and its cost in euros if it is known.
        fixes: Vec<(Verdict, Option<f64>)>,
    },
    /// The voltage along the street at a moment of a finding.
    Profile {
        /// The study.
        study: Box<Study>,
        /// The fix.
        fix: Option<usize>,
        /// The nodes its second cables lead to by a rule, as `lay` said.
        #[serde(default)]
        cables: Vec<i64>,
        /// The finding.
        finding: Finding,
        /// The moment.
        at: Moment,
    },
    /// One future in one year at every step: how long each limit stays broken, and EN 50160.
    Measure {
        /// The study.
        study: Box<Study>,
        /// The fix.
        fix: Option<usize>,
        /// The nodes its second cables lead to by a rule, as `lay` said.
        #[serde(default)]
        cables: Vec<i64>,
        /// The future.
        future: u32,
        /// The year.
        year: u16,
    },
    /// How long a limit stays broken in the first year that does not hold, on the street as it is.
    Lasting {
        /// The study.
        study: Box<Study>,
        /// The street's findings so far.
        findings: Vec<Finding>,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Answer<T> {
    Ok(T),
    Problems(Vec<Problem>),
}

fn problem(message: impl ToString) -> Vec<Problem> {
    let message = message.to_string();
    let de = format!("Der Rechenkern versteht die Anfrage nicht. Die Meldung: „{message}“");
    vec![Problem::new(Text::new("request", "Anfrage"), Text::new(message, de))]
}

/// Answers a request, keeping the opened street between calls.
pub fn answer(street: &mut Opened, request: &[u8]) -> String {
    let answer = serde_json::from_slice(request).map_err(problem).and_then(|r| reply(street, r));
    let text = match answer {
        Ok(value) => serde_json::to_string(&Answer::Ok(value)),
        Err(problems) => serde_json::to_string(&Answer::<()>::Problems(problems)),
    };
    text.unwrap_or_default()
}

fn reply(opened: &mut Opened, request: Request) -> Result<serde_json::Value, Vec<Problem>> {
    let (Request::Open { study, .. }
    | Request::Lay { study, .. }
    | Request::Futures { study, .. }
    | Request::Verdict { study, .. }
    | Request::Cheapest { study, .. }
    | Request::Profile { study, .. }
    | Request::Measure { study, .. }
    | Request::Lasting { study, .. }) = &request;
    let problems = study.problems();
    if !problems.is_empty() {
        return Err(problems);
    }
    let value = match request {
        Request::Open { grid, study } => {
            *opened = Opened { street: Some(Street::new(&grid, &study)?), fixed: BTreeMap::new() };
            serde_json::to_value(LOOKS)
        }
        Request::Lay { study, fix } => {
            let laid = gridplan_core::lay(opened.with(None, &[], &study)?, &study, fix, &options());
            let Laid { street, work, price, missing } = laid.map_err(|p| vec![p])?;
            let (cables, left_out) = street.map_or_else(|why| (Vec::new(), Some(why)), |s| (s.cables, None));
            Ok(serde_json::json!({
                "cables": cables, "left_out": left_out, "work": work, "price": price, "missing": missing,
            }))
        }
        Request::Futures { study, fix, cables, from, to } => {
            let street = opened.with(fix, &cables, &study)?;
            let found = gridplan_core::futures(street, &study, from..=to, &options());
            serde_json::to_value(found.map_err(|p| vec![p])?)
        }
        Request::Verdict { study, findings } => {
            serde_json::to_value(Verdict::of(&findings, &study.years, study.accept))
        }
        Request::Cheapest { study, without, fixes } => {
            let offers: Vec<_> = fixes.iter().map(|(verdict, eur)| (verdict, *eur)).collect();
            let cheapest = gridplan_core::cheapest(&study, &without, &offers);
            let longest = gridplan_core::longest(&study, &without, &offers);
            Ok(serde_json::json!({ "cheapest": cheapest, "longest": longest }))
        }
        Request::Profile { study, fix, cables, finding, at } => {
            let street = opened.with(fix, &cables, &study)?;
            serde_json::to_value(gridplan_core::profile(street, &study, &finding, at))
        }
        Request::Measure { study, fix, cables, future, year } => {
            let street = opened.with(fix, &cables, &study)?;
            serde_json::to_value(
                gridplan_core::measure(street, &study, future, year, &options()).map_err(|p| vec![p])?,
            )
        }
        Request::Lasting { study, findings } => {
            let street = opened.with(None, &[], &study)?;
            let verdict = Verdict::of(&findings, &study.years, study.accept);
            let found = gridplan_core::lasting(street, &study, &verdict, &findings, &options());
            serde_json::to_value(found.map_err(|p| vec![p])?)
        }
    };
    value.map_err(problem)
}

fn options() -> RunOptions {
    RunOptions { threads: Some(1), ..RunOptions::default() }
}

/// The street the page opened.
#[derive(Default)]
pub struct Opened {
    street: Option<Street>,
    /// It with a fix, the last one asked for of each; building one takes as long as some futures.
    fixed: BTreeMap<usize, Street>,
}

impl Opened {
    /// The street with a fix and second cables to these nodes.
    fn with(&mut self, fix: Option<usize>, cables: &[i64], study: &Study) -> Result<&Street, Vec<Problem>> {
        let street = self.street.as_ref().ok_or_else(|| problem("no such street; open one first"))?;
        let Some(fix) = fix else { return Ok(street) };
        if self.fixed.get(&fix).is_none_or(|fixed| fixed.cables != cables) {
            self.fixed.insert(fix, street.with_cables(study, fix, cables)?);
        }
        Ok(&self.fixed[&fix])
    }
}

#[derive(Default)]
struct State {
    request: Vec<u8>,
    answer: String,
    street: Opened,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Makes room for a request and says where to write it.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn input(len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|state| {
        state.request = vec![0; len];
        state.request.as_mut_ptr()
    })
}

/// Answers the request written to [`input`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn call() -> u64 {
    STATE.with_borrow_mut(|state| {
        let request = std::mem::take(&mut state.request);
        state.answer = answer(&mut state.street, &request);
        ((state.answer.as_ptr() as u64) << 32) | state.answer.len() as u64
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_request_is_answered_with_a_problem() {
        let mut street = Opened::default();
        for request in [&b"\xff"[..], b"{}", b"{\"open\": {}}"] {
            assert!(answer(&mut street, request).starts_with("{\"problems\":["));
        }
        let study = Study::from_toml(gridplan_core::demo::STUDY).unwrap();
        let early = serde_json::json!({"futures": {"study": study, "fix": null, "from": 1, "to": 1}});
        assert!(answer(&mut street, early.to_string().as_bytes()).contains("open one first"));
    }
}
