//! The folder and its answers.

use crate::view::{Choice, Now, One};
use gridplan::files::{self, Failure, fingerprint, is_plain};
use gridplan_core::area::{Area, AreaStreet, Refused};
use gridplan_core::{Limit, Problem, RunOptions, Street, Study, Text};
use gridplan_events::payload::{self, Reason, StreetAnswered, StreetWithdrawn};
use gridplan_events::{EventType, STREET_ANSWERED, STREET_WITHDRAWN, envelope};
use gridplan_service::{Journal, ops::Health};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Time between two looks at the folder.
const PAUSE: Duration = Duration::from_secs(1);
/// Time between two writings of the area while streets are being answered.
const WRITING: Duration = Duration::from_secs(10);
/// The file of the events, in the folder.
const JOURNAL: &str = "events.jsonl";

/// A folder of streets and what is known about them.
#[derive(Debug)]
pub struct Planner {
    pub(crate) folder: PathBuf,
    /// Who the events come from.
    source: String,
    journal: Journal,
    pub(crate) read_only: bool,
    options: RunOptions,
    state: Mutex<State>,
    saving: Mutex<()>,
}

#[derive(Debug, Default)]
pub(crate) struct State {
    pub streets: BTreeMap<String, Entry>,
    /// The study being answered.
    pub now: Option<String>,
    /// Why the folder cannot be read.
    pub trouble: Option<Text>,
    /// Grids that no study names.
    pub grids: Vec<String>,
    /// Streets calculated since the start; a kept answer is not.
    calculated: u64,
    /// Time one answer takes that has to be worked out or written, from those so far.
    pub pace: Option<Duration>,
    /// The area of the answers, until one of them changes.
    area: Option<Arc<Area>>,
    /// The answers that stand according to the events, by study.
    told: BTreeMap<String, Value>,
    /// Studies that were gone at the look before. An editor may take a file away for a moment.
    gone: BTreeSet<String>,
    /// When the page and the table were written, if they are behind.
    behind: Option<Instant>,
}

#[derive(Debug, Default)]
pub(crate) struct Entry {
    /// The files as last seen.
    seen: String,
    /// Whether they were the same at the look before: a file still being written is not.
    still: bool,
    /// The grid and the followed study, as the study names them at this state.
    needs: (String, Vec<String>),
    /// The files the answer is for, and the answer.
    pub answer: Option<(String, Result<AreaStreet, Refused>)>,
    /// What an event says about the answer.
    news: Option<Value>,
}

impl Entry {
    /// Whether the answer is for the files as they are.
    pub fn is_current(&self) -> bool {
        self.answer.as_ref().is_some_and(|(of, _)| *of == self.seen)
    }
}

/// Why a study was not saved.
pub(crate) enum Unsaved {
    Unknown,
    ReadOnly,
    Changed,
    Refused(Vec<Problem>),
}

impl Planner {
    /// A planner of this folder, whose events come from `source`, a URI. Nothing is answered
    /// before [`Planner::work`] or [`Planner::step`].
    ///
    /// # Errors
    /// The events in the folder cannot be read.
    pub fn new(
        folder: PathBuf,
        source: &str,
        read_only: bool,
        options: RunOptions,
    ) -> Result<Planner, String> {
        let journal = Journal::open(&folder.join(JOURNAL)).map_err(|e| format!("{JOURNAL}: {e}"))?;
        let mut state = State::default();
        for mut event in journal.all().map_err(|e| format!("{JOURNAL}: {e:?}"))? {
            let Some(study) = event["subject"].as_str().map(str::to_owned) else { continue };
            if event["type"] == STREET_ANSWERED.name {
                state.told.insert(study, event["data"].take());
            } else if event["type"] == STREET_WITHDRAWN.name {
                state.told.remove(&study);
            }
        }
        let (state, saving) = (Mutex::new(state), Mutex::default());
        let planner = Planner { folder, source: source.into(), journal, read_only, options, state, saving };
        // Whoever asks first is not told that the folder is empty.
        planner.look();
        Ok(planner)
    }

    /// Watches the folder and answers what changed, for as long as the program runs.
    pub fn work(&self) {
        loop {
            let looked = Instant::now();
            self.look();
            while looked.elapsed() < PAUSE && self.answer_one() {
                self.write_area(WRITING);
            }
            let rest = PAUSE.saturating_sub(looked.elapsed());
            if !rest.is_zero() {
                self.write_area(Duration::ZERO);
                std::thread::sleep(rest);
            }
        }
    }

    /// Looks at the folder once and answers one street. Whether there was one to answer.
    pub fn step(&self) -> bool {
        self.look();
        let worked = self.answer_one();
        self.write_area(Duration::ZERO);
        worked
    }

    /// Answers one waiting street: a changed one before a new one, each by file name. Whether there was one.
    fn answer_one(&self) -> bool {
        let next = {
            let mut state = self.state();
            // What somebody changed comes before what nobody has seen yet.
            let waiting = state.streets.iter().filter(|(_, e)| e.still && !e.is_current());
            let next = waiting.min_by_key(|(_, e)| e.answer.is_none());
            let next = next.map(|(file, e)| (file.clone(), e.seen.clone()));
            state.now = next.as_ref().map(|(file, _)| file.clone());
            next
        };
        let Some((file, seen)) = next else { return false };
        let began = Instant::now();
        let path = self.folder.join(&file);
        let answer = plain(&path)
            .map_err(|failure| Refused { file: file.clone(), problems: failure.into_problems() })
            .and_then(|()| files::answer(&path, true, &self.options));
        let mut state = self.state();
        state.now = None;
        state.calculated += u64::from(answer.as_ref().is_ok_and(|a| a.new));
        // Kept answers are read in no time and say nothing about the rest; writing reports anew does.
        let took = began.elapsed();
        if took > Duration::from_millis(50) {
            state.pace = Some(state.pace.map_or(took, |before| (before * 7 + took) / 8));
        }
        let news = answer.as_ref().ok().map(|a| news(&a.row));
        if let Some(entry) = state.streets.get_mut(&file) {
            entry.answer = Some((seen, answer.map(|a| a.row)));
            entry.news = news;
        }
        state.changed();
        self.tell(&mut state, &file);
        true
    }

    /// Notes which files are there and whether they changed.
    fn look(&self) {
        let studies = files::studies(&self.folder);
        let grids = files::grids(&self.folder).unwrap_or_default();
        let grids: Vec<String> = grids.iter().map(|path| files::name(path)).collect();
        let mut state = self.state();
        let studies = match studies {
            Ok(studies) => studies,
            Err(failure) => {
                state.trouble = failure.into_problems().into_iter().next().map(|problem| problem.message);
                return;
            }
        };
        state.trouble = None;
        let mut stamps = BTreeMap::new();
        let mut stamp = |file: &str| -> String {
            let new = || stamp_of(&self.folder.join(file));
            stamps.entry(file.to_owned()).or_insert_with(new).clone()
        };
        let before = state.streets.len();
        let there: BTreeSet<String> = studies.iter().map(|path| files::name(path)).collect();
        state.streets.retain(|file, _| there.contains(file));
        let gone = before != state.streets.len();
        for file in there {
            let own = stamp(&file);
            let entry = state.streets.entry(file.clone()).or_default();
            if entry.needs.0 != own {
                entry.needs = (own.clone(), needs(&self.folder.join(&file)));
            }
            let seen = entry.needs.1.iter().fold(own, |all, other| format!("{all} {}", stamp(other)));
            entry.still = entry.seen == seen;
            entry.seen = seen;
        }
        if gone {
            state.changed();
        }
        let named: BTreeSet<&String> = state.streets.values().flat_map(|entry| &entry.needs.1).collect();
        let grids = grids.into_iter().filter(|grid| !named.contains(grid)).collect();
        state.grids = grids;
        let missing: Vec<String> =
            state.told.keys().filter(|file| !state.streets.contains_key(*file)).cloned().collect();
        for file in missing.iter().filter(|file| state.gone.contains(*file)).cloned().collect::<Vec<_>>() {
            self.tell(&mut state, &file);
        }
        state.gone = missing.into_iter().collect();
    }

    /// Records an event if the answer of this study is another than the last one told.
    fn tell(&self, state: &mut State, file: &str) {
        let told = state.told.get(file);
        let withdrawn = |reason| json!(StreetWithdrawn { study: file.into(), reason });
        let (kind, data) = match state.streets.get(file) {
            Some(Entry { news: Some(news), .. }) if told != Some(news) => (&STREET_ANSWERED, news.clone()),
            Some(Entry { news: None, .. }) if told.is_some() => {
                (&STREET_WITHDRAWN, withdrawn(Reason::Refused))
            }
            None if told.is_some() => (&STREET_WITHDRAWN, withdrawn(Reason::Removed)),
            _ => return,
        };
        if let Err(why) = self.record(kind, file, &data) {
            eprintln!("{JOURNAL}: {file:?}: {why}");
        } else if *kind == STREET_ANSWERED {
            state.told.insert(file.into(), data);
        } else {
            state.told.remove(file);
        }
    }

    fn record(&self, kind: &EventType, file: &str, data: &Value) -> Result<(), String> {
        let now = jiff::Timestamp::now();
        let id = [self.source.as_str(), file, &now.as_nanosecond().to_string(), &data.to_string()];
        let id = fingerprint(&id.map(str::as_bytes));
        let event = envelope::build(kind, &id, &self.source, file, now, data).map_err(|e| e.to_string())?;
        let event = serde_json::from_slice(&envelope::to_json(&event)).map_err(|e| e.to_string())?;
        self.journal.append(&event).map_err(|e| e.to_string())
    }

    pub(crate) fn journal(&self) -> &Journal {
        &self.journal
    }

    /// The page and the table, as `gridplan area` writes them, if they are behind for so long.
    fn write_area(&self, patience: Duration) {
        {
            let mut state = self.state();
            if state.behind.is_none_or(|since| since.elapsed() < patience) {
                return;
            }
            state.behind = None;
        }
        if let Err(failure) = files::write_area(&self.folder, &self.area(), true) {
            for problem in failure.into_problems() {
                eprintln!("{problem}");
            }
        }
    }

    /// All answers in their order.
    pub(crate) fn area(&self) -> Arc<Area> {
        let mut state = self.state();
        if let Some(area) = &state.area {
            return area.clone();
        }
        let (mut streets, mut refused) = (Vec::new(), Vec::new());
        for (_, answer) in state.streets.values().filter_map(|e| e.answer.as_ref()) {
            match answer {
                Ok(row) => streets.push(row.clone()),
                Err(one) => refused.push(one.clone()),
            }
        }
        let area = Arc::new(files::area(&self.folder, streets, refused));
        state.area = Some(area.clone());
        area
    }

    /// The streets of a choice and what is known about all of them.
    pub(crate) fn now(&self, choice: &Choice) -> Now {
        let area = self.area();
        Now::of(&area, choice, &self.state(), self.read_only)
    }

    /// A street by its study file, if the folder has it, with its neighbours in a choice.
    pub(crate) fn one(&self, file: &str, choice: &Choice) -> Option<One> {
        let path = self.path(file)?;
        let study = files::read(&path).ok()?;
        let area = self.area();
        let state = self.state();
        let entry = state.streets.get(file)?;
        let problems = match &entry.answer {
            Some((_, Err(refused))) => refused.problems.clone(),
            _ => Vec::new(),
        };
        let answered = matches!(entry.answer, Some((_, Ok(_))));
        let current = entry.is_current();
        drop(state);
        let outcome = answered.then(|| files::last(&self.folder, file)).flatten();
        let etag = fingerprint(&[study.as_bytes()]);
        Some(One::of(&area, choice, file, current, outcome, problems, study, etag, self.read_only))
    }

    /// The report of a street, if it was answered.
    pub(crate) fn report(&self, file: &str) -> Option<String> {
        let path = self.path(file)?;
        let answered = matches!(self.state().streets.get(file)?.answer, Some((_, Ok(_))));
        answered.then(|| files::read(&path.with_extension("html")).ok()).flatten()
    }

    /// Saves a study that is accepted, over the one with this fingerprint. Returns the new one.
    pub(crate) fn save(&self, file: &str, text: &str, etag: &str) -> Result<String, Unsaved> {
        if self.read_only {
            return Err(Unsaved::ReadOnly);
        }
        let path = self.path(file).ok_or(Unsaved::Unknown)?;
        let refused = |failure: Failure| Unsaved::Refused(failure.into_problems());
        let (study, _) = files::study(&self.folder, text).map_err(refused)?;
        plain_grid(&study).map_err(refused)?;
        let at = self.folder.join(&study.grid);
        let grid = files::grid(&at).map_err(|failure| {
            if !at.exists() {
                return refused(no_grid("the folder has no such grid", "Im Ordner liegt kein solches Netz."));
            }
            // What is wrong with the grid, placed at its name in the study, not at the server's path.
            let name = Text::new(study.grid.clone(), study.grid.clone());
            let problems = failure.into_problems().into_iter();
            Unsaved::Refused(problems.map(|p| Problem { place: name.clone(), message: p.message }).collect())
        })?;
        let grid = grid.json().map_err(|p| refused(p.into()))?;
        Street::new(&grid, &study).map_err(|p| refused(p.into()))?;
        // From the look at the old file to the new one in its place, nobody else saves.
        let _alone = self.saving.lock().unwrap_or_else(PoisonError::into_inner);
        let old = files::read(&path).map_err(|_| Unsaved::Unknown)?;
        if fingerprint(&[old.as_bytes()]) != etag {
            return Err(Unsaved::Changed);
        }
        files::write(&path, text).map_err(|e| refused(Failure::at(Path::new(file), &e)))?;
        // From now on the answer is for an older file; the next look notes the new one.
        if let Some(entry) = self.state().streets.get_mut(file) {
            entry.seen.clear();
        }
        eprintln!("saved {file:?}");
        Ok(fingerprint(&[text.as_bytes()]))
    }

    /// Writes a study that follows `like` for every grid that has none. Returns how many were
    /// written and what stopped the others.
    pub(crate) fn follow(&self, like: &str) -> Result<(usize, Vec<Refused>), Unsaved> {
        if self.read_only {
            return Err(Unsaved::ReadOnly);
        }
        let like = self.path(like).ok_or(Unsaved::Unknown)?;
        let names = self.state().grids.clone();
        let grids: Vec<PathBuf> = names.iter().map(|name| self.folder.join(name)).collect();
        let results =
            files::follow(&grids, &like).map_err(|failure| Unsaved::Refused(failure.into_problems()))?;
        let mut refused = Vec::new();
        for (file, result) in names.into_iter().zip(results) {
            if let Err(failure) = result {
                refused.push(Refused { file, problems: self.here(failure) });
            }
        }
        Ok((grids.len() - refused.len(), refused))
    }

    /// Problems without the path of the folder.
    fn here(&self, failure: Failure) -> Vec<Problem> {
        let folder = format!("{}{}", self.folder.display(), std::path::MAIN_SEPARATOR);
        let bare = |p: &Problem| Problem::new(p.place.without(&folder), p.message.without(&folder));
        failure.into_problems().iter().map(bare).collect()
    }

    /// Streets calculated since the start; one answered from what is kept aside does not count.
    pub fn calculated(&self) -> u64 {
        self.state().calculated
    }

    /// What whoever runs the service wants to know.
    pub fn health(&self) -> Health {
        let state = self.state();
        let count = |which: fn(&Entry) -> bool| state.streets.values().filter(|e| which(e)).count() as f64;
        Health {
            trouble: state.trouble.as_ref().map(|text| text.en.clone()),
            gauges: vec![
                ("streets", "Studies in the folder", count(|_| true)),
                (
                    "streets_waiting",
                    "Studies whose answer is missing or older than their files",
                    count(|e| !e.is_current()),
                ),
                (
                    "streets_refused",
                    "Studies that are refused",
                    count(|e| matches!(e.answer, Some((_, Err(_))))),
                ),
            ],
        }
    }

    /// The path of a study the folder is known to have. A name that is not among them, such as
    /// one that leads elsewhere, has none.
    fn path(&self, file: &str) -> Option<PathBuf> {
        self.state().streets.contains_key(file).then(|| self.folder.join(file))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    /// The area has to be put together and written again.
    fn changed(&mut self) {
        self.area = None;
        self.behind = self.behind.or_else(|| Some(Instant::now()));
    }
}

/// What changes when a file does.
fn stamp_of(path: &Path) -> String {
    if path.is_dir() {
        // A SimBench folder changes with any of its tables.
        let tables = gridplan_core::import::simbench_tables();
        return tables
            .iter()
            .map(|name| stamp_of(&path.join(format!("{name}.csv"))))
            .collect::<Vec<_>>()
            .join(",");
    }
    let changed = std::fs::metadata(path).ok().and_then(|about| {
        let at = about.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
        Some(format!("{}@{}", about.len(), at.as_nanos()))
    });
    changed.unwrap_or_else(|| "none".into())
}

/// The files beside a study that its answer depends on.
fn needs(study: &Path) -> Vec<String> {
    let Ok(text) = files::read(study) else { return Vec::new() };
    let table: toml::Table = toml::from_str(&text).unwrap_or_default();
    let named = ["grid", "like"].iter().filter_map(|key| table.get(*key)?.as_str());
    named.filter(|name| is_plain(name)).map(str::to_owned).collect()
}

/// An answer as an event says it, read back from its text so that it equals one from the file.
fn news(row: &AreaStreet) -> Value {
    let limit = |limit| match limit {
        Limit::LowVoltage => payload::Limit::LowVoltage,
        Limit::HighVoltage => payload::Limit::HighVoltage,
        Limit::Overload => payload::Limit::Overload,
        Limit::NoSolution => payload::Limit::NoSolution,
    };
    let verdict = &row.verdict;
    let years = verdict.years.iter();
    let first = verdict.first_break.as_ref();
    let data = json!(StreetAnswered {
        study: row.file.clone(),
        name: row.name.clone(),
        homes: row.homes,
        until: verdict.until,
        settled: verdict.settled,
        accept: row.accept(),
        years: years.map(|y| payload::Year { year: y.year, broken: y.broken, futures: y.futures }).collect(),
        first_break: first.map(|f| payload::FirstBreak { year: f.year, limit: limit(f.limit) }),
        cheapest: row.cheapest.as_ref().map(|fix| payload::Fix { name: fix.name.clone(), eur: fix.eur }),
        decided: row.plan.as_ref().filter(|plan| plan.decided).map(|plan| payload::Decided {
            name: plan.name.clone(),
            year: plan.year,
            eur: plan.price.as_ref().map(|price| price.eur),
        }),
    });
    serde_json::from_str(&data.to_string()).unwrap_or(data)
}

/// Refuses a study whose grid is not beside it. What cannot be read is refused later, with the
/// reason.
fn plain(path: &Path) -> Result<(), Failure> {
    let folder = path.parent().unwrap_or(Path::new(""));
    match files::read(path).and_then(|text| files::study(folder, &text)) {
        Ok((study, _)) => plain_grid(&study),
        Err(_) => Ok(()),
    }
}

fn plain_grid(study: &Study) -> Result<(), Failure> {
    if is_plain(&study.grid) {
        return Ok(());
    }
    Err(no_grid(
        "name a file in the folder of the study, without a path",
        "Nenn eine Datei im Ordner der Studie, ohne Pfad.",
    ))
}

fn no_grid(en: &str, de: &str) -> Failure {
    Problem::new("grid", Text::new(en, de)).into()
}
