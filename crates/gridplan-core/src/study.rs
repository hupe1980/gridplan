//! The study file: what is assumed, with its source.

use crate::fix::Fix;
use crate::price::{Decision, Prices};
use crate::problem::{Problem, Text, printable, text, unread};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Most bytes read from a grid or study file.
pub const MAX_FILE_BYTES: u64 = 64 << 20;
/// Most years in a study.
pub const MAX_YEARS: usize = 12;

/// A device that arrives in homes over the years.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Device {
    /// A heat pump.
    HeatPump,
    /// An electric car charged at home.
    Car,
    /// A solar system on the roof.
    Solar,
}

impl Device {
    /// All devices, in the order of every per-device array.
    pub const ALL: [Device; 3] = [Device::HeatPump, Device::Car, Device::Solar];

    /// The device's name in a study file.
    pub fn key(self) -> &'static str {
        match self {
            Device::HeatPump => "heat_pump",
            Device::Car => "car",
            Device::Solar => "solar",
        }
    }
}

/// How a device spreads: the share of homes that have one, by year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    /// Share of homes (0 to 1) in stated years; linear between them, constant outside.
    pub share: BTreeMap<String, f64>,
    /// Where the figures come from.
    pub source: String,
    /// When they were published or agreed, `YYYY-MM`.
    pub date: String,
    /// Smallest and largest rated electrical power in kW, in place of the built-in range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kw: Option<[f64; 2]>,
}

/// Growth of every device. A device that plays no part is stated with a share of 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growths {
    /// Heat pumps.
    pub heat_pump: Growth,
    /// Cars charged at home.
    pub car: Growth,
    /// Solar systems.
    pub solar: Growth,
}

impl Growths {
    /// The growth of one device.
    pub fn of(&self, device: Device) -> &Growth {
        match device {
            Device::HeatPump => &self.heat_pump,
            Device::Car => &self.car,
            Device::Solar => &self.solar,
        }
    }
}

/// The voltage band, relative to the rated voltage.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voltage {
    /// Lowest voltage.
    pub min: f64,
    /// Highest voltage.
    pub max: f64,
}

/// What stands behind the loads of the grid. Every load is one home unless stated here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Homes {
    /// Homes behind a load, by load id.
    #[serde(default)]
    pub count: BTreeMap<String, u32>,
    /// Loads that are no homes, and generators that are no solar systems. They keep the power
    /// the grid file gives them.
    #[serde(default)]
    pub fixed: Vec<gridflow::Id>,
    /// Homes that have a device today.
    #[serde(default)]
    pub known: Known,
}

/// Homes that have a device today, by the id of their load. An id stands there once for every
/// such home behind the load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Known {
    /// Homes with a heat pump.
    pub heat_pump: Vec<gridflow::Id>,
    /// Homes with a car charged at home.
    pub car: Vec<gridflow::Id>,
    /// Homes with a solar system the grid file does not have.
    pub solar: Vec<gridflow::Id>,
}

impl Known {
    /// The homes with one device.
    pub fn of(&self, device: Device) -> &[gridflow::Id] {
        match device {
            Device::HeatPump => &self.heat_pump,
            Device::Car => &self.car,
            Device::Solar => &self.solar,
        }
    }
}

/// What fills in for zero-sequence impedances the grid file does not give.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cable {
    /// Cross-section of the neutral relative to a phase: 1 for NAYY 4x150.
    pub neutral: f64,
    /// Where that comes from.
    pub source: String,
    /// When it was looked up, `YYYY-MM`.
    pub date: String,
}

fn one() -> u32 {
    1
}

/// Everything a result depends on besides the grid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    /// What the planner calls the street.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The grid file, relative to the study file.
    pub grid: String,
    /// Another study beside this one. Years, accepted share, seed, voltage band, growth, prices and
    /// fixes that this one does not state are that one's, except fixes that name a node, a size or a
    /// cost: those belong to its street.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub like: Option<String>,
    /// The years examined, rising.
    pub years: Vec<u16>,
    /// The share of futures that may break a limit.
    pub accept: f64,
    /// Where the random draws start.
    #[serde(default = "one")]
    pub seed: u32,
    /// The voltage band.
    pub voltage: Voltage,
    /// The neutral of cables whose zero-sequence impedance the grid file does not give.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cable: Option<Cable>,
    /// What stands behind the loads.
    #[serde(default)]
    pub homes: Homes,
    /// How devices spread.
    pub growth: Growths,
    /// Rates for what the fixes build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prices: Option<Prices>,
    /// What could be done about the street.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fix: Vec<Fix>,
    /// What was decided for the street.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
}

/// Whether a fix, as it stands in a file, belongs to its street.
fn is_own(fix: &toml::Value) -> bool {
    fix.clone().try_into::<Fix>().is_ok_and(|fix| fix.is_own())
}

fn table(text: &str) -> Result<toml::Table, Vec<Problem>> {
    toml::from_str(text).map_err(|e| at_line(text, &e))
}

fn at_line(text: &str, error: &toml::de::Error) -> Vec<Problem> {
    let line =
        error.span().map_or(1, |span| text.bytes().take(span.start).filter(|b| *b == b'\n').count() + 1);
    vec![Problem::new(text!("line {line}", "Zeile {line}"), unread(error.message()))]
}

fn checked(study: Study) -> Result<Study, Vec<Problem>> {
    let problems = study.problems();
    if problems.is_empty() { Ok(study) } else { Err(problems) }
}

impl Study {
    /// Reads a study file that stands for itself.
    ///
    /// # Errors
    /// Every problem found. A file that is not a study at all gives one, with its line.
    pub fn from_toml(text: &str) -> Result<Study, Vec<Problem>> {
        let table = table(text)?;
        if table.contains_key("like") {
            let message = Text::new(
                "this study takes figures from another one, which is not at hand here",
                "Diese Studie übernimmt Angaben aus einer anderen, die hier nicht vorliegt.",
            );
            return Err(vec![Problem::new("like", message)]);
        }
        checked(toml::from_str(text).map_err(|e| at_line(text, &e))?)
    }

    /// The file of the study this one is like, if it is like one.
    pub fn likeness(text: &str) -> Option<String> {
        table(text).ok()?.get("like")?.as_str().map(str::to_owned)
    }

    /// Reads a study file that is like another one, whose text is `other`. What both state counts
    /// as this one says it.
    ///
    /// # Errors
    /// As for [`Study::from_toml`], or the other one is like a third.
    pub fn from_toml_like(text: &str, other: &str) -> Result<Study, Vec<Problem>> {
        let mut study = table(text)?;
        let mut other = table(other)
            .map_err(|p| p.iter().map(|p| Problem::new("like", p.whole())).collect::<Vec<_>>())?;
        if other.contains_key("like") {
            let message = Text::new(
                "that study is itself like another one; name the one that states the figures",
                "Diese Studie folgt selbst einer anderen. Nenn die, in der die Angaben stehen.",
            );
            return Err(vec![Problem::new("like", message)]);
        }
        for key in ["years", "accept", "seed", "voltage", "prices"] {
            if let Some(value) = other.remove(key) {
                study.entry(key).or_insert(value);
            }
        }
        if let Some(toml::Value::Table(theirs)) = other.remove("growth") {
            let own = study.entry("growth").or_insert_with(|| toml::Value::Table(toml::Table::new()));
            if let toml::Value::Table(own) = own {
                theirs.into_iter().for_each(|(device, growth)| {
                    own.entry(device).or_insert(growth);
                });
            }
        }
        if let Some(toml::Value::Array(theirs)) = other.remove("fix") {
            let own = study.entry("fix").or_insert_with(|| toml::Value::Array(Vec::new()));
            if let toml::Value::Array(own) = own {
                let named = |fix: &toml::Value, all: &[toml::Value]| {
                    all.iter().any(|other| other.get("name") == fix.get("name"))
                };
                let mut all: Vec<toml::Value> =
                    theirs.into_iter().filter(|fix| !is_own(fix) && !named(fix, own)).collect();
                all.append(own);
                *own = all;
            }
        }
        checked(study.try_into().map_err(|e: toml::de::Error| {
            vec![Problem::new(Text::new("study", "Studie"), unread(e.message()))]
        })?)
    }

    /// Reads a study from JSON, the form it has in an [`Outcome`](crate::Outcome).
    ///
    /// # Errors
    /// As for [`Study::from_toml`].
    pub fn from_json(text: &str) -> Result<Study, Vec<Problem>> {
        let study: Study = serde_json::from_str(text).map_err(|e| {
            let line = e.line();
            vec![Problem::new(text!("line {line}", "Zeile {line}"), unread(&e.to_string()))]
        })?;
        let problems = study.problems();
        if problems.is_empty() { Ok(study) } else { Err(problems) }
    }

    /// Everything wrong with the figures.
    pub fn problems(&self) -> Vec<Problem> {
        let mut found = Vec::new();
        let mut wrong = |place: &str, message: Text| found.push(Problem::new(place, message));
        if self.name.chars().count() > 60 || self.name.chars().any(char::is_control) {
            wrong(
                "name",
                Text::new(
                    "use up to 60 characters of plain text on one line",
                    "Nimm höchstens 60 Zeichen einfachen Text in einer Zeile.",
                ),
            );
        }
        if self.grid.is_empty() || self.grid.chars().any(char::is_control) {
            wrong("grid", Text::new("name the grid file", "Nenn die Netzdatei."));
        }
        if self.years.is_empty() || self.years.len() > MAX_YEARS {
            wrong("years", text!("give 1 to {MAX_YEARS} years", "Gib 1 bis {MAX_YEARS} Jahre an."));
        }
        if self.years.windows(2).any(|pair| pair[0] >= pair[1]) {
            wrong(
                "years",
                Text::new(
                    "list the years in rising order, each once",
                    "Nenn die Jahre aufsteigend und jedes einmal.",
                ),
            );
        }
        if !(self.accept > 0.0 && self.accept <= 0.5) {
            wrong(
                "accept",
                Text::new(
                    "give the share of futures that may break a limit, above 0 and up to 0.5",
                    "Gib den Anteil der Zukünfte an, die eine Grenze reißen dürfen: über 0 und höchstens 0.5.",
                ),
            );
        }
        let Voltage { min, max } = self.voltage;
        if !(0.5..1.0).contains(&min) {
            wrong(
                "voltage.min",
                Text::new(
                    "give a share of the rated voltage from 0.5 to below 1, such as 0.90",
                    "Gib einen Anteil der Nennspannung ab 0.5 und unter 1 an, etwa 0.90.",
                ),
            );
        }
        if !(max > 1.0 && max <= 1.5) {
            wrong(
                "voltage.max",
                Text::new(
                    "give a share of the rated voltage above 1 and up to 1.5, such as 1.10",
                    "Gib einen Anteil der Nennspannung über 1 und höchstens 1.5 an, etwa 1.10.",
                ),
            );
        }
        for (load, count) in &self.homes.count {
            let place = format!("homes.count.{}", printable(load));
            match load.parse::<i64>() {
                Err(_) => wrong(
                    &place,
                    Text::new(
                        "name a load by its id, a whole number",
                        "Nenn eine Last mit ihrer Nummer, einer ganzen Zahl.",
                    ),
                ),
                Ok(id) if self.homes.fixed.contains(&id) => {
                    wrong(
                        &place,
                        Text::new(
                            "a fixed load has no homes; list it in one of the two",
                            "Eine feste Last hat keine Haushalte. Führ sie nur an einer der beiden Stellen auf.",
                        ),
                    );
                }
                Ok(_) if *count == 0 => wrong(
                    &place,
                    Text::new(
                        "a load without homes belongs in homes.fixed",
                        "Eine Last ohne Haushalte gehört in homes.fixed.",
                    ),
                ),
                Ok(_) => {}
            }
        }
        if let Some(cable) = &self.cable {
            cable_problems(cable, &mut wrong);
        }
        for device in Device::ALL {
            growth_problems(device.key(), self.growth.of(device), &mut wrong);
        }
        if let Some(prices) = &self.prices {
            crate::price::problems(prices, &mut wrong);
        }
        if let Some(decision) = &self.decision {
            crate::price::decision_problems(decision, &self.fix, &mut wrong);
        }
        crate::fix::problems(&self.fix, &mut |place, message| found.push(Problem::new(place, message)));
        found
    }

    /// The sizes of transformers in the price list in kVA, rising.
    pub(crate) fn sizes(&self) -> Vec<f64> {
        let listed = self.prices.iter().flat_map(|prices| prices.transformer.keys());
        let mut sizes: Vec<f64> = listed.filter_map(|size| size.parse().ok()).collect();
        sizes.sort_by(f64::total_cmp);
        sizes
    }

    /// What the calculation depends on besides the grid, as text. Names, sources, costs and the
    /// decision are not in it: another one leaves every future as it is. The sizes of the price list
    /// are, if a fix goes by them.
    pub fn question(&self) -> String {
        let mut asked = serde_json::json!(self);
        let leave_out = |of: &mut serde_json::Value, fields: &[&str]| {
            if let Some(of) = of.as_object_mut() {
                of.retain(|field, _| !fields.contains(&field.as_str()));
            }
        };
        leave_out(&mut asked, &["name", "grid", "like", "prices", "decision"]);
        if let Some(cable) = asked.get_mut("cable") {
            leave_out(cable, &["source", "date"]);
        }
        for device in Device::ALL {
            leave_out(&mut asked["growth"][device.key()], &["source", "date"]);
        }
        if self.fix.iter().any(|fix| fix.transformer_steps.is_some()) {
            asked["sizes"] = self.sizes().into();
        }
        if let Some(fixes) = asked.get_mut("fix").and_then(serde_json::Value::as_array_mut) {
            for fix in fixes {
                leave_out(fix, &["name", "cost"]);
            }
        }
        asked.to_string()
    }

    /// The share of homes that have a device in a year.
    pub fn share(&self, device: Device, year: u16) -> f64 {
        let points = points(self.growth.of(device));
        let year = f64::from(year);
        let mut before: Option<(f64, f64)> = None;
        for (at, share) in points {
            if year <= at {
                return before.map_or(share, |(y0, s0)| s0 + (share - s0) * (year - y0) / (at - y0));
            }
            before = Some((at, share));
        }
        before.map_or(0.0, |(_, share)| share)
    }
}

/// The stated years and shares, in the order of the years.
fn points(growth: &Growth) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> =
        growth.share.iter().filter_map(|(y, s)| Some((f64::from(y.parse::<u16>().ok()?), *s))).collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points
}

fn cable_problems(Cable { neutral, source, date }: &Cable, wrong: &mut impl FnMut(&str, Text)) {
    if !(0.2..=1.5).contains(neutral) {
        wrong(
            "cable.neutral",
            Text::new(
                "give the neutral's cross-section relative to a phase, such as 1.0 for NAYY 4x150 or 0.5",
                "Gib den Querschnitt des Neutralleiters im Verhältnis zum Außenleiter an, etwa 1.0 für NAYY 4x150 oder 0.5.",
            ),
        );
    }
    source_problems("cable", source, date, wrong);
}

fn growth_problems(key: &str, growth: &Growth, wrong: &mut impl FnMut(&str, Text)) {
    let place = |field: &str| format!("growth.{key}.{field}");
    if growth.share.is_empty() {
        wrong(
            &place("share"),
            Text::new(
                "give at least one year, such as { 2026 = 0.05, 2045 = 0.60 }",
                "Gib mindestens ein Jahr an, etwa { 2026 = 0.05, 2045 = 0.60 }.",
            ),
        );
    }
    for (year, share) in &growth.share {
        let shown = printable(year);
        if year.len() != 4 || year.parse::<u16>().is_err() {
            wrong(&place("share"), text!("\"{shown}\" is no year", "„{shown}“ ist kein Jahr."));
        }
        if !(0.0..=1.0).contains(share) {
            wrong(
                &place("share"),
                text!(
                    "{shown}: give a share of homes from 0 to 1",
                    "{shown}: Gib einen Anteil der Haushalte von 0 bis 1 an."
                ),
            );
        }
    }
    if points(growth).windows(2).any(|pair| pair[0].1 > pair[1].1) {
        wrong(
            &place("share"),
            Text::new(
                "a later year has a smaller share; devices do not leave a home here",
                "Ein späteres Jahr hat einen kleineren Anteil. Geräte verschwinden hier nicht wieder.",
            ),
        );
    }
    source_problems(&format!("growth.{key}"), &growth.source, &growth.date, wrong);
    if let Some([from, to]) = growth.kw
        && !(from > 0.0 && from <= to && to <= 100.0)
    {
        wrong(
            &place("kw"),
            Text::new(
                "give the smallest and the largest power in kW, such as [2.0, 4.0]",
                "Gib die kleinste und die größte Leistung in kW an, etwa [2.0, 4.0].",
            ),
        );
    }
}

pub(crate) fn source_problems(of: &str, source: &str, date: &str, wrong: &mut impl FnMut(&str, Text)) {
    if source.trim().is_empty() {
        wrong(
            &format!("{of}.source"),
            Text::new("say where the figures come from", "Sag, woher die Zahlen stammen."),
        );
    }
    if source.chars().any(char::is_control) {
        wrong(
            &format!("{of}.source"),
            Text::new(
                "holds a control character; use plain text on one line",
                "Enthält ein Steuerzeichen. Nimm einfachen Text in einer Zeile.",
            ),
        );
    }
    if let Some(problem) = month_problem(date) {
        wrong(&format!("{of}.date"), problem);
    }
}

/// What is wrong with a month, `YYYY-MM`.
pub(crate) fn month_problem(date: &str) -> Option<Text> {
    let month = date.strip_prefix("20").and_then(|rest| rest.get(3..)).and_then(|m| m.parse::<u8>().ok());
    let right = date.len() == 7
        && date.as_bytes().get(4) == Some(&b'-')
        && month.is_some_and(|m| (1..=12).contains(&m));
    (!right).then(|| {
        Text::new(
            "give the month the figures are from, such as \"2026-06\"",
            "Gib den Monat an, von dem die Angabe ist, etwa \"2026-06\".",
        )
    })
}
