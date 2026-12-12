//! Planning for low-voltage distribution grids: until which year does a street hold as heat
//! pumps, electric cars and solar arrive, and what breaks first?
//!
//! A [`Street`] is a grid with homes, a [`Study`] what is assumed, with sources. [`run`] draws
//! futures, judges each year with full unbalanced power flows
//! ([`gridflow`](https://docs.rs/gridflow)) and stops when the [`Verdict`] is settled.
//!
//! ```
//! let study = gridplan_core::Study::from_toml(gridplan_core::demo::STUDY).unwrap();
//! let street = gridplan_core::Street::new(gridplan_core::demo::STREET, &study).unwrap();
//! let outcome = gridplan_core::run(&street, &study, &gridplan_core::RunOptions::default()).unwrap();
//! println!("{}", gridplan_core::text::answer(&outcome));
//! ```
//!
//! The same study gives the same counts on every platform and with any number of threads.
//! The crate opens no file, reads no clock and builds for WebAssembly.
//!
//! The [documentation](https://hupe1980.github.io/gridplan/docs/) explains every field of a study,
//! what the model assumes and how it was checked.
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod area;
mod connect;
mod draw;
mod fix;
mod hint;
mod home;
pub mod import;
mod judge;
mod price;
mod problem;
mod profile;
mod starter;
mod street;
mod study;
pub mod text;
mod verdict;
mod watch;

pub use connect::{Connection, MAX_HOMES};
pub use fix::{Cost, Fix, MAX_FIXES};
pub use hint::Hint;
pub use home::{ASSUMPTIONS, Assumption, Words};
pub use judge::{Finding, Limit, Moment, Reading, Season};
pub use price::{Decision, Price, Prices, Work};
pub use problem::{Problem, Text};
pub use profile::{Profile, Way, profile};
pub use starter::{like, starter};
pub use street::{MAX_ELEMENTS, Street};
pub use study::{Cable, Device, Growth, Growths, Homes, Known, MAX_FILE_BYTES, MAX_YEARS, Study, Voltage};
pub use verdict::{FirstBreak, LOOKS, State, Verdict, YearCount};

use serde::{Deserialize, Serialize};

/// The invented street that ships with the program.
pub mod demo {
    /// Its grid file.
    pub const STREET: &str = include_str!("../demo/street.json");
    /// Its study file.
    pub const STUDY: &str = include_str!("../demo/study.toml");
}

/// How to run, without effect on the answer.
#[derive(Clone, Debug, Default)]
pub struct RunOptions {
    /// Worker threads (default: all cores).
    pub threads: Option<usize>,
    /// Calculate every time step instead of those that load the street most. About twenty
    /// times slower; the reference the faster way is tested against.
    pub every_step: bool,
}

/// A finished study: the answer and everything it rests on.
#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    /// The answer.
    pub verdict: Verdict,
    /// What was assumed, as read.
    pub study: Study,
    /// What looks implausible in the grid.
    pub hints: Vec<Hint>,
    /// What the model assumes beyond the study.
    pub assumptions: Vec<Assumption>,
    /// Homes in the street.
    pub homes: u32,
    /// Solar systems the grid file has.
    pub roofs: u32,
    /// Lines whose zero-sequence impedance follows from the neutral the study states.
    pub filled: Vec<gridflow::Id>,
    /// The transformers of the grid; a branch that is none of them is a line.
    pub transformers: Vec<gridflow::Id>,
    /// Lines without a rating, whose loading was not judged.
    pub not_judged: Vec<gridflow::Id>,
    /// Versions of the programs that calculated.
    pub versions: Versions,
    /// The street with each fix, judged on the same futures.
    pub fixes: Vec<Fixed>,
    /// The name of the cheapest fix that holds to the last year: one with a cost, without limits
    /// under § 14a and with a settled verdict. `None` if there is none or no fix is needed.
    pub cheapest: Option<String>,
    /// Every future in every year.
    pub findings: Vec<Finding>,
}

/// The street with a fix.
#[derive(Clone, Debug, Serialize)]
pub struct Fixed {
    /// The fix.
    pub fix: Fix,
    /// Why it does nothing in this street. The verdict is then the one without it, and there are no
    /// findings.
    pub left_out: Option<Text>,
    /// What it builds.
    pub work: Work,
    /// What that costs, if it is known.
    pub price: Option<Price>,
    /// The figure that is missing for a cost although rates are stated.
    pub missing: Option<Text>,
    /// Until when the street holds with it.
    pub verdict: Verdict,
    /// Every future in every year.
    pub findings: Vec<Finding>,
}

impl Fixed {
    /// Whether it only buys time: § 14a limits do not end the duty to reinforce (BK6-22-300,
    /// Anlage 1, Ziffer 6).
    pub fn is_bridge(&self) -> bool {
        self.fix.limit_14a
    }
}

/// Versions of the programs behind an outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Versions {
    /// gridplan.
    pub gridplan: String,
    /// gridflow, the power flow.
    pub gridflow: String,
}

/// Answers a study: the street as it is, and with every fix on the same futures.
///
/// # Errors
/// What `gridflow` refuses about the grid. A single moment without a solution is no error but a
/// broken future.
pub fn run(street: &Street, study: &Study, options: &RunOptions) -> Result<Outcome, Problem> {
    let (verdict, findings) = settle(street, study, options)?;
    let mut assumptions = ASSUMPTIONS.to_vec();
    let known = Device::ALL.iter().any(|d| street.have(*d) > 0);
    let used =
        [(!street.filled.is_empty(), home::NEUTRAL), (street.roofs() > 0, home::ROOFS), (known, home::KNOWN)];
    assumptions.extend(used.into_iter().filter(|(used, _)| *used).map(|(_, assumption)| assumption));
    let mut fixes = Vec::new();
    for (index, fix) in study.fix.iter().enumerate() {
        let laid = lay(street, study, index, options)?;
        fixes.push(match laid.street {
            Err(why) => Fixed {
                fix: fix.clone(),
                left_out: Some(why),
                work: Work::NONE,
                price: None,
                missing: None,
                verdict: verdict.clone(),
                findings: Vec::new(),
            },
            Ok(street) => {
                let (verdict, findings) = settle(&street, study, options)?;
                let (work, price, missing) = (laid.work, laid.price, laid.missing);
                Fixed { fix: fix.clone(), left_out: None, work, price, missing, verdict, findings }
            }
        });
        let more = fix.assumptions().into_iter().filter(|a| !assumptions.contains(a));
        assumptions.extend(more.collect::<Vec<_>>());
    }
    Ok(Outcome {
        cheapest: cheapest(study, &verdict, &fixes.iter().map(offer).collect::<Vec<_>>()),
        verdict,
        study: study.clone(),
        hints: street.hints.clone(),
        assumptions,
        homes: street.homes(),
        roofs: street.roofs(),
        filled: street.filled.clone(),
        transformers: street.model.transformers.iter().map(|t| t.id).collect(),
        not_judged: street.unrated.clone(),
        versions: Versions { gridplan: env!("CARGO_PKG_VERSION").into(), gridflow: gridflow::VERSION.into() },
        fixes,
        findings,
    })
}

/// A street with a fix, and what that builds.
#[derive(Clone, Debug)]
pub struct Laid {
    /// The street with the fix, or why the fix does nothing here.
    pub street: Result<Street, Text>,
    /// What it builds.
    pub work: Work,
    /// What that costs, if it is known.
    pub price: Option<Price>,
    /// The figure that is missing for a cost although rates are stated.
    pub missing: Option<Text>,
}

/// The street with a fix of the study, by its place there. A rule for second cables looks at the
/// first futures with the rest of the fix, to see which feeders need one.
///
/// # Errors
/// As for [`run`], or no such fix.
pub fn lay(street: &Street, study: &Study, index: usize, options: &RunOptions) -> Result<Laid, Problem> {
    let none = || Problem::new("fix", Text::new("no such fix", "Diese Maßnahme gibt es nicht."));
    let (fix, rest) = study.fix.get(index).zip(street.fixed.get(index)).ok_or_else(none)?;
    let nothing = |why: Text| Ok(Laid { street: Err(why), work: Work::NONE, price: None, missing: None });
    let rest = match rest {
        Ok(rest) => rest,
        Err(why) => return nothing(why.clone()),
    };
    let mut fixed = rest.clone();
    if let Some(share) = fix.second_cable {
        let cables = rest.needed(study, share, &futures(rest, study, 1..=LOOKS[0], options)?);
        if !cables.is_empty() {
            let first = |problems: Vec<Problem>| problems.into_iter().next().unwrap_or_else(none);
            fixed = street.with_cables(study, index, &cables).map_err(first)?;
        } else if !fix.changes_transformer() && !fix.limit_14a {
            return nothing(Text::new(
                "no feeder breaks a limit often enough to need a second cable",
                "In keinem Abgang reißt oft genug eine Grenze, um ein zweites Kabel zu brauchen.",
            ));
        }
    }
    let work = fixed.work(fix);
    let (price, missing) = price::price(fix, &work, study);
    Ok(Laid { street: Ok(fixed), work, price, missing })
}

fn offer(fixed: &Fixed) -> (&Verdict, Option<f64>) {
    (&fixed.verdict, fixed.price.as_ref().map(|price| price.eur))
}

/// The name of the cheapest fix that holds to the last year, as in [`Outcome::cheapest`], from
/// the verdict without a fix and verdict and cost of the study's fixes in their order.
pub fn cheapest(study: &Study, without: &Verdict, fixes: &[(&Verdict, Option<f64>)]) -> Option<String> {
    let holds = |v: &Verdict| v.until == study.years.last().copied() && v.settled;
    let costed = study.fix.iter().zip(fixes).filter(|(fix, (v, _))| holds(v) && !fix.limit_14a);
    let costed = costed.filter_map(|(fix, (_, eur))| Some(((*eur)?, &fix.name)));
    let cheapest = costed.min_by(|a, b| a.0.total_cmp(&b.0));
    cheapest.filter(|_| !holds(without)).map(|(_, name)| name.clone())
}

/// Puts another study with the same [`Study::question`] into an [`Outcome`] as JSON: names,
/// sources, costs, the cheapest fix and the decision change, every future stays. `None` if the
/// outcome is for other fixes or damaged.
pub fn restate(outcome: &mut serde_json::Value, study: &Study) -> Option<()> {
    let verdict: Verdict = serde_json::from_value(outcome.get("verdict")?.clone()).ok()?;
    let fixes = outcome.get_mut("fixes")?.as_array_mut()?;
    if fixes.len() != study.fix.len() {
        return None;
    }
    let mut offers = Vec::new();
    for (fixed, fix) in fixes.iter_mut().zip(&study.fix) {
        let work: Work = serde_json::from_value(fixed.get("work")?.clone()).ok()?;
        let nothing = fixed.get("left_out").is_some_and(|why| !why.is_null());
        let (price, missing) = if nothing { (None, None) } else { price::price(fix, &work, study) };
        let verdict: Verdict = serde_json::from_value(fixed.get("verdict")?.clone()).ok()?;
        offers.push((verdict, price.as_ref().map(|price| price.eur)));
        fixed["fix"] = serde_json::json!(fix);
        fixed["price"] = serde_json::json!(price);
        fixed["missing"] = serde_json::json!(missing);
    }
    let offers: Vec<_> = offers.iter().map(|(verdict, eur)| (verdict, *eur)).collect();
    outcome["cheapest"] = serde_json::json!(cheapest(study, &verdict, &offers));
    outcome["study"] = serde_json::json!(study);
    Some(())
}

/// Draws futures until the verdict is settled, at most the last of [`LOOKS`].
fn settle(street: &Street, study: &Study, options: &RunOptions) -> Result<(Verdict, Vec<Finding>), Problem> {
    let mut findings = Vec::new();
    let mut verdict = Verdict::of(&findings, &study.years, study.accept);
    let mut drawn = 0;
    for look in LOOKS {
        findings.extend(futures(street, study, drawn + 1..=look, options)?);
        drawn = look;
        verdict = Verdict::of(&findings, &study.years, study.accept);
        if verdict.settled {
            break;
        }
    }
    Ok((verdict, findings))
}

/// The findings of some futures, by number from 1. A future is the same whichever others are
/// drawn with it.
///
/// # Errors
/// As for [`run`].
pub fn futures(
    street: &Street,
    study: &Study,
    numbers: std::ops::RangeInclusive<u32>,
    options: &RunOptions,
) -> Result<Vec<Finding>, Problem> {
    let threads =
        options.threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, Into::into));
    // Enough futures at a time to keep all cores busy, few enough to stay small in memory.
    let moments = if options.every_step { 1_000 } else { 60 } * study.years.len();
    let at_once =
        (2_000_000 / (moments * (street.connections.len() + street.judged.len()) * 3)).clamp(1, 100);
    let numbers: Vec<u32> = numbers.collect();
    let mut findings = Vec::with_capacity(numbers.len() * study.years.len());
    for some in numbers.chunks(at_once) {
        let drawn =
            in_parallel(some, threads, |future| judge::draw(street, study, *future, options.every_step));
        let judged = judge::judge(street, &street.grid, study, &drawn, Some(threads));
        findings.extend(judged.map_err(|e| {
            let first = problem::refused(&e).into_iter().next();
            first.unwrap_or_else(|| Problem::new(problem::grid(), Text::same(e.to_string())))
        })?);
    }
    Ok(findings)
}

/// The grid with the loads of one finding's moment, to check it with another program.
/// `None` if the study has no such year.
pub fn snapshot(street: &Street, study: &Study, finding: &Finding, at: Moment) -> Option<gridflow::Model> {
    judge::snapshot(street, study, finding.future, finding.year, at)
}

/// `f` of every item, in order, on up to `threads` threads.
fn in_parallel<T: Sync, R: Send>(items: &[T], threads: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if threads <= 1 || items.len() <= 1 {
        return items.iter().map(f).collect();
    }
    std::thread::scope(|scope| {
        let share = items.len().div_ceil(threads);
        let work: Vec<_> =
            items.chunks(share).map(|part| scope.spawn(|| part.iter().map(&f).collect::<Vec<R>>())).collect();
        work.into_iter()
            .flat_map(|w| w.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    })
}
