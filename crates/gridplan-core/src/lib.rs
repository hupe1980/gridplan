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
mod request;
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
pub use judge::{Finding, Limit, Measured, Moment, Reading, Season, Spell};
pub use price::{Decision, Price, Prices, Work};
pub use problem::{Problem, Text};
pub use profile::{Profile, Way, profile};
pub use request::{Kind as RequestKind, MAX_REQUESTS, Offer, Request, ask};
pub use starter::{like, starter};
pub use street::{MAX_ELEMENTS, Street};
pub use study::{
    Cable, Curve, Device, Earthing, FeedIn, Growth, Growths, Homes, Known, Loading, MAX_FILE_BYTES,
    MAX_YEARS, MediumVoltage, Reactive, Study, Tariff, Voltage,
};
pub use verdict::{FirstBreak, LOOKS, State, Verdict, YearCount};

use judge::Steps;
use serde::{Deserialize, Serialize};

/// Broken futures, at most, whose first year that does not hold is calculated at every step.
pub const SAMPLE: usize = 20;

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
    /// The names the export gives the grid's elements, by id; empty for gridflow's JSON.
    pub names: std::collections::BTreeMap<gridflow::Id, String>,
    /// Versions of the programs that calculated.
    pub versions: Versions,
    /// The street with each fix, judged on the same futures.
    pub fixes: Vec<Fixed>,
    /// The name of the cheapest fix that holds to the last year: one with a cost, without limits
    /// under § 14a and with a settled verdict. `None` if there is none or no fix is needed.
    pub cheapest: Option<String>,
    /// Where no fix holds to the last year: the one with a cost that holds longest, the cheaper of
    /// two that hold as long, without limits under § 14a. `None` if it holds no longer than the
    /// street as it is.
    pub longest: Option<String>,
    /// How long a limit stays broken in the first year that does not hold, on the street as it is.
    pub lasting: Option<Lasting>,
    /// The answers to the study's connection requests, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<Offer>,
    /// Every future in every year.
    pub findings: Vec<Finding>,
}

/// How long a limit stays broken in the first year that does not hold, from the broken futures
/// with the lowest numbers, each calculated at every step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lasting {
    /// The year.
    pub year: u16,
    /// Futures calculated, at most [`SAMPLE`].
    pub futures: u32,
    /// The longest time a limit stays broken without a break, in minutes: in the middle future and
    /// in the one where it is longest.
    pub longest: [u32; 2],
    /// Futures whose voltage passes EN 50160's weekly test, see [`Measured::en50160`].
    pub en50160: u32,
    /// The share of all broken futures that would pass it, as these fit it at 95 % (Clopper &
    /// Pearson 1934): the futures calculated are drawn like any others.
    pub passing: [f64; 2],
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
    let lasting = lasting(street, study, &verdict, &findings, options)?;
    let mut assumptions = ASSUMPTIONS.to_vec();
    let known = Device::ALL.iter().any(|d| street.have(*d) > 0);
    let solar = street.roofs() > 0 || street.share(study, Device::Solar, u16::MAX) > 0.0;
    let used = [
        (!street.filled.is_empty() && !street.four_wire(), home::NEUTRAL),
        (street.four_wire(), home::FOUR_WIRE),
        (study.medium_voltage.is_none(), home::MEDIUM_FIXED),
        (street.roofs() > 0, home::ROOFS),
        (known, home::KNOWN),
        (study.tariff.is_some(), home::TARIFF),
        (study.feed_in.is_none() && solar, home::FEED_FULL),
        (study.reactive.is_none() && solar, home::REACTIVE_NONE),
        (study.feed_in.is_some(), home::FEED_CAPPED),
        (study.reactive.as_ref().is_some_and(|r| r.curve == Curve::CosPhiP), home::REACTIVE),
        (study.reactive.as_ref().is_some_and(|r| r.curve == Curve::QU), home::REACTIVE_Q_U),
    ];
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
    let offers = fixes.iter().map(offer).collect::<Vec<_>>();
    let mut answered = Vec::with_capacity(study.request.len());
    for request in &study.request {
        let first = |problems: Vec<Problem>| {
            problems.into_iter().next().unwrap_or_else(|| Problem::new("request", Text::same(String::new())))
        };
        answered.push(request::ask(street, study, request, options).map_err(first)?);
    }
    if !answered.is_empty() {
        assumptions.push(request::ASSUMED);
    }
    Ok(Outcome {
        cheapest: cheapest(study, &verdict, &offers),
        longest: longest(study, &verdict, &offers),
        verdict,
        study: study.clone(),
        hints: street.hints.clone(),
        assumptions,
        homes: street.homes(),
        roofs: street.roofs(),
        filled: street.filled.clone(),
        transformers: street.model.transformers.iter().map(|t| t.id).collect(),
        not_judged: street.unrated.clone(),
        names: street.names.clone(),
        versions: Versions { gridplan: env!("CARGO_PKG_VERSION").into(), gridflow: gridflow::VERSION.into() },
        fixes,
        lasting,
        offers: answered,
        findings,
    })
}

/// One future in one year, calculated at every step: how long each limit stays broken, and EN
/// 50160's weekly test. `None` if the study has no such year.
///
/// # Errors
/// As for [`run`].
pub fn measure(
    street: &Street,
    study: &Study,
    future: u32,
    year: u16,
    options: &RunOptions,
) -> Result<Option<Measured>, Problem> {
    let Some(y) = study.years.iter().position(|of| *of == year) else { return Ok(None) };
    judge::measure(street, study, future, y, Some(threads(options))).map(Some).map_err(|e| refused(&e))
}

/// How long a limit stays broken in the first year of a verdict that does not hold, from the
/// first [`SAMPLE`] broken futures by number among the findings. `None` if every year holds.
///
/// # Errors
/// As for [`run`].
pub fn lasting(
    street: &Street,
    study: &Study,
    verdict: &Verdict,
    findings: &[Finding],
    options: &RunOptions,
) -> Result<Option<Lasting>, Problem> {
    let Some(year) = verdict.first_break.as_ref().map(|first| first.year) else { return Ok(None) };
    let broken = findings.iter().filter(|f| f.year == year && !f.broken.is_empty());
    let mut sample: Vec<u32> = broken.map(|f| f.future).collect();
    sample.sort_unstable();
    sample.dedup();
    sample.truncate(SAMPLE);
    let mut longest = Vec::with_capacity(sample.len());
    let mut en50160 = 0;
    for future in &sample {
        let Some(measured) = measure(street, study, *future, year, options)? else { return Ok(None) };
        longest.push(measured.spells.iter().map(|s| s.longest).max().unwrap_or(0));
        en50160 += u32::from(measured.en50160);
    }
    longest.sort_unstable();
    let (Some(middle), Some(most)) = (longest.get(longest.len().saturating_sub(1) / 2), longest.last())
    else {
        return Ok(None);
    };
    let futures = sample.len() as u32;
    let passing = verdict::range(en50160, futures);
    Ok(Some(Lasting { year, futures, longest: [*middle, *most], en50160, passing }))
}

fn threads(options: &RunOptions) -> usize {
    options.threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, Into::into))
}

/// What gridflow refuses about a grid, as a problem of the study.
fn refused(e: &gridflow::Error) -> Problem {
    let first = problem::refused(e).into_iter().next();
    first.unwrap_or_else(|| Problem::new(problem::grid(), Text::same(e.to_string())))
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
    let mut work = fixed.work(fix);
    if fix.balance_phases {
        // As the cable rule: the first futures, here only drawn, in the last year.
        let last = study.years.len().saturating_sub(1);
        let counts: Vec<u32> = (1..=LOOKS[0])
            .map(|future| {
                judge::draw(&fixed, study, future, judge::Steps::None).turned.get(last).copied().unwrap_or(0)
            })
            .collect();
        let total: u32 = counts.iter().sum();
        let others = fix.second_cable.is_some() || fix.second_cable_to.is_some() || fix.changes_transformer();
        if total == 0 && !others && !fix.limit_14a {
            return nothing(Text::new(
                "no house connection needs turning: the phases of every feeder are as even as turning can make them",
                "Kein Hausanschluss muss gedreht werden: Die Phasen jedes Abgangs sind so gleich belastet, wie Drehen es erreicht.",
            ));
        }
        work.turned = (total > 0).then(|| total.div_ceil(counts.len() as u32));
    }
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

/// The name of the fix that holds longest where none holds to the last year, as in
/// [`Outcome::longest`].
pub fn longest(study: &Study, without: &Verdict, fixes: &[(&Verdict, Option<f64>)]) -> Option<String> {
    if cheapest(study, without, fixes).is_some() || without.until == study.years.last().copied() {
        return None;
    }
    let costed =
        study.fix.iter().zip(fixes).filter(|(fix, (v, _))| !fix.limit_14a && v.until > without.until);
    let costed = costed.filter_map(|(fix, (v, eur))| Some((v.until, (*eur)?, &fix.name)));
    let longest = costed.min_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)));
    longest.map(|(.., name)| name.clone())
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
    outcome["longest"] = serde_json::json!(longest(study, &verdict, &offers));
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
    let threads = threads(options);
    // Enough futures at a time to keep all cores busy, few enough to stay small in memory.
    let moments = if options.every_step { 1_000 } else { 60 } * study.years.len();
    let at_once =
        (2_000_000 / (moments * (street.connections.len() + street.judged.len()) * 3)).clamp(1, 100);
    let numbers: Vec<u32> = numbers.collect();
    let mut findings = Vec::with_capacity(numbers.len() * study.years.len());
    for some in numbers.chunks(at_once) {
        let steps = if options.every_step { Steps::Every } else { Steps::Chosen };
        let drawn = in_parallel(some, threads, |future| judge::draw(street, study, *future, steps));
        let judged = judge::judge(street, &street.grid, study, &drawn, Some(threads));
        findings.extend(judged.map_err(|e| refused(&e))?);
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
