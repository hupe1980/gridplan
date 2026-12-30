//! What a reader sees of the area: a choice of streets, a page of it, and one street in it.

use crate::planner::{Entry, State};
use gridplan_core::area::{self, Area, AreaStreet, AreaYear, Assumed, Gap, Period, Plan, Refused, Start};
use gridplan_core::{Problem, Text};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Streets of one page unless asked for more, and at most.
const PAGE: usize = 100;
const MOST: usize = 1_000;
/// Studies named in a list that only serves to open some of them.
const SOME: usize = 50;

/// Which streets.
#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct Choice {
    /// Part of the name or the file, in any case.
    pub find: Option<String>,
    /// The year in which they first break; `0` for those that hold to the end.
    pub year: Option<u16>,
    /// Only those that break, without a decision and without a known fix.
    #[serde(default)]
    pub unsolved: bool,
    /// Whether something was decided: those with a decision, or those that break without one.
    pub decided: Option<bool>,
    /// Only those whose decision is not enough: it ends before the last year, comes too late, is a
    /// bridge or does nothing.
    #[serde(default)]
    pub short: bool,
    /// The last year of the period in which something has to be built; `0` for the one after the
    /// last examined year. Streets that break in it without a known fix are in it too.
    pub build: Option<u16>,
    /// The year in which work has to begin; `0` for work that begins at an unknown time.
    pub start: Option<u16>,
    /// A figure they lack, by its entry, such as `prices.cable_m`.
    pub missing: Option<String>,
    /// The place in the choice where the page begins.
    #[serde(default)]
    pub from: usize,
    pub limit: Option<usize>,
}

impl Choice {
    /// How many streets a page holds.
    fn size(&self) -> usize {
        self.limit.unwrap_or(PAGE).clamp(1, MOST)
    }

    /// The same choice without year, period and state: whose totals are shown.
    fn scope(&self) -> Choice {
        Choice { find: self.find.clone(), ..Choice::default() }
    }

    /// The area of the streets a search finds; without one the whole.
    fn within<'a>(&self, area: &'a Area) -> Cow<'a, Area> {
        if self.find.as_deref().unwrap_or_default().trim().is_empty() {
            return Cow::Borrowed(area);
        }
        let streets = self.scope().streets(area, area).map(|(_, street)| street.clone()).collect();
        Cow::Owned(Area::new(&area.name, streets, Vec::new()))
    }

    /// The chosen streets as a table. A refused study has no year, no fix and no decision, so only a
    /// search chooses among those.
    pub fn table(&self, area: &Area) -> String {
        let streets = self.streets(area, &self.within(area)).map(|(_, street)| street.clone()).collect();
        let Choice { year, unsolved, decided, build, .. } = *self;
        let any = year.is_none() && !unsolved && !self.short && decided.is_none() && build.is_none();
        let any = any && self.start.is_none() && self.missing.is_none();
        let find = self.find.as_deref().unwrap_or_default().trim().to_lowercase();
        let refused = area.refused.iter().filter(|one| any && one.file.to_lowercase().contains(&find));
        area::table(&Area::new(&area.name, streets, refused.cloned().collect()))
    }

    /// The chosen streets with their place. `scope` is the area of those the search finds; its
    /// periods count.
    fn streets<'a>(&self, area: &'a Area, scope: &Area) -> impl Iterator<Item = (usize, &'a AreaStreet)> {
        let find = self.find.as_deref().unwrap_or_default().trim().to_lowercase();
        let Choice { year, unsolved, decided, build, start, .. } = *self;
        area.streets.iter().enumerate().filter(move |(_, street)| {
            let breaks = street.breaks_in();
            year.is_none_or(|year| breaks.unwrap_or(0) == year)
                && (!unsolved || breaks.is_some() && street.plan.is_none())
                && (!self.short || street.plan.as_ref().is_some_and(not_enough))
                && decided.is_none_or(|wanted| {
                    let is = street.plan.as_ref().is_some_and(|plan| plan.decided);
                    is == wanted && (is || breaks.is_some())
                })
                && build.is_none_or(|to| {
                    let when = street.plan.as_ref().map(|plan| plan.year).or(breaks);
                    when.is_some_and(|when| scope.period(when).unwrap_or(0) == to)
                })
                && start.is_none_or(|year| {
                    let plan = street.plan.as_ref().filter(|plan| plan.work.builds());
                    plan.is_some_and(|plan| plan.start_year().unwrap_or(0) == year)
                })
                && self
                    .missing
                    .as_ref()
                    .is_none_or(|entry| street.missing.iter().any(|what| what.entry == *entry))
                && (find.is_empty()
                    || street.name.to_lowercase().contains(&find)
                    || street.file.to_lowercase().contains(&find))
        })
    }
}

/// The area, a page of the chosen streets, and how far the work is.
#[derive(Debug, Serialize)]
pub(crate) struct Now {
    pub name: String,
    /// Answered streets, those a search finds. The totals below are theirs.
    pub total: usize,
    /// All answered streets.
    pub all: usize,
    pub counts: Counts,
    pub years: Vec<AreaYear>,
    /// What has to be built, by period.
    pub build: Vec<Period>,
    /// When work has to begin, by year.
    pub starts: Vec<Start>,
    /// The figures that are missing.
    pub missing: Vec<Gap>,
    /// The first of these streets.
    pub first: Option<Neighbour>,
    /// The first of them that breaks and has no decision.
    pub next: Option<Neighbour>,
    /// Streets in the choice, and those on this page.
    pub found: usize,
    pub from: usize,
    pub streets: Vec<Row>,
    /// How many studies are refused, and the first of them.
    pub refused_total: usize,
    pub refused: Vec<Refused>,
    pub assumed: Option<Assumed>,
    /// How many studies assume something else than most, and the first of them.
    pub others_total: usize,
    pub others: Vec<String>,
    /// Studies whose answer is missing or older than their files, and those never answered.
    pub waiting: usize,
    pub unanswered: usize,
    /// About how long the work on them takes.
    pub seconds_left: Option<u64>,
    /// The study being answered.
    pub answering: Option<String>,
    /// Whether studies can be saved.
    pub read_only: bool,
    /// Grids in the folder that no study names, and the first of them.
    pub grids_total: usize,
    pub grids: Vec<String>,
    /// Studies a new one can follow, those most streets follow first.
    pub leaders: Vec<Neighbour>,
    /// How many streets follow another study.
    pub followers: usize,
    /// Why the folder cannot be read.
    pub trouble: Option<Text>,
}

/// How many streets each state would show together with the rest of the choice.
#[derive(Debug, Serialize)]
pub(crate) struct Counts {
    /// Whatever their state.
    pub any: usize,
    /// Those that break and have no decision.
    pub undecided: usize,
    pub decided: usize,
    /// Those that break, without a decision and without a known fix.
    pub unsolved: usize,
    /// Those whose decision is not enough.
    pub short: usize,
    /// Those that hold to the end, whatever year or period is chosen.
    pub holding: usize,
}

impl Counts {
    fn of(area: &Area, scope: &Area, choice: &Choice) -> Counts {
        let Choice { year, build, start, .. } = *choice;
        let count = |choice: Choice| choice.streets(area, scope).count();
        let with = || Choice { year, build, start, missing: choice.missing.clone(), ..choice.scope() };
        Counts {
            any: count(with()),
            undecided: count(Choice { decided: Some(false), ..with() }),
            decided: count(Choice { decided: Some(true), ..with() }),
            unsolved: count(Choice { unsolved: true, ..with() }),
            short: count(Choice { short: true, ..with() }),
            holding: count(Choice { year: Some(0), ..choice.scope() }),
        }
    }
}

/// Whether a decided plan leaves something to do.
fn not_enough(plan: &Plan) -> bool {
    plan.decided && (plan.ends || plan.bridge || plan.late.is_some() || plan.left_out.is_some())
}

/// A street on a page.
#[derive(Debug, Serialize)]
pub(crate) struct Row {
    /// Its place in the area, from 1.
    pub place: usize,
    #[serde(flatten)]
    pub street: AreaStreet,
    /// Whether its answer is for the files as they are.
    pub current: bool,
}

impl Now {
    pub fn of(area: &Area, choice: &Choice, state: &State, read_only: bool) -> Now {
        let limit = choice.size();
        let current = |file: &str| state.streets.get(file).is_some_and(Entry::is_current);
        let row = |(index, street): (usize, &AreaStreet)| Row {
            place: index + 1,
            current: current(&street.file),
            street: street.clone(),
        };
        let scope = choice.within(area);
        let undecided = Choice { decided: Some(false), ..choice.scope() };
        let waiting = state.streets.values().filter(|e| !e.is_current()).count();
        Now {
            name: area.name.clone(),
            total: scope.streets.len(),
            all: area.streets.len(),
            counts: Counts::of(area, &scope, choice),
            years: scope.years.clone(),
            build: scope.build.clone(),
            starts: scope.starts.clone(),
            missing: scope.missing.clone(),
            first: scope.streets.first().map(Neighbour::of),
            next: undecided.streets(area, &scope).next().map(|(_, street)| Neighbour::of(street)),
            found: choice.streets(area, &scope).count(),
            from: choice.from,
            streets: choice.streets(area, &scope).skip(choice.from).take(limit).map(row).collect(),
            refused_total: area.refused.len(),
            refused: area.refused.iter().take(SOME).cloned().collect(),
            assumed: area.assumed.clone(),
            others_total: area.others.len(),
            others: area.others.iter().take(SOME).cloned().collect(),
            waiting,
            unanswered: state.streets.values().filter(|e| e.answer.is_none()).count(),
            seconds_left: state.pace.map(|pace| pace.as_secs_f64().mul_add(waiting as f64, 0.5) as u64),
            answering: state.now.clone(),
            read_only,
            grids_total: state.grids.len(),
            grids: state.grids.iter().take(SOME).cloned().collect(),
            leaders: leaders(area),
            followers: area.streets.iter().filter(|street| street.like.is_some()).count(),
            trouble: state.trouble.clone(),
        }
    }
}

/// The studies most streets follow; if none follows another, the first that can be followed.
fn leaders(area: &Area) -> Vec<Neighbour> {
    let mut followers: BTreeMap<&str, usize> = BTreeMap::new();
    for of in area.streets.iter().filter_map(|street| street.like.as_deref()) {
        *followers.entry(of).or_default() += 1;
    }
    let mut own: Vec<&AreaStreet> = area.streets.iter().filter(|street| street.like.is_none()).collect();
    own.sort_by_key(|street| Reverse(followers.get(street.file.as_str()).copied().unwrap_or(0)));
    own.into_iter().take(SOME).map(Neighbour::of).collect()
}

/// One street.
#[derive(Debug, Serialize)]
pub(crate) struct One {
    pub file: String,
    /// Whether the answer is for the files as they are.
    pub current: bool,
    /// The answer without its futures; the report holds those.
    pub outcome: Option<Value>,
    /// What is to be done: decided, or the cheapest that lasts, or the one that holds longest.
    pub plan: Option<Plan>,
    pub problems: Vec<Problem>,
    /// The study file and its fingerprint, which saving asks for.
    pub study: String,
    pub etag: String,
    pub read_only: bool,
    /// How many studies take their assumptions from this one.
    pub followers: usize,
    /// Its place in the choice, from 1, if it is in it; and the streets before and after it there.
    pub place: Option<usize>,
    pub found: usize,
    pub before: Option<Neighbour>,
    pub after: Option<Neighbour>,
}

/// A street next to another one.
#[derive(Debug, Serialize)]
pub(crate) struct Neighbour {
    pub file: String,
    pub name: String,
}

impl Neighbour {
    fn of(street: &AreaStreet) -> Neighbour {
        Neighbour { file: street.file.clone(), name: street.name.clone() }
    }
}

impl One {
    #[allow(clippy::too_many_arguments, reason = "the fields of one answer, put together once")]
    pub fn of(
        area: &Area,
        choice: &Choice,
        file: &str,
        current: bool,
        outcome: Option<Value>,
        problems: Vec<Problem>,
        study: String,
        etag: String,
        read_only: bool,
    ) -> One {
        let here = area.streets.iter().position(|street| street.file == file);
        let streets: Vec<(usize, &AreaStreet)> = choice.streets(area, &choice.within(area)).collect();
        let at = streets.iter().position(|(index, _)| Some(*index) == here);
        // A street that has left the list, such as by a decision, keeps its way on.
        let before = here.and_then(|here| streets.iter().rfind(|(index, _)| *index < here));
        let after = here.and_then(|here| streets.iter().find(|(index, _)| *index > here));
        One {
            file: file.into(),
            current,
            outcome,
            plan: here.and_then(|here| area.streets.get(here)?.plan.clone()),
            problems,
            study,
            etag,
            read_only,
            followers: area.streets.iter().filter(|s| s.like.as_deref() == Some(file)).count(),
            place: at.map(|at| at + 1),
            found: streets.len(),
            before: before.map(|(_, street)| Neighbour::of(street)),
            after: after.map(|(_, street)| Neighbour::of(street)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_never_larger_than_the_most() {
        let size = |limit| Choice { limit, ..Choice::default() }.size();
        assert_eq!([size(None), size(Some(0)), size(Some(usize::MAX))], [PAGE, 1, MOST]);
    }
}
