//! From findings to an answer: until which year, how sure, and what breaks first.

use crate::judge::{Finding, Limit, Season};
use gridflow::Id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// After how many futures the verdict is looked at.
pub const LOOKS: [u32; 4] = [100, 200, 500, 1_000];
/// Error allowed per look and side: 5 % over all looks and both sides (Bonferroni), so looking
/// early never makes a verdict less certain than stated.
const ERROR: f64 = 0.05 / (2.0 * LOOKS.len() as f64);

/// Whether a year holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The share of broken futures is below the accepted one.
    Holds,
    /// It is above.
    Breaks,
    /// The futures drawn cannot tell.
    Open,
}

/// How many futures break a limit in a year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct YearCount {
    /// The year.
    pub year: u16,
    /// Futures that break a limit.
    pub broken: u32,
    /// Futures drawn.
    pub futures: u32,
    /// The share of broken futures that fits these counts, at 95 % (Clopper & Pearson 1934).
    pub range: [f64; 2],
    /// Whether the year holds.
    pub state: State,
}

/// What breaks first, in the first year that does not hold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FirstBreak {
    /// The year.
    pub year: u16,
    /// The limit broken in most futures.
    pub limit: Limit,
    /// Futures that break this limit.
    pub futures: u32,
    /// The node or branch where it happens most.
    pub element: Option<Id>,
    /// The season it happens in most.
    pub season: Option<Season>,
    /// The middle of the times of day, in minutes since midnight.
    pub minute: Option<u16>,
}

/// The answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    /// The last year up to which the street holds; `None` if it does not hold in the first.
    pub until: Option<u16>,
    /// Whether more futures could not plausibly change `until`.
    pub settled: bool,
    /// The counts behind it.
    pub years: Vec<YearCount>,
    /// What breaks first; `None` if every year holds.
    pub first_break: Option<FirstBreak>,
}

impl Verdict {
    /// The verdict over all findings so far.
    pub fn of(findings: &[Finding], years: &[u16], accept: f64) -> Verdict {
        let counts: Vec<YearCount> = years
            .iter()
            .map(|year| {
                let of_year = findings.iter().filter(|f| f.year == *year);
                let (mut broken, mut futures) = (0, 0);
                for finding in of_year {
                    futures += 1;
                    broken += u32::from(!finding.broken.is_empty());
                }
                YearCount {
                    year: *year,
                    broken,
                    futures,
                    range: range(broken, futures),
                    state: state(broken, futures, accept),
                }
            })
            .collect();
        let holds = |c: &YearCount| f64::from(c.broken) <= accept * f64::from(c.futures);
        let first = counts.iter().position(|c| !holds(c));
        let held = first.unwrap_or(counts.len());
        let settled = counts[..held].iter().all(|c| c.state == State::Holds)
            && first.is_none_or(|f| counts[f].state == State::Breaks);
        Verdict {
            until: held.checked_sub(1).map(|last| years[last]),
            settled,
            first_break: first.and_then(|f| first_break(findings, years[f])),
            years: counts,
        }
    }
}

fn first_break(findings: &[Finding], year: u16) -> Option<FirstBreak> {
    let of_year = || findings.iter().filter(|f| f.year == year);
    let all = [Limit::LowVoltage, Limit::HighVoltage, Limit::Overload, Limit::NoSolution];
    let times = |limit: Limit| of_year().filter(|f| f.broken.contains(&limit)).count() as u32;
    let limit = all.into_iter().rev().max_by_key(|l| times(*l))?;
    let readings: Vec<_> =
        of_year().filter(|f| f.broken.contains(&limit)).filter_map(|f| f.reading(limit)).collect();
    let mut minutes: Vec<u16> = readings.iter().map(|r| r.at.minute).collect();
    minutes.sort_unstable();
    Some(FirstBreak {
        year,
        limit,
        futures: times(limit),
        element: most(readings.iter().map(|r| r.element)),
        season: most(readings.iter().map(|r| r.at.season)),
        minute: minutes.get(minutes.len() / 2).copied(),
    })
}

/// The most frequent value; the smallest among equals.
fn most<T: Ord + Copy>(values: impl Iterator<Item = T>) -> Option<T> {
    let mut counts: BTreeMap<T, u32> = BTreeMap::new();
    values.for_each(|v| *counts.entry(v).or_default() += 1);
    counts.into_iter().rev().max_by_key(|(_, n)| *n).map(|(v, _)| v)
}

fn state(broken: u32, futures: u32, accept: f64) -> State {
    if at_most(broken, futures, accept) <= ERROR {
        State::Holds
    } else if broken > 0 && 1.0 - at_most(broken - 1, futures, accept) <= ERROR {
        State::Breaks
    } else {
        State::Open
    }
}

/// Probability of at most `k` hits in `n` draws of probability `p`.
fn at_most(k: u32, n: u32, p: f64) -> f64 {
    if k >= n {
        return 1.0;
    }
    // Counting the misses instead keeps `(1 - p)^n` above the smallest number there is.
    if p > 0.5 {
        return 1.0 - at_most(n - k - 1, n, 1.0 - p);
    }
    let odds = p / (1.0 - p);
    let mut term = (0..n).fold(1.0, |t, _| t * (1.0 - p));
    let mut sum = term;
    for i in 0..k {
        term *= f64::from(n - i) / f64::from(i + 1) * odds;
        sum += term;
    }
    sum.min(1.0)
}

/// The exact 95 % interval of a share.
pub(crate) fn range(k: u32, n: u32) -> [f64; 2] {
    let solve = |keep_low: &dyn Fn(f64) -> bool| {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..40 {
            let middle = f64::midpoint(low, high);
            if keep_low(middle) { low = middle } else { high = middle }
        }
        f64::midpoint(low, high)
    };
    if n == 0 {
        return [0.0, 1.0];
    }
    let low = if k == 0 { 0.0 } else { solve(&|p| 1.0 - at_most(k - 1, n, p) < 0.025) };
    let high = if k == n { 1.0 } else { solve(&|p| at_most(k, n, p) > 0.025) };
    [low, high]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exact_interval_matches_published_values() {
        // Clopper-Pearson, 95 %: 10 of 100 is 4.90 % to 17.62 %; 0 of 100 is 0 to 3.62 %.
        let [low, high] = range(10, 100);
        assert!((low - 0.0490).abs() < 1e-4 && (high - 0.1762).abs() < 1e-4, "{low} {high}");
        let [low, high] = range(0, 100);
        assert!(low == 0.0 && (high - 0.0362).abs() < 1e-4, "{high}");
        assert!((range(1_000, 1_000)[0] - 0.9963).abs() < 1e-4);
        // The interval of the misses is the mirror image.
        let ([low, high], [miss, most]) = (range(823, 1_000), range(177, 1_000));
        assert!((low - (1.0 - most)).abs() < 1e-9 && (high - (1.0 - miss)).abs() < 1e-9, "{low} {high}");
        assert!(low < 0.823 && high > 0.823);
    }

    #[test]
    fn a_year_is_settled_only_by_clear_counts() {
        assert_eq!(state(2, 100, 0.10), State::Holds);
        assert_eq!(state(3, 100, 0.10), State::Open);
        assert_eq!(state(17, 100, 0.10), State::Open);
        assert_eq!(state(19, 100, 0.10), State::Breaks);
        assert_eq!(state(100, 1_000, 0.10), State::Open);
    }

    #[test]
    fn stopping_early_keeps_the_promised_error() {
        // A street whose true risk is just the accepted one must not be called in more than 5 %.
        let (mut wrong, runs) = (0_u32, 2_000_u32);
        for run in 0..runs {
            let mut draw = crate::draw::Draw::keyed(&[u64::from(run)]);
            let (mut broken, mut drawn) = (0, 0);
            for look in LOOKS {
                broken += (drawn..look).filter(|_| draw.unit() < 0.10).count() as u32;
                drawn = look;
                if state(broken, drawn, 0.10) != State::Open {
                    wrong += 1;
                    break;
                }
            }
        }
        assert!(f64::from(wrong) / f64::from(runs) <= 0.05, "{wrong} of {runs}");
    }
}
