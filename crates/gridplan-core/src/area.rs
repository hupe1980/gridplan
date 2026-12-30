//! Many streets: which one first, and what it costs by when.

use crate::fix::Fix;
use crate::price::{Decision, LENGTH, Missing, Price, Work, start};
use crate::problem::{Problem, Text, printable};
use crate::study::{Growths, Voltage};
use crate::verdict::FirstBreak;
use crate::{Study, Verdict, Versions};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Arc;

/// The first line of the [`table`].
pub const TABLE_HEAD: &str = "study;street;homes;holds until;close;breaks in;first;futures broken;futures drawn;cheapest;cheapest eur;measure;decided;in service from;start by;measure holds until;cable m;transformer kVA;regulated;connections turned;cable eur;transformer eur;measure eur;missing;problem";

/// The streets of an area, answered one by one.
#[derive(Clone, Debug, Serialize)]
pub struct Area {
    /// What the area is called.
    pub name: String,
    /// The answered streets: the first to break leads, streets that last come at the end.
    pub streets: Vec<AreaStreet>,
    /// Studies without an answer.
    pub refused: Vec<Refused>,
    /// Counts and costs of every examined year.
    pub years: Vec<AreaYear>,
    /// What has to be built, by period. The sums are those of the streets' plans.
    pub build: Vec<Period>,
    /// When work on the streets' plans has to begin, by year; what begins at an unknown time last.
    pub starts: Vec<Start>,
    /// The figures that are missing, those most streets lack first.
    pub missing: Vec<Gap>,
    /// What most of the streets assume; `None` if none was answered.
    pub assumed: Option<Assumed>,
    /// Studies that assume something else, so that their order among the others says less.
    pub others: Vec<String>,
    /// Versions of the programs that calculated.
    pub versions: Option<Versions>,
}

/// One street and its answer.
#[derive(Clone, Debug, Serialize)]
pub struct AreaStreet {
    /// The study file.
    pub file: String,
    /// What the street is called: its name, or the file's.
    pub name: String,
    /// Homes in the street.
    pub homes: u32,
    /// Until when it holds.
    pub verdict: Verdict,
    /// Whether the element that breaks first is a transformer.
    pub transformer: bool,
    /// The name the export gives the element that breaks first, if it gives one.
    pub named: Option<String>,
    /// The cheapest fix that holds to the last year. `None` if none is known or none is needed.
    pub cheapest: Option<Priced>,
    /// The fix the street counts with: the decided one, otherwise the cheapest, otherwise the one
    /// that holds longest. `None` if the street holds and nothing was decided, or if no fix with a
    /// cost holds longer than the street.
    pub plan: Option<Plan>,
    /// Implausible figures of its grid.
    pub hints: usize,
    /// The study it takes its assumptions from.
    pub like: Option<String>,
    /// The figures without which something about the street stays unknown, each entry once.
    pub missing: Vec<Missing>,
    #[serde(skip)]
    assumed: Arc<Assumed>,
    /// The same as text, by which the streets of an area are grouped.
    #[serde(skip)]
    alike: Arc<str>,
    #[serde(skip)]
    versions: Versions,
}

/// A fix and its cost.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Priced {
    /// The fix's name.
    pub name: String,
    /// Euros.
    pub eur: f64,
}

/// What is to be done in a street.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[expect(clippy::struct_excessive_bools, reason = "each says one thing a reader is told")]
pub struct Plan {
    /// The fix's name.
    pub name: String,
    /// Whether somebody decided it. Otherwise it is the cheapest that lasts, or the one that holds
    /// longest.
    pub decided: bool,
    /// The year from which it is in service; without a decision the first year that breaks.
    pub year: u16,
    /// The month by which work has to begin for that, `YYYY-MM`: the lead times before January of
    /// that year. `None` if it builds nothing or a lead time is missing.
    pub start: Option<String>,
    /// What is built.
    pub work: Work,
    /// What that costs, if it is known.
    pub price: Option<Price>,
    /// Until when the street holds with it.
    pub until: Option<u16>,
    /// Whether it does not hold to the last examined year.
    pub ends: bool,
    /// Whether the street breaks and holds no longer with it than without.
    pub idle: bool,
    /// Whether it is a bridge only: limits under § 14a do not end the duty to reinforce.
    pub bridge: bool,
    /// The first year that breaks, if the fix comes later than that.
    pub late: Option<u16>,
    /// Why the decided fix does nothing here, under the assumptions as they are now.
    pub left_out: Option<Text>,
}

impl Plan {
    /// What was decided, held against the street without it.
    pub(crate) fn decided(decision: &Decision, fix: &Fix, with: &Verdict, without: &Verdict) -> Plan {
        let last = with.years.last().map(|year| year.year);
        let breaks = without.first_break.as_ref().map(|first| first.year);
        Plan {
            name: decision.fix.clone(),
            decided: true,
            year: decision.year,
            start: None,
            work: Work::NONE,
            price: None,
            left_out: None,
            until: with.until,
            ends: with.until != last,
            idle: breaks.is_some() && with.until <= without.until,
            bridge: fix.limit_14a,
            late: breaks.filter(|year| *year < decision.year),
        }
    }

    /// The year in which work has to begin.
    pub fn start_year(&self) -> Option<u16> {
        self.start.as_ref()?.get(..4)?.parse().ok()
    }

    /// What it does not achieve, in English.
    pub(crate) fn lacks(&self) -> Vec<String> {
        let ends = match self.until {
            Some(year) => format!("It holds until {year} only."),
            None => "The street does not hold with it.".into(),
        };
        let idle = self.idle.then(|| "It holds no longer than without it.".into());
        let late = self.late.map(|year| format!("The street breaks in {year}, before it is in service."));
        let bridge = self.bridge.then(|| "It is a bridge; the duty to reinforce stays.".into());
        let nothing = self.left_out.as_ref().map(|why| format!("It does nothing here: {}.", why.en));
        nothing.into_iter().chain(self.ends.then_some(ends)).chain(idle).chain(late).chain(bridge).collect()
    }
}

/// What has to begin in a year.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Start {
    /// The year; `None` for work whose lead time is missing.
    pub year: Option<u16>,
    /// Streets whose work begins in it.
    pub streets: u32,
    /// How many of these measures are decided.
    pub decided: u32,
    /// What they cost, as far as it is known.
    pub eur: f64,
    /// Measures of unknown cost.
    pub no_cost: u32,
}

/// A figure that several streets lack.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Gap {
    /// What is missing and where it belongs.
    #[serde(flatten)]
    pub what: Missing,
    /// How many streets lack it.
    pub streets: u32,
    /// The study all of them follow or are, if it is one: stated there, the figure counts for all
    /// that state nothing of their own. `None` for what belongs into the grids.
    pub study: Option<String>,
}

/// What has to be built in a period: after the examined year before and up to `to`.
///
/// Stations and low-voltage lines apart, as network expansion plans under § 14d EnWG list them
/// (Netzebene 6 and 7). The sums hold what is known; what is missing from them is counted.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Period {
    /// The first year in it; `None` if everything before belongs to it.
    pub from: Option<u16>,
    /// The last year in it; `None` for what is decided for after the last examined year.
    pub to: Option<u16>,
    /// Streets with a measure in it.
    pub streets: u32,
    /// How many of these measures are decided.
    pub decided: u32,
    /// Metres of second cable.
    pub cable_m: f64,
    /// What they cost.
    pub cable_eur: f64,
    /// Streets with a cable whose length is unknown.
    pub no_length: u32,
    /// New transformers by rated power in kVA.
    pub transformers: BTreeMap<String, u32>,
    /// How many of them are regulated.
    pub regulated: u32,
    /// What they cost.
    pub transformer_eur: f64,
    /// Costs stated as one sum for cable and transformer, or for something else, such as turned
    /// house connections.
    pub other_eur: f64,
    /// Transformers counted here whose cost is unknown.
    pub unpriced_transformers: u32,
    /// Metres of cable counted here whose cost is unknown.
    pub unpriced_cable_m: f64,
    /// House connections turned onto other phases.
    pub turned: u32,
    /// Measures that build something at an unknown cost.
    pub no_cost: u32,
    /// Streets that first break in it and have no measure.
    pub open: u32,
    /// Measures that do not hold to the last year examined, are a bridge only or do nothing in
    /// their street: those streets need more.
    pub short: u32,
}

impl Period {
    /// All its costs.
    pub fn eur(&self) -> f64 {
        self.cable_eur + self.transformer_eur + self.other_eur
    }

    fn add(&mut self, plan: &Plan) {
        self.streets += 1;
        self.decided += u32::from(plan.decided);
        self.cable_m += plan.work.cable_m.unwrap_or(0.0);
        self.no_length += u32::from(plan.work.cable && plan.work.cable_m.is_none());
        self.turned += plan.work.turned.unwrap_or(0);
        self.short += u32::from(plan.ends || plan.bridge || plan.left_out.is_some());
        if let Some(kva) = plan.work.transformer_kva {
            *self.transformers.entry(kva.to_string()).or_default() += 1;
            self.regulated += u32::from(plan.work.regulated);
        }
        match &plan.price {
            None => {
                self.no_cost += u32::from(plan.work.builds());
                self.unpriced_transformers += u32::from(plan.work.transformer_kva.is_some());
                self.unpriced_cable_m += plan.work.cable_m.unwrap_or(0.0);
            }
            Some(Price { eur, cable_eur, transformer_eur, .. }) => {
                let (cable, transformer) = (cable_eur.unwrap_or(0.0), transformer_eur.unwrap_or(0.0));
                self.cable_eur += cable;
                self.transformer_eur += transformer;
                self.other_eur += eur - cable - transformer;
            }
        }
    }
}

/// A study without an answer.
#[derive(Clone, Debug, Serialize)]
pub struct Refused {
    /// The study file.
    pub file: String,
    /// What is wrong.
    pub problems: Vec<Problem>,
}

/// The area in one year.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AreaYear {
    /// The year.
    pub year: u16,
    /// Streets that no longer hold.
    pub broken: u32,
    /// Streets that break in this year for the first time.
    pub first: u32,
    /// What the plans of these cost, as far as it is known.
    pub eur: f64,
    /// How many of these plans build something at an unknown cost.
    pub no_cost: u32,
    /// How many of these have no plan.
    pub open: u32,
}

/// The assumptions that streets have to share to be compared.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Assumed {
    /// The examined years.
    pub years: Vec<u16>,
    /// The accepted share of broken futures.
    pub accept: f64,
    /// The voltage band.
    pub voltage: Voltage,
    /// How devices spread.
    pub growth: Growths,
    /// Medium voltage by season, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medium_voltage: Option<crate::study::MediumVoltage>,
    /// The loading allowed, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loading: Option<crate::study::Loading>,
    /// Cars that wait for a cheap window, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tariff: Option<crate::study::Tariff>,
    /// A cap on what new solar systems feed in, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed_in: Option<crate::study::FeedIn>,
    /// Peak shaving, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_shaving: Option<crate::study::PeakShaving>,
    /// The reactive power of new solar systems, if stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reactive: Option<crate::study::Reactive>,
    /// Whether the street is calculated four-wire.
    pub four_wire: bool,
}

impl AreaStreet {
    /// The share of futures that may break a limit in this street.
    pub fn accept(&self) -> f64 {
        self.assumed.accept
    }

    /// The row of an answered study, named after its file if it has no name. `outcome` is an
    /// [`Outcome`](crate::Outcome) as JSON; the row is the same with and without its findings.
    pub fn of(file: &str, outcome: &Value) -> Option<AreaStreet> {
        let part = |name: &str| outcome.get(name).cloned().unwrap_or_default();
        let study: Study = serde_json::from_value(part("study")).ok()?;
        let verdict: Verdict = serde_json::from_value(part("verdict")).ok()?;
        let transformers: Vec<gridflow::Id> = serde_json::from_value(part("transformers")).ok()?;
        let versions = serde_json::from_value(part("versions")).ok()?;
        // Work, price and verdict of the fix with this name.
        let fixes = part("fixes");
        let fixed = |name: &str| {
            let index = study.fix.iter().position(|fix| fix.name == name)?;
            let (fix, of) = (study.fix.get(index)?, fixes.get(index)?);
            let read = |field: &str| of.get(field).cloned().unwrap_or_default();
            let work: Work = serde_json::from_value(read("work")).ok()?;
            let price: Option<Price> = serde_json::from_value(read("price")).ok()?;
            let left_out: Option<Text> = serde_json::from_value(read("left_out")).ok()?;
            let verdict: Verdict = serde_json::from_value(read("verdict")).ok()?;
            Some((fix, work, price, verdict, left_out))
        };
        let begin = |year: u16, work: &Work| {
            work.months(study.lead_time.as_ref()).ok().flatten().map(|months| start(year, months))
        };
        let cheapest = part("cheapest").as_str().and_then(fixed);
        // Where no fix lasts, the street counts with the one that holds longest, and says so.
        let counted = cheapest.clone().or_else(|| part("longest").as_str().and_then(fixed));
        let last = study.years.last().copied();
        let plan = match &study.decision {
            Some(decision) => {
                let (fix, work, price, with, left_out) = fixed(&decision.fix)?;
                let plan = Plan::decided(decision, fix, &with, &verdict);
                Some(Plan { start: begin(plan.year, &work), work, price, left_out, ..plan })
            }
            None => counted.as_ref().zip(verdict.first_break.as_ref()).map(|(counted, first)| {
                let (fix, work, price, with, _) = counted.clone();
                Plan {
                    name: fix.name.clone(),
                    decided: false,
                    year: first.year,
                    start: begin(first.year, &work),
                    work,
                    price,
                    until: with.until,
                    ends: with.until != last,
                    idle: false,
                    bridge: false,
                    late: None,
                    left_out: None,
                }
            }),
        };
        let lacks = |name: &str| part(name).as_array().map(Vec::len);
        let (hints, unrated) = (lacks("hints")?, lacks("not_judged")?);
        let mut missing = unknown(&study, &fixes, plan.as_ref(), &verdict)?;
        missing.extend((unrated > 0).then(|| {
            Missing::new(
                "grid.rating",
                Text::new(
                    "loading not judged: the grid gives lines without a rating",
                    "Auslastung nicht beurteilt: Das Netz nennt für Kabel keine Bemessung",
                ),
            )
        }));
        missing.extend((hints > 0).then(|| {
            Missing::new(
                "grid.hints",
                Text::new(
                    "figures of the grid look odd: check them",
                    "Angaben im Netz sind auffällig: Sieh nach, ob sie stimmen",
                ),
            )
        }));
        let stem = file.strip_suffix(".toml").unwrap_or(file);
        let assumed = Assumed {
            years: study.years,
            accept: study.accept,
            voltage: study.voltage,
            growth: study.growth,
            medium_voltage: study.medium_voltage,
            loading: study.loading,
            tariff: study.tariff,
            feed_in: study.feed_in,
            peak_shaving: study.peak_shaving,
            reactive: study.reactive,
            four_wire: study.earthing.is_some(),
        };
        let element = verdict.first_break.as_ref().and_then(|first| first.element);
        Some(AreaStreet {
            file: file.into(),
            name: if study.name.trim().is_empty() { stem } else { &study.name }.into(),
            homes: part("homes").as_u64()? as u32,
            transformer: element.is_some_and(|id| transformers.contains(&id)),
            named: element.and_then(|id| part("names").get(id.to_string())?.as_str().map(str::to_owned)),
            cheapest: cheapest
                .and_then(|(fix, _, price, ..)| Some(Priced { name: fix.name.clone(), eur: price?.eur })),
            plan,
            hints,
            missing,
            verdict,
            versions,
            like: study.like,
            alike: serde_json::to_string(&assumed).ok()?.into(),
            assumed: assumed.into(),
        })
    }

    /// The first examined year in which the street does not hold.
    pub fn breaks_in(&self) -> Option<u16> {
        self.verdict.first_break.as_ref().map(|first| first.year)
    }

    /// Broken and drawn futures of the year in which it breaks.
    fn count(&self) -> Option<(u32, u32)> {
        let year = self.verdict.years.iter().find(|y| Some(y.year) == self.breaks_in())?;
        Some((year.broken, year.futures))
    }

    fn first(&self, first: &FirstBreak) -> String {
        let names = first.element.zip(self.named.clone()).into_iter().collect();
        crate::text::what(first, self.transformer, &names)
    }
}

/// The figures that keep cost or start of a street unknown: of its plan, and while nothing is
/// decided of every fix that would help, because one of them might be the cheapest.
fn unknown(study: &Study, fixes: &Value, plan: Option<&Plan>, without: &Verdict) -> Option<Vec<Missing>> {
    let mut missing: Vec<Missing> = Vec::new();
    let mut add = |what: Missing| {
        if !missing.iter().any(|other| other.entry == what.entry) {
            missing.push(what);
        }
    };
    let last = study.years.last().copied();
    let solved = plan.is_some_and(|plan| !plan.ends);
    for (index, fix) in study.fix.iter().enumerate() {
        let read = |field: &str| fixes.get(index)?.get(field).cloned();
        let counted = plan.is_some_and(|plan| plan.name == fix.name);
        let open = study.decision.is_none() && without.until != last && !fix.limit_14a;
        if let Some(why) = serde_json::from_value::<Option<Text>>(read("left_out")?).ok()? {
            if open && !solved && crate::fix::lacks_size(&why) {
                let text = Text::new(
                    format!("a fix does nothing: {}", why.en),
                    format!("Eine Maßnahme bewirkt nichts: {}", why.de.trim_end_matches('.')),
                );
                add(Missing::new("prices.transformer", text));
            }
            continue;
        }
        let verdict: Verdict = serde_json::from_value(read("verdict")?).ok()?;
        if counted || open && verdict.until > without.until {
            serde_json::from_value::<Option<Missing>>(read("missing")?).ok()?.into_iter().for_each(&mut add);
        }
    }
    if let Some(plan) = plan {
        if plan.work.cable && plan.work.cable_m.is_none() {
            let text = Text::new(
                "metres unknown: the grid does not say how long the cable is",
                "Meter unbekannt: Das Netz nennt die Länge des Kabels nicht",
            );
            add(Missing::new(LENGTH, text));
        }
        plan.work.months(study.lead_time.as_ref()).err().into_iter().for_each(&mut add);
    }
    Some(missing)
}

impl Area {
    /// The area of these streets and of the studies without an answer.
    pub fn new(name: &str, mut streets: Vec<AreaStreet>, refused: Vec<Refused>) -> Area {
        let share = |s: &AreaStreet| s.count().map_or(0.0, |(b, of)| f64::from(b) / f64::from(of.max(1)));
        streets.sort_by(|a, b| {
            let year = |s: &AreaStreet| s.breaks_in().unwrap_or(u16::MAX);
            year(a)
                .cmp(&year(b))
                .then_with(|| share(b).total_cmp(&share(a)))
                .then_with(|| a.file.cmp(&b.file))
        });
        let mut years: Vec<u16> = streets.iter().flat_map(|s| s.assumed.years.iter().copied()).collect();
        years.sort_unstable();
        years.dedup();
        let build = periods(&years, &streets);
        let (starts, missing) = (starts(&streets), gaps(&streets));
        let years = years
            .into_iter()
            .map(|year| {
                let first = || streets.iter().filter(move |s| s.breaks_in() == Some(year));
                AreaYear {
                    year,
                    broken: streets.iter().filter(|s| s.breaks_in().is_some_and(|y| y <= year)).count()
                        as u32,
                    first: first().count() as u32,
                    // An empty sum is -0.0.
                    eur: first()
                        .filter_map(|s| s.plan.as_ref()?.price.as_ref())
                        .fold(0.0, |sum, price| sum + price.eur),
                    no_cost: first()
                        .filter(|s| s.plan.as_ref().is_some_and(|p| p.price.is_none() && p.work.builds()))
                        .count() as u32,
                    open: first().filter(|s| s.plan.is_none()).count() as u32,
                }
            })
            .collect();
        // The assumptions most streets share; among equals those of the earliest file.
        let mut by_file: Vec<&AreaStreet> = streets.iter().collect();
        by_file.sort_by(|a, b| a.file.cmp(&b.file));
        let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
        for street in &by_file {
            *kinds.entry(&street.alike).or_default() += 1;
        }
        let most = kinds.values().max();
        let common = by_file.iter().find(|s| kinds.get(&*s.alike) == most);
        let assumed = common.map(|s| (*s.assumed).clone());
        let others = (by_file.iter().filter(|s| common.is_some_and(|c| s.alike != c.alike)))
            .map(|s| s.file.clone())
            .collect();
        let versions = by_file.first().map(|s| s.versions.clone());
        Area { name: name.into(), years, build, starts, missing, assumed, others, streets, refused, versions }
    }

    /// The last year of the period a year belongs to; `None` after the last examined one.
    pub fn period(&self, year: u16) -> Option<u16> {
        self.years.iter().map(|y| y.year).find(|to| year <= *to)
    }

    /// Streets whose verdict more futures could change.
    pub fn close(&self) -> usize {
        self.streets.iter().filter(|s| !s.verdict.settled).count()
    }
}

/// When work has to begin, from the plans of the streets that build something.
fn starts(streets: &[AreaStreet]) -> Vec<Start> {
    let mut years: BTreeMap<u16, Start> = BTreeMap::new();
    for plan in streets.iter().filter_map(|street| street.plan.as_ref()).filter(|plan| plan.work.builds()) {
        let year = plan.start_year();
        // The unknown stands behind every year.
        let start = years.entry(year.unwrap_or(u16::MAX)).or_default();
        start.year = year;
        start.streets += 1;
        start.decided += u32::from(plan.decided);
        start.eur += plan.price.as_ref().map_or(0.0, |price| price.eur);
        start.no_cost += u32::from(plan.price.is_none());
    }
    years.into_values().collect()
}

/// What is missing, each entry once with the number of its streets.
fn gaps(streets: &[AreaStreet]) -> Vec<Gap> {
    let mut entries: BTreeMap<&str, (Gap, Vec<&str>)> = BTreeMap::new();
    for street in streets {
        let source = street.like.as_deref().unwrap_or(&street.file);
        for what in &street.missing {
            let (gap, sources) = entries
                .entry(&what.entry)
                .or_insert_with(|| (Gap { what: what.clone(), streets: 0, study: None }, Vec::new()));
            gap.streets += 1;
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    let one = |(mut gap, sources): (Gap, Vec<&str>)| {
        let place = <[&str; 1]>::try_from(sources).ok().map(|[one]| one.to_owned());
        gap.study = place.filter(|_| !gap.what.entry.starts_with("grid."));
        gap
    };
    let mut gaps: Vec<Gap> = entries.into_values().map(one).collect();
    gaps.sort_by_key(|gap| std::cmp::Reverse(gap.streets));
    gaps
}

/// What has to be built by when, from the plans of the streets.
fn periods(years: &[u16], streets: &[AreaStreet]) -> Vec<Period> {
    let before = std::iter::once(None).chain(years.iter().map(|year| Some(year + 1)));
    let ends = years.iter().copied().map(Some).chain([None]);
    let mut build: Vec<Period> =
        before.zip(ends).map(|(from, to)| Period { from, to, ..Period::default() }).collect();
    let mut at = |year: u16, f: &dyn Fn(&mut Period)| {
        let index = years.iter().position(|to| year <= *to).unwrap_or(years.len());
        build.get_mut(index).into_iter().for_each(f);
    };
    for street in streets {
        match (&street.plan, street.breaks_in()) {
            (Some(plan), _) => at(plan.year, &|period| period.add(plan)),
            (None, Some(year)) => at(year, &|period| period.open += 1),
            (None, None) => {}
        }
    }
    // After the last examined year only what somebody decided is known.
    build.retain(|period| period.to.is_some() || period.streets > 0);
    build
}

/// The area in words.
pub fn text(area: &Area) -> String {
    let total = area.streets.len();
    let of = if total == 1 { "street" } else { "streets" };
    let mut text = format!("{total} {of} answered.");
    if !area.refused.is_empty() {
        let _ = write!(text, " {} could not be, see below.", area.refused.len());
    }
    if area.close() > 0 {
        let _ = write!(text, " {} close: other draws could say otherwise.", area.close());
    }
    if total > 0 {
        ranking(&mut text, area);
        text.push_str(&building(area));
        text.push_str(&beginning(area));
        text.push_str(&lacking(area));
    }
    if !area.others.is_empty() {
        let _ = write!(
            text,
            "\n\nThese assume other growth, limits, medium voltage, tariff, feed-in, peak shaving, reactive power, wiring or years than the rest, so their place says less: {}.",
            area.others.join(", ")
        );
    }
    if !area.refused.is_empty() {
        text.push_str("\n\nNot answered:");
        for refused in &area.refused {
            for problem in &refused.problems {
                let _ = write!(text, "\n  {}: {problem}", printable(&refused.file));
            }
        }
    }
    text
}

/// The counts by year, then the streets in their order.
fn ranking(text: &mut String, area: &Area) {
    let total = area.streets.len();
    text.push_str(
        "\n\n  year   no longer hold   new      cost of their plans   cost unknown   without one\n",
    );
    for y in &area.years {
        let _ = writeln!(
            text,
            "  {}   {:>6} of {total:<5}   {:>3}   {:>18} EUR   {:>12}   {:>11}",
            y.year,
            y.broken,
            y.first,
            crate::text::euros(y.eur),
            y.no_cost,
            y.open
        );
    }
    let width = area.streets.iter().map(|s| s.name.chars().count()).max().unwrap_or(0).min(40);
    text.push_str("\nFirst to break:\n");
    for street in &area.streets {
        let Some((first, (broken, futures))) = street.verdict.first_break.as_ref().zip(street.count()) else {
            break;
        };
        let plan =
            street.plan.as_ref().map_or_else(|| "no fix with a known cost holds longer".into(), planned);
        let share = f64::from(broken) * 100.0 / f64::from(futures.max(1));
        let _ = write!(
            text,
            "\n  {}  {:<width$}  {share:>3.0} %  {}; {plan}{}",
            first.year,
            street.name,
            street.first(first),
            if street.verdict.settled { "" } else { " (close)" }
        );
    }
    let lasting = area.streets.iter().filter(|s| s.breaks_in().is_none());
    let names: Vec<&str> = lasting.map(|s| s.name.as_str()).collect();
    if names.len() == total {
        text.push_str("\n  none");
    }
    if !names.is_empty() {
        let more = if names.len() > 20 { format!(" and {} more", names.len() - 20) } else { String::new() };
        let some = names.iter().take(20).copied().collect::<Vec<_>>().join(", ");
        let _ = write!(text, "\n\nHold in every year examined: {some}{more}.");
    }
}

/// A plan in a few words.
fn planned(plan: &Plan) -> String {
    let cost = match &plan.price {
        Some(price) => format!("{} EUR", crate::text::euros(price.eur)),
        None if plan.work.builds() => "cost unknown".into(),
        None => "builds nothing".into(),
    };
    let decided =
        if plan.decided { format!("decided, in service from {}: ", plan.year) } else { String::new() };
    let lacks = plan.lacks().iter().fold(String::new(), |all, lack| format!("{all} {lack}"));
    format!("{decided}{}, {cost}{}{lacks}", plan.name, if lacks.is_empty() { "" } else { "." })
}

/// What has to be built, and what the sums do not hold.
fn building(area: &Area) -> String {
    let mut text = String::from(
        "\n\nWhat has to be built, decided or else the cheapest that lasts, or the one that lasts longest:\n\n  \
         period      streets  decided   cable km         EUR   stations         EUR   not divided EUR\n",
    );
    let euros = crate::text::euros;
    for p in &area.build {
        let period = match (p.from, p.to) {
            (None, Some(to)) => format!("to {to}"),
            (Some(from), Some(to)) if from < to => format!("{from}-{to}"),
            (_, Some(to)) => to.to_string(),
            (from, None) => format!("from {}", from.unwrap_or_default()),
        };
        let _ = writeln!(
            text,
            "  {period:<10} {:>8} {:>8} {:>10.2} {:>11} {:>10} {:>11} {:>17}",
            p.streets,
            p.decided,
            p.cable_m / 1e3,
            euros(p.cable_eur),
            p.transformers.values().sum::<u32>(),
            euros(p.transformer_eur),
            euros(p.other_eur),
        );
    }
    let sum = |of: fn(&Period) -> u32| area.build.iter().map(of).sum::<u32>();
    let gaps = [
        (sum(|p| p.no_length), "with a cable of unknown length", "with a cable of unknown length"),
        (sum(|p| p.no_cost), "with a measure of unknown cost", "with a measure of unknown cost"),
        (
            sum(|p| p.open),
            "that breaks without a measure of known cost",
            "that break without a measure of known cost",
        ),
    ];
    for (count, one, many) in gaps.iter().filter(|(count, ..)| *count > 0) {
        let _ = write!(
            text,
            "\nNot in these sums: {count} {}.",
            if *count == 1 { format!("street {one}") } else { format!("streets {many}") }
        );
    }
    text.push_str("\nEach street alone; medium voltage and the renewal of old assets are no part of this.");
    text
}

/// When work has to begin, if lead times are stated.
fn beginning(area: &Area) -> String {
    let mut text = String::new();
    if area.starts.iter().all(|start| start.year.is_none()) {
        return text;
    }
    text.push_str("\n\nWhen work has to begin, by the stated lead times:\n\n  year      streets  decided           EUR   cost unknown\n");
    for Start { year, streets, decided, eur, no_cost } in &area.starts {
        let year = year.map_or("unknown".into(), |year| year.to_string());
        let eur = crate::text::euros(*eur);
        let _ = writeln!(text, "  {year:<8} {streets:>8} {decided:>8} {eur:>13} {no_cost:>14}");
    }
    text.truncate(text.trim_end().len());
    text
}

/// The figures that are missing, and where one entry serves many streets.
fn lacking(area: &Area) -> String {
    let mut text = String::new();
    for (index, Gap { what, streets, study }) in area.missing.iter().enumerate() {
        if index == 0 {
            text.push_str("\n\nMissing, most streets first:\n");
        }
        let of = if *streets == 1 { "street" } else { "streets" };
        let place =
            study.as_ref().map_or(String::new(), |file| format!("; belongs into {}", printable(file)));
        let _ = write!(text, "\n  {streets:>5} {of}: {}{place}", what.text.en);
    }
    text
}

/// The area for a spreadsheet: one line per study, fields parted by semicolons. A text that a
/// spreadsheet would take for a formula begins with an apostrophe.
pub fn table(area: &Area) -> String {
    // The risk of every year stands behind the fixed columns, so that two tables can be compared.
    let years: Vec<u16> = area.years.iter().map(|y| y.year).collect();
    let mut table = String::from(TABLE_HEAD);
    for year in &years {
        let _ = write!(table, ";broken % {year}");
    }
    table.push('\n');
    for s in &area.streets {
        let first = s.verdict.first_break.as_ref();
        let (broken, futures) = s.count().unzip();
        let whole = |n: Option<u32>| n.map_or(String::new(), |n| n.to_string());
        let year = |y: Option<u16>| y.map_or(String::new(), |y| y.to_string());
        let _ = writeln!(
            table,
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{}",
            cell(&s.file),
            cell(&s.name),
            s.homes,
            year(s.verdict.until),
            if s.verdict.settled { "" } else { "yes" },
            year(first.map(|f| f.year)),
            cell(&first.map_or(String::new(), |f| s.first(f))),
            whole(broken),
            whole(futures),
            cell(s.cheapest.as_ref().map_or("", |f| &f.name)),
            s.cheapest.as_ref().map_or(String::new(), |f| format!("{:.0}", f.eur)),
            s.plan.as_ref().map_or_else(|| ";".repeat(11), columns),
            cell(&s.missing.iter().map(|what| what.entry.as_str()).collect::<Vec<_>>().join(", ")),
            risks(&s.verdict, &years),
        );
    }
    for refused in &area.refused {
        let problems: Vec<String> = refused.problems.iter().map(ToString::to_string).collect();
        let _ = writeln!(
            table,
            "{}{}{}{}",
            cell(&refused.file),
            ";".repeat(24),
            cell(&problems.join(" | ")),
            ";".repeat(years.len())
        );
    }
    table
}

/// The share of broken futures in each of these years, after the empty column for a problem.
fn risks(verdict: &Verdict, years: &[u16]) -> String {
    let share = |year: &u16| {
        let of = verdict.years.iter().find(|y| y.year == *year && y.futures > 0);
        of.map_or(String::new(), |y| format!("{:.0}", f64::from(y.broken) * 100.0 / f64::from(y.futures)))
    };
    years.iter().fold(String::new(), |all, year| format!("{all};{}", share(year)))
}

/// The plan of a street in the table.
fn columns(plan: &Plan) -> String {
    let yes = |is: bool| if is { "yes" } else { "" };
    let whole = |n: Option<f64>| n.map_or(String::new(), |n| format!("{n:.0}"));
    let price = plan.price.as_ref();
    [
        cell(&plan.name),
        yes(plan.decided).into(),
        plan.year.to_string(),
        plan.start.clone().unwrap_or_default(),
        plan.until.map_or(String::new(), |year| year.to_string()),
        whole(plan.work.cable_m),
        plan.work.transformer_kva.map_or(String::new(), |kva| kva.to_string()),
        yes(plan.work.regulated).into(),
        plan.work.turned.map_or(String::new(), |n| n.to_string()),
        whole(price.and_then(|p| p.cable_eur)),
        whole(price.and_then(|p| p.transformer_eur)),
        whole(price.map(|p| p.eur)),
    ]
    .join(";")
}

/// A quoted field that stays text in a spreadsheet (CWE-1236).
fn cell(text: &str) -> String {
    let text = printable(text);
    let formula = text.trim_start().starts_with(['=', '+', '-', '@']);
    format!("\"{}{}\"", if formula { "'" } else { "" }, text.replace('"', "\"\""))
}
