//! The answer in words.

use crate::area::Plan;
use crate::judge::{Finding, Limit, Measured, Reading, Season};
use crate::problem::{Text, printable};
use crate::verdict::{FirstBreak, State, Verdict};
use crate::{Device, Fixed, Group, Hint, Lasting, Offer, Outcome, Peak, RequestKind, Share, Street};
use std::collections::BTreeMap;
use std::fmt::Write;

/// The answer, the counts behind it and what was not judged.
pub fn answer(outcome: &Outcome) -> String {
    let Verdict { years, first_break, .. } = &outcome.verdict;
    let futures = years.first().map_or(0, |y| y.futures);
    let accept = outcome.study.accept * 100.0;
    let mut text = headline(&outcome.verdict);
    let _ = write!(text, "\n{}", outcome.verdict.said.en);
    if let Some(first) = first_break {
        let count = years.iter().find(|y| y.year == first.year).map_or(0, |y| y.broken);
        let _ = write!(
            text,
            "\nIn {} a limit breaks in {count} of {futures} futures; {accept} % are accepted.",
            first.year
        );
        let _ = write!(text, "\nFirst: {}.", describe(first, outcome));
        if let Some(lasting) = outcome.lasting.as_ref().filter(|l| l.year == first.year) {
            let _ = write!(text, "\n{}", lasting.said.en);
        }
    }
    text.push('\n');
    for year in years {
        let state = match year.state {
            State::Holds => "holds",
            State::Breaks => "breaks",
            State::Open => "close",
        };
        let [low, high] = year.range.map(|share| share * 100.0);
        let _ = write!(
            text,
            "\n  {}  {:>4} of {futures}  {state:<6}  {low:.0} to {high:.0} %",
            year.year, year.broken
        );
    }
    text.push_str(&shares(&outcome.shares));
    text.push_str(&comparison(outcome));
    text.push_str(&decided(outcome));
    text.push_str(&requests(outcome));
    let _ = write!(text, "\n\n{} homes, {futures} futures, seed {}.", outcome.homes, outcome.study.seed);
    text.push_str(&sums(outcome));
    text.push_str(&stated(outcome));
    if outcome.roofs > 0 {
        let _ = write!(text, "\n{} generators of the grid are read as solar systems.", outcome.roofs);
    }
    if !outcome.not_judged.is_empty() {
        let lines = numbers(&outcome.not_judged);
        let _ = write!(text, "\nNot judged, because the grid gives no rating: lines {lines}.");
    }
    text.push_str(&hints(&outcome.hints));
    text
}

/// Until when the street holds at other accepted shares.
fn shares(shares: &[Share]) -> String {
    let said: Vec<String> = (shares.iter())
        .map(|Share { accept, until, settled }| {
            let until = until.map_or("not even in the first year".into(), |year| format!("until {year}"));
            format!("at {:.0} % {until}{}", accept * 100.0, if *settled { "" } else { " (close)" })
        })
        .collect();
    if said.is_empty() {
        String::new()
    } else {
        format!("\n\nHolds at another accepted share: {}.", said.join("; "))
    }
}

/// How long a limit stays broken, in a sentence.
pub(crate) fn lasting(lasting: &Lasting, limit: Limit) -> Text {
    let Lasting { futures, en50160, passing, longest: [middle, most], .. } = lasting;
    // EN 50160 judges voltage only: under an overload it says how the voltage fares.
    let voltage = matches!(limit, Limit::LowVoltage | Limit::HighVoltage);
    let [low, high] = passing.map(|share| format!("{:.0}", share * 100.0));
    let (pass, which) = match *en50160 {
        n if n == *futures => (format!("all {n} pass"), format!("allen {n}")),
        0 => ("none passes".into(), "keiner".into()),
        n => (format!("{n} pass"), format!("{n} von ihnen")),
    };
    let only = if voltage { "" } else { " (it judges the voltage only)" };
    let test = if voltage {
        format!("Die Spannung besteht in {which} die Wochenprüfung der EN 50160.")
    } else {
        format!("Die EN 50160 prüft nur die Spannung: Sie besteht in {which} die Wochenprüfung.")
    };
    Text::new(
        format!(
            "How long: {} at a time in the middle of {futures} broken futures, {} at most, at every step; {pass} EN 50160's weekly test{only}, so {low} to {high} % of all broken futures would.",
            span(*middle),
            span(*most)
        ),
        format!(
            "Am Stück reißt eine Grenze typisch {}, höchstens {}: {futures} gerissene Zukünfte, jeder Zehn-Minuten-Schritt durchgerechnet. {test} Unter allen gerissenen Zukünften wären es {low} bis {high} %.",
            dauer(*middle),
            dauer(*most)
        ),
    )
}

/// A time in minutes in German: "40 Minuten", "2 Stunden", "2 Std. 10 Min.".
fn dauer(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} Minuten"),
        (1, 0) => "1 Stunde".into(),
        (h, 0) => format!("{h} Stunden"),
        (h, m) => format!("{h} Std. {m} Min."),
    }
}

/// What stands behind the counts: the peaks of the year that breaks first, otherwise of the last,
/// and the loads that never change.
fn sums(outcome: &Outcome) -> String {
    let last = outcome.verdict.years.last().map(|y| y.year);
    let year = outcome.verdict.first_break.as_ref().map(|first| first.year).or(last);
    let mut text = String::new();
    let peaks: Vec<String> = (outcome.peaks.iter())
        .filter(|p| Some(p.year) == year && p.count > 0)
        .map(|Peak { group, count, kw, simultaneity, .. }| {
            let what = match group {
                Group::Household => "homes without devices",
                Group::HeatPump => "heat pumps",
                Group::Car => "cars",
                Group::All => "homes with all devices",
            };
            let factor = simultaneity.map_or(String::new(), |g| format!(", simultaneity {g:.2}"));
            format!("\n  {count:>4} {what:<22} {kw:>6.0} kW{factor}")
        })
        .collect();
    if let Some(year) = year.filter(|_| !peaks.is_empty()) {
        let _ = write!(
            text,
            "\nHighest ten minutes of the cold days in {year}, middle of 100 futures:{}",
            peaks.concat()
        );
    }
    if !outcome.fixed.is_empty() {
        let kw: f64 = outcome.fixed.iter().map(|f| f.kw).sum();
        let ids: Vec<_> = outcome.fixed.iter().map(|f| f.id).collect();
        let _ = write!(text, "\nFixed at every moment: {kw:.1} kW in all, numbers {}.", numbers(&ids));
    }
    text
}

/// What the study states beyond the grid: wiring, medium voltage, loading, tariff.
fn stated(outcome: &Outcome) -> String {
    let mut text = String::new();
    if let (Some(cable), Some(earthing)) = (&outcome.study.cable, &outcome.study.earthing) {
        let _ = write!(
            text,
            "\nFour-wire: every cable's neutral {} of a phase ({}, {}), earthed through {} Ω at every home, {} at the transformer, over earth of {} Ω·m ({}, {}).",
            cable.neutral,
            printable(&cable.source),
            printable(&cable.date),
            earthing.customer_ohm,
            earthing.transformer_ohm.map_or("solidly".into(), |ohm| format!("{ohm} Ω")),
            earthing.earth_ohm_m.unwrap_or(100.0),
            printable(&earthing.source),
            printable(&earthing.date)
        );
    } else if let Some(cable) = outcome.study.cable.as_ref().filter(|_| !outcome.filled.is_empty()) {
        let _ = write!(
            text,
            "\nThe neutral of {} cables is taken as {} of a phase: {}, {}.",
            outcome.filled.len(),
            cable.neutral,
            printable(&cable.source),
            printable(&cable.date)
        );
    }
    if let Some(mv) = &outcome.study.medium_voltage {
        let _ = write!(
            text,
            "\nMedium voltage: {:.1} % on the cold days, {:.1} % on the clear day: {}, {}.",
            mv.winter * 100.0,
            mv.summer * 100.0,
            printable(&mv.source),
            printable(&mv.date)
        );
    }
    if let Some(loading) = &outcome.study.loading {
        let _ = write!(
            text,
            "\nLoading allowed: transformers {:.0} %, cables {:.0} % of their rating: {}, {}.",
            loading.transformer * 100.0,
            loading.cable * 100.0,
            printable(&loading.source),
            printable(&loading.date)
        );
    }
    if let Some(feed_in) = &outcome.study.feed_in {
        let _ = write!(
            text,
            "\nNew solar systems send at most {:.0} % of their rated power into the street{}: {}, {}.",
            feed_in.solar * 100.0,
            feed_in.years.map_or(String::new(), |years| format!(
                " for {years} year{} after they arrive",
                if years == 1 { "" } else { "s" }
            )),
            printable(&feed_in.source),
            printable(&feed_in.date)
        );
    }
    if let Some(shaving) = &outcome.study.peak_shaving {
        let _ = write!(
            text,
            "\nPeak shaving: solar systems count with at most {:.0} % of their module power: {}, {}.",
            shaving.solar * 100.0,
            printable(&shaving.source),
            printable(&shaving.date)
        );
    }
    if let Some(reactive) = &outcome.study.reactive {
        let _ = write!(
            text,
            "\nNew solar systems draw reactive power by {}, down to cos φ {:.2} at rated power: {}, {}.",
            match reactive.curve {
                crate::Curve::CosPhiP => "cos φ(P)",
                crate::Curve::QU => "Q(U), from 1.03 of the rated voltage up",
            },
            reactive.solar,
            printable(&reactive.source),
            printable(&reactive.date)
        );
    }
    if let Some(tariff) = &outcome.study.tariff {
        let _ = write!(
            text,
            "\n{:.0} % of cars wait for a cheap window from {}, their starts spread over {} min: {}, {}.",
            tariff.share * 100.0,
            printable(&tariff.from),
            tariff.spread,
            printable(&tariff.source),
            printable(&tariff.date)
        );
    }
    text
}

/// Up to ten numbers of elements.
fn numbers(ids: &[gridflow::Id]) -> String {
    let some: Vec<String> = ids.iter().take(10).map(ToString::to_string).collect();
    let more = ids.len().saturating_sub(10);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    format!("{}{more}", some.join(", "))
}

/// What to look at before trusting an answer.
fn hints(hints: &[Hint]) -> String {
    if hints.is_empty() {
        return String::new();
    }
    let mut text = String::from("\n\nLook at these before you trust an answer; they may be right:");
    for hint in hints {
        let _ = write!(text, "\n  {}", hint.text.en);
        if !hint.elements.is_empty() {
            let _ = write!(text, " (numbers {})", numbers(&hint.elements));
        }
    }
    text
}

/// One line per fix, and the cheapest that holds.
fn comparison(outcome: &Outcome) -> String {
    let Some(last) = outcome.study.years.last().filter(|_| !outcome.fixes.is_empty()) else {
        return String::new();
    };
    let names = outcome.fixes.iter().map(|f| f.fix.name.chars().count());
    let width = names.max().unwrap_or(0);
    let mut text = String::from("\n\nWith a fix, on the same futures:\n");
    for fixed in &outcome.fixes {
        if let Some(why) = &fixed.left_out {
            let _ = write!(text, "\n  {:<width$}  does nothing here: {}", fixed.fix.name, why.en);
            continue;
        }
        let until = fixed.verdict.until.map_or("not now".into(), |year| format!("until {year}"));
        let close = if fixed.verdict.settled { "" } else { " (close)" };
        let cost = match &fixed.price {
            Some(price) => format!("{} EUR", euros(price.eur)),
            None if fixed.work.builds() => "no cost known".into(),
            None => "builds nothing".into(),
        };
        let cable = built(fixed);
        let missing =
            fixed.missing.as_ref().map_or(String::new(), |missing| format!("; {}", missing.text.en));
        let next = match &fixed.verdict.first_break {
            Some(first) => {
                format!("{}: {}", first.year, what(first, is_transformer(first, outcome), &outcome.names))
            }
            None => "holds in every year examined".into(),
        };
        let bridge = if fixed.is_bridge() { "; a bridge, the duty to reinforce stays" } else { "" };
        let until = format!("{until}{close}");
        let _ = write!(
            text,
            "\n  {:<width$}  {until:<18}  {cost:>14}  {next}{cable}{missing}{bridge}",
            fixed.fix.name
        );
    }
    match &outcome.cheapest {
        Some(name) => {
            let _ = write!(text, "\n\nCheapest that holds until {last}: {name}.");
            let fixed = outcome.fixes.iter().find(|f| &f.fix.name == name);
            let breaks = outcome.verdict.first_break.as_ref();
            if let Some((months, first)) = fixed.and_then(|f| f.months).zip(breaks) {
                let start = crate::price::start(first.year, months);
                let _ = write!(text, " To be in service from {}, start by {start}.", first.year);
            }
        }
        None if outcome.verdict.until == Some(*last) => {}
        None => {
            let _ = write!(
                text,
                "\n\nNo fix is known to hold until {last} at a stated cost, bridges and close calls aside."
            );
            let longest =
                outcome.longest.as_ref().and_then(|name| outcome.fixes.iter().find(|f| &f.fix.name == name));
            if let Some(fixed) = longest {
                let (until, eur) =
                    (fixed.verdict.until.unwrap_or_default(), fixed.price.as_ref().map_or(0.0, |p| p.eur));
                let _ = write!(
                    text,
                    "\nLongest: {} until {until}, {} EUR; after that it needs more.",
                    fixed.fix.name,
                    euros(eur)
                );
            }
        }
    }
    text
}

/// What a fix builds, to follow a semicolon.
fn built(Fixed { fix, work, .. }: &Fixed) -> String {
    let mut text = String::new();
    if work.cable {
        let to = if work.cable_to.len() == 1 { "node" } else { "nodes" };
        let _ = write!(text, "; second cable to {to} {}", numbers(&work.cable_to));
        text.push_str(&work.cable_m.map_or(String::new(), |m| format!(", {m:.0} m")));
    }
    if !work.cable && fix.second_cable.is_some() {
        text.push_str("; no second cable needed");
    }
    text += &work.transformer_kva.map_or(String::new(), |kva| format!("; transformer {kva} kVA"));
    match work.turned {
        Some(1) => text.push_str("; 1 house connection turned onto other phases"),
        Some(count) => {
            let _ = write!(text, "; {count} house connections turned onto other phases");
        }
        None if fix.balance_phases => text.push_str("; no house connection to turn"),
        None => {}
    }
    text
}

/// The answers to connection requests.
fn requests(outcome: &Outcome) -> String {
    let mut text = String::from(if outcome.offers.is_empty() { "" } else { "\n\nConnection requests:" });
    for Offer { request: r, said, .. } in &outcome.offers {
        let what = match r.kind {
            RequestKind::Load => "load",
            RequestKind::Solar => "solar",
        };
        let kw = r.kw.map_or("how much".into(), |kw| format!("{kw} kW"));
        let _ = write!(
            text,
            "\n  {}, {kw} {what} at node {} from {}: {}",
            printable(&r.name),
            r.node,
            r.year,
            said.en
        );
    }
    text
}

/// What was decided, and what it does not achieve.
fn decided(outcome: &Outcome) -> String {
    let Some(decision) = &outcome.study.decision else { return String::new() };
    let fixed = outcome.fixes.iter().find(|fixed| fixed.fix.name == decision.fix);
    let Some(fixed) = fixed else { return String::new() };
    let plan = Plan::decided(decision, &fixed.fix, &fixed.verdict, &outcome.verdict);
    let plan = Plan { left_out: fixed.left_out.clone(), ..plan };
    let lacks = plan.lacks().iter().fold(String::new(), |all, lack| format!("{all} {lack}"));
    let start = fixed.months.map_or(String::new(), |months| {
        format!(", to be started by {}", crate::price::start(decision.year, months))
    });
    format!(
        "\n\nDecided: {}, in service from {}{start}. {} ({}, {}){lacks}",
        decision.fix, decision.year, decision.reason, decision.by, decision.date
    )
}

/// A whole amount with a comma between thousands.
pub(crate) fn euros(eur: f64) -> String {
    let digits = format!("{eur:.0}");
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn headline(verdict: &Verdict) -> String {
    let last = verdict.years.last().map(|y| y.year);
    let close = if verdict.settled { "" } else { " This is close: other draws could say otherwise." };
    match verdict.until {
        None => format!("Does not hold in {}.{close}", verdict.years.first().map_or(0, |y| y.year)),
        until if until == last => {
            format!("Holds until {}, the last year examined.{close}", last.unwrap_or_default())
        }
        Some(year) => format!("Holds until {year}.{close}"),
    }
}

/// An element by its number, and by the name the export gives it.
pub(crate) fn called(id: gridflow::Id, names: &BTreeMap<gridflow::Id, String>) -> String {
    names.get(&id).map_or_else(|| id.to_string(), |name| format!("{id} \"{}\"", printable(name)))
}

/// What breaks, and where. `transformer` tells whether the element is one.
pub(crate) fn what(first: &FirstBreak, transformer: bool, names: &BTreeMap<gridflow::Id, String>) -> String {
    let place = first.element.map_or(String::new(), |id| called(id, names));
    match first.limit {
        Limit::LowVoltage => format!("too low voltage at node {place}"),
        Limit::HighVoltage => format!("too high voltage at node {place}"),
        Limit::Overload => {
            format!("overload of {} {place}", if transformer { "transformer" } else { "line" })
        }
        Limit::NoSolution => "the street cannot carry the load at all".into(),
    }
}

fn is_transformer(first: &FirstBreak, outcome: &Outcome) -> bool {
    first.element.is_some_and(|id| outcome.transformers.contains(&id))
}

fn describe(first: &FirstBreak, outcome: &Outcome) -> String {
    let season = first.season.map_or("", |s| match s {
        Season::Winter => ", on a cold day",
        Season::Summer => ", on a clear summer day",
    });
    let time = first.minute.map_or(String::new(), |m| format!(" around {}", clock(m)));
    let what = what(first, is_transformer(first, outcome), &outcome.names);
    format!("{what}{season}{time}, in {} futures", first.futures)
}

/// A time in minutes: "40 min", "2 h", "2 h 10 min".
pub fn span(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// The name of a limit in a sentence.
fn named(limit: Limit) -> &'static str {
    match limit {
        Limit::LowVoltage => "too low voltage",
        Limit::HighVoltage => "too high voltage",
        Limit::Overload => "overload",
        Limit::NoSolution => "no solution",
    }
}

/// How long limits stay broken in one future and year, calculated at every step.
fn lasts(text: &mut String, measured: &Measured) {
    if measured.spells.is_empty() {
        let _ = writeln!(text, "      at every step    no limit breaks");
    }
    for spell in &measured.spells {
        let (minutes, longest) = (span(spell.minutes), span(spell.longest));
        let _ = writeln!(text, "      {:<16} {minutes}, at most {longest} at a time", named(spell.limit));
    }
    let passes = if measured.en50160 { "passes" } else { "fails" };
    let _ = writeln!(
        text,
        "      EN 50160         {passes} the weekly test: {:.1} % of 10-minute values within 0.90 to 1.10 at the worst node",
        measured.within * 100.0
    );
    if let Some(volts) = measured.neutral_v {
        let _ = writeln!(text, "      neutral          rises to {volts:.1} V against earth at most");
    }
}

/// One future, year by year, with what each year comes to at every step.
pub fn future(findings: &[Finding], measured: &[Measured], names: &BTreeMap<gridflow::Id, String>) -> String {
    let mut text = String::new();
    for f in findings {
        let state = if f.broken.is_empty() { "holds" } else { "breaks" };
        let _ = writeln!(
            text,
            "{}  {state}: {} heat pumps, {} cars, {} solar systems",
            f.year, f.heat_pumps, f.cars, f.solar
        );
        let mut line = |name: &str, unit: &str, reading: Option<Reading>, digits: usize, scale: f64| {
            if let Some(r) = reading {
                let phase = r.phase.map_or(String::new(), |p| format!(" phase {p}"));
                let season = if r.at.season == Season::Winter {
                    format!("cold day {}", r.at.day)
                } else {
                    "summer day".into()
                };
                let value = r.value * scale;
                let _ = writeln!(
                    text,
                    "      {name:<16} {value:>7.digits$}{unit}  at {}{phase}, {season} {}",
                    called(r.element, names),
                    clock(r.at.minute)
                );
            }
        };
        line("lowest voltage", "", f.lowest, 3, 1.0);
        line("highest voltage", "", f.highest, 3, 1.0);
        line("highest loading", " %", f.loading, 0, 100.0);
        if let Some(measured) = measured.iter().find(|m| m.future == f.future && m.year == f.year) {
            lasts(&mut text, measured);
        }
    }
    text
}

/// A count with its noun: "1 feeder", "2 feeders".
fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The facts of a street, for checking that it was read as meant.
pub fn street(street: &Street) -> String {
    let transformers = street.model.transformers.len();
    let loads = street.connections.iter().filter(|c| c.homes > 0).count();
    let mut text = format!(
        "{} on {}, {}, {}, {}; {} without a rating.",
        counted(street.homes() as usize, "home", "homes"),
        counted(loads, "load", "loads"),
        counted(street.feeders, "feeder", "feeders"),
        counted(transformers, "transformer", "transformers"),
        counted(street.judged.len(), "low-voltage node", "low-voltage nodes"),
        counted(street.unrated.len(), "line", "lines"),
    );
    if let Some(source) = street.model.sources.iter().find(|s| s.status) {
        let _ = write!(
            text,
            "\nMedium voltage from the grid file: {:.1} % at every moment, unless the study states it.",
            source.u_ref_pu * 100.0
        );
    }
    let [heat_pumps, cars, solar] = Device::ALL.map(|d| street.have(d));
    if heat_pumps + cars + solar + street.roofs() > 0 {
        let _ = write!(
            text,
            "\nToday: {heat_pumps} heat pumps, {cars} cars, {solar} homes with solar; {} generators of the grid are read as solar systems.",
            street.roofs()
        );
    }
    if street.four_wire() {
        text.push_str("\nFour-wire: voltages against the neutral, which one-phase loads raise.");
    } else if !street.filled.is_empty() {
        let _ = write!(
            text,
            "\n{} cables get their zero-sequence impedance from the stated neutral.",
            street.filled.len()
        );
    }
    text + &hints(&street.hints)
}

fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}
