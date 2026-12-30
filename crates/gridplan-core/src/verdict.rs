//! From findings to an answer: until which year, how sure, and what breaks first.

use crate::judge::{Finding, Limit, Season};
use crate::problem::{Text, text};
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
    /// The share of broken futures that fits these counts, at 95 % over all looks together
    /// (Clopper & Pearson 1934, Bonferroni): the year is open exactly while the accepted share lies
    /// within it.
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

/// Until when a street holds if another share of futures may break a limit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Share {
    /// The accepted share.
    pub accept: f64,
    /// The last year up to which it holds; `None` if it does not hold in the first.
    pub until: Option<u16>,
    /// Whether the futures drawn settle it.
    pub settled: bool,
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
    /// The counts as a sentence: "A limit breaks in 3 of 10 futures by 2035 and in 9 of 10 by 2045."
    pub said: Text,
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
                    range: range(broken, futures, ERROR),
                    state: state(broken, futures, accept),
                }
            })
            .collect();
        let first = first(&counts, accept);
        let Share { until, settled, .. } = at(&counts, accept);
        Verdict {
            until,
            settled,
            first_break: first.and_then(|f| first_break(findings, years[f])),
            said: said(&counts, first),
            years: counts,
        }
    }

    /// The same counts held against another accepted share. The range of each count holds for every
    /// share at once, so nothing is drawn for it.
    pub fn at(&self, accept: f64) -> Share {
        at(&self.years, accept)
    }
}

/// The first of these years that does not hold.
fn first(years: &[YearCount], accept: f64) -> Option<usize> {
    years.iter().position(|c| f64::from(c.broken) > accept * f64::from(c.futures))
}

fn at(years: &[YearCount], accept: f64) -> Share {
    let first = first(years, accept);
    let is = |c: &YearCount, wanted| state(c.broken, c.futures, accept) == wanted;
    let held = years.iter().take(first.unwrap_or(years.len()));
    Share {
        accept,
        until: held.clone().next_back().map(|c| c.year),
        settled: held.clone().all(|c| is(c, State::Holds))
            && first.and_then(|f| years.get(f)).is_none_or(|c| is(c, State::Breaks)),
    }
}

/// The first year that does not hold, or the last one, and the first in which nine in ten futures
/// break, as natural frequencies: tenths of the futures, to the nearest. Ten of ten means all of them.
fn said(years: &[YearCount], first: Option<usize>) -> Text {
    let tenths = |y: &YearCount| match (y.broken, y.futures.max(1)) {
        (broken, futures) if broken == futures => 10,
        (broken, futures) => ((broken * 20 + futures) / (futures * 2)).min(9),
    };
    let share = |y: &YearCount| match (y.broken, tenths(y)) {
        (0, _) => {
            Text::new(format!("none of {} futures", y.futures), format!("keiner von {} Zukünften", y.futures))
        }
        (_, 0) => Text::new("fewer than 1 of 10 futures", "weniger als 1 von 10 Zukünften"),
        (_, n) => text!("{n} of 10 futures", "{n} von 10 Zukünften"),
    };
    let Some(year) = first.and_then(|f| years.get(f)).or(years.last()) else { return Text::same("") };
    let (at, Text { en, de }) = (year.year, share(year));
    let now = tenths(year);
    let most = years.iter().find(|y| y.broken * 10 >= y.futures * 9 && y.year > at && tenths(y) > now);
    let [more_en, more_de] = most.map_or([String::new(), String::new()], |y| {
        let (year, Text { en, de }) = (y.year, share(y));
        [format!(", in {year} in {en}"), format!(", {year} in {de}")]
    });
    text!("In {at} a limit breaks in {en}{more_en}.", "{at} reißt in {de} eine Grenze{more_de}.")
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

/// The exact interval of a share, wrong in at most `error` of all cases on either side.
pub(crate) fn range(k: u32, n: u32, error: f64) -> [f64; 2] {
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
    let low = if k == 0 { 0.0 } else { solve(&|p| 1.0 - at_most(k - 1, n, p) < error) };
    let high = if k == n { 1.0 } else { solve(&|p| at_most(k, n, p) > error) };
    [low, high]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exact_interval_matches_published_values() {
        // Clopper-Pearson, 95 %: 10 of 100 is 4.90 % to 17.62 %; 0 of 100 is 0 to 3.62 %.
        let [low, high] = range(10, 100, 0.025);
        assert!((low - 0.0490).abs() < 1e-4 && (high - 0.1762).abs() < 1e-4, "{low} {high}");
        let [low, high] = range(0, 100, 0.025);
        assert!(low == 0.0 && (high - 0.0362).abs() < 1e-4, "{high}");
        assert!((range(1_000, 1_000, 0.025)[0] - 0.9963).abs() < 1e-4);
        // The interval of the misses is the mirror image.
        let ([low, high], [miss, most]) = (range(823, 1_000, 0.025), range(177, 1_000, 0.025));
        assert!((low - (1.0 - most)).abs() < 1e-9 && (high - (1.0 - miss)).abs() < 1e-9, "{low} {high}");
        assert!(low < 0.823 && high > 0.823);
    }

    #[test]
    fn natural_frequencies_neither_hide_nor_overstate() {
        let said = |broken, futures| {
            let year = |year| YearCount { year, broken, futures, range: [0.0, 1.0], state: State::Breaks };
            said(&[year(2030)], Some(0)).de
        };
        assert!(said(175, 200).contains("9 von 10"), "{}", said(175, 200));
        assert!(said(67, 100).contains("7 von 10"));
        assert!(said(199, 200).contains("9 von 10") && said(200, 200).contains("10 von 10"));
        assert!(said(4, 100).contains("weniger als 1 von 10") && said(5, 100).contains("1 von 10"));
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
    fn a_year_is_open_exactly_while_its_range_holds_the_accepted_share() {
        for n in LOOKS {
            for k in 0..=n / 3 {
                let [low, high] = range(k, n, ERROR);
                let open = low < 0.10 && 0.10 < high;
                assert_eq!(state(k, n, 0.10) == State::Open, open, "{k} of {n}");
            }
        }
    }

    #[test]
    fn another_accepted_share_reads_the_same_counts() {
        let year = |year, broken| YearCount {
            year,
            broken,
            futures: 100,
            range: range(broken, 100, ERROR),
            state: state(broken, 100, 0.10),
        };
        let years = [year(2026, 0), year(2030, 9), year(2035, 40)];
        let found = [0.05, 0.10, 0.20, 0.5].map(|accept| at(&years, accept));
        let found = found.map(|Share { until, settled, .. }| (until, settled));
        // 9 of 100 fits 5 % and 10 % alike, but not 20 %; 40 of 100 fits 50 %.
        assert_eq!(
            found,
            [(Some(2026), false), (Some(2030), false), (Some(2030), true), (Some(2035), false)]
        );
        assert_eq!(at(&years[2..], 0.05), Share { accept: 0.05, until: None, settled: true });
    }

    #[test]
    fn a_range_read_after_stopping_early_still_holds_the_true_share() {
        // Stopping when the count is clear favours extreme counts; a plain 95 % range misses more.
        for truth in [0.05, 0.12, 0.17] {
            let (mut missed, runs) = (0_u32, 1_000_u32);
            for run in 0..runs {
                let mut draw = crate::draw::Draw::keyed(&[7, u64::from(run)]);
                let (mut broken, mut drawn) = (0, 0);
                for look in LOOKS {
                    broken += (drawn..look).filter(|_| draw.unit() < truth).count() as u32;
                    drawn = look;
                    if state(broken, drawn, 0.10) != State::Open {
                        break;
                    }
                }
                let [low, high] = range(broken, drawn, ERROR);
                missed += u32::from(!(low..=high).contains(&truth));
            }
            assert!(f64::from(missed) / f64::from(runs) <= 0.05, "{missed} of {runs} at {truth}");
        }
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
