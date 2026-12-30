//! A connection request: does it fit, if not how much does, and with which fix.
//!
//! Before refusing a connection where only part of the capacity is free, an operator offers a
//! flexible connection agreement that states the size of the limit and the periods in which it
//! applies (§ 17 Abs. 2 S. 2 and Abs. 2b EnWG as amended by BGBl. 2026 I Nr. 425, in force
//! 2027-01-01).

use crate::home::{Assumption, Words};
use crate::judge::{self, Beyond, Drawn, Limit, Season, Steps};
use crate::problem::{Problem, Text, printable, text};
use crate::street::Street;
use crate::study::Study;
use crate::verdict::{LOOKS, range};
use crate::{Fixed, RunOptions, SAMPLE, in_parallel, refused, threads};
use gridflow::model::Load;
use gridflow::units::{Vars, Watts};
use gridflow::{Id, Terminal};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

/// Most requests in a study.
pub const MAX_REQUESTS: usize = 8;
/// Most power of a request in kW.
const MAX_KW: f64 = 10_000.0;
/// The step in which the most that fits is searched, in kW.
const STEP_KW: f64 = 0.5;
/// Futures a request is judged on.
const FUTURES: u32 = LOOKS[2];
/// A limit counts as broken further from this on, relative to its value: far above what the power
/// flow leaves open, far below what half a kilowatt does.
const FURTHER: f64 = 1e-6;

/// Something somebody asks to connect.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// What the planner calls it.
    pub name: String,
    /// The node it connects to.
    pub node: Id,
    /// Its power in kW: drawn, or fed in at its peak. Without it, the question is how much fits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kw: Option<f64>,
    /// What it is.
    pub kind: Kind,
    /// The year from which it is connected; one of the years examined.
    pub year: u16,
}

/// What a request connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A load that draws its power at every step, such as a charging point or a heat pump: the
    /// strictest reading of a connection power.
    Load,
    /// A solar system that feeds in on the clear day like those of the grid file.
    Solar,
}

/// The answer to a request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    /// The request.
    pub request: Request,
    /// Whether all of it fits; for a request without a power, whether anything does.
    pub fits: bool,
    /// The most that fits, in steps of 0.5 kW; `None` if all of it does.
    pub most_kw: Option<f64>,
    /// Futures that break a limit in its year: without it, and with all of it, or with the most that
    /// fits for a request without a power.
    pub broken: [u32; 2],
    /// Futures it is judged on.
    pub examined: u32,
    /// Whether more futures could not plausibly change `fits`, at 95 %.
    pub settled: bool,
    /// Until when the street holds with it, among the years from its own on; `None` if it does not
    /// fit.
    pub until: Option<u16>,
    /// Minutes of the six days examined that it adds in which a limit is broken, at full power: middle
    /// and longest over the futures of the lowest numbers. `None` if it fits.
    pub minutes: Option<[u32; 2]>,
    /// Futures the minutes come from.
    pub futures: u32,
    /// The decided fix it is judged with, because that is in service by its year.
    pub counted: Option<String>,
    /// The fixes of the study with which all of it fits: the decided one first, then by cost.
    /// `None` if it needs none.
    pub ways: Option<Vec<Way>>,
    /// The answer in words.
    pub said: Text,
}

/// A fix with which a request fits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Way {
    /// The fix's name.
    pub fix: String,
    /// The first examined year in which it fits with it.
    pub from: u16,
    /// Euros, if the cost is known.
    pub eur: Option<f64>,
    /// Whether it was decided.
    pub decided: bool,
    /// Whether it is a bridge only: limits under § 14a do not end the duty to reinforce.
    pub bridge: bool,
}

/// What every answer to a request assumes.
pub const ASSUMED: Assumption = Assumption {
    text: Words {
        en: "A connection request is answered alone, in its year: a load draws its power at every step, solar feeds in on the clear day like the systems of the grid file. It fits if the street with it breaks a limit in no more futures than the study accepts, of the first 500. Where the street breaks too often without it already, it fits only if it breaks no limit further in any of them. A decided fix in service by then is counted. The minutes it adds count on the five cold days and the clear day examined, not on a year.",
        de: "Eine Anschlussanfrage wird allein beantwortet, in ihrem Jahr: Eine Last zieht ihre Leistung zu jeder Zeit, eine Solaranlage speist am klaren Tag ein wie die Anlagen der Netzdatei. Sie passt, wenn in der Straße mit ihr in höchstens so vielen der ersten 500 Zukünfte eine Grenze reißt, wie die Studie zulässt. Wo schon ohne sie zu oft eine reißt, passt sie nur, wenn sie in keiner davon eine Grenze weiter reißen lässt. Eine beschlossene Maßnahme, die dann in Betrieb ist, zählt mit. Die Minuten, die sie hinzufügt, zählen an den fünf kalten Tagen und dem klaren Tag, nicht über ein Jahr.",
    },
    source: Words {
        en: "flexible connection before refusal: § 17 (2) S. 2 and (2b) EnWG, BGBl. 2026 I Nr. 425",
        de: "flexibler Netzanschluss vor einer Ablehnung: § 17 Abs. 2 S. 2 und Abs. 2b EnWG, BGBl. 2026 I Nr. 425",
    },
};

/// Everything wrong with the requests of a study, before looking at a grid.
pub(crate) fn problems(requests: &[Request], years: &[u16], wrong: &mut impl FnMut(Text, Text)) {
    if requests.len() > MAX_REQUESTS {
        let count = requests.len();
        wrong(
            "request".into(),
            text!(
                "{count} requests; at most {MAX_REQUESTS} are answered at once",
                "{count} Anfragen. Höchstens {MAX_REQUESTS} werden auf einmal beantwortet."
            ),
        );
    }
    for (index, request) in requests.iter().enumerate() {
        let name = printable(&request.name);
        let place = || text!("request \"{name}\"", "Anfrage „{name}“");
        let plain = !request.name.trim().is_empty()
            && request.name.chars().count() <= 60
            && !request.name.chars().any(char::is_control);
        if !plain {
            wrong(
                place(),
                Text::new(
                    "give it a name of up to 60 characters on one line",
                    "Gib ihr einen Namen mit höchstens 60 Zeichen in einer Zeile.",
                ),
            );
        }
        if requests[..index].iter().any(|other| other.name == request.name) {
            wrong(
                place(),
                Text::new("another request has the same name", "Eine andere Anfrage hat denselben Namen."),
            );
        }
        if request.kw.is_some_and(|kw| !(kw > 0.0 && kw <= MAX_KW)) {
            wrong(
                place(),
                Text::new(
                    "kw is the power in kW, above 0 and up to 10000; leave it out to ask how much fits",
                    "kw ist die Leistung in kW, über 0 und höchstens 10000. Lass es weg, um zu fragen, wie viel passt.",
                ),
            );
        }
        if !years.contains(&request.year) {
            let list = years.iter().map(u16::to_string).collect::<Vec<_>>().join(", ");
            wrong(
                place(),
                text!(
                    "year is one of the years examined: {list}",
                    "year ist eines der betrachteten Jahre: {list}."
                ),
            );
        }
    }
}

impl Street {
    /// The street with a request of `kw` at its node, and the study that judges it. A load is a
    /// fixed load of the grid file, solar a solar system of it.
    fn asking(&self, study: &Study, request: &Request, kw: f64) -> Result<(Street, Study), Vec<Problem>> {
        let mut model = self.model.clone();
        let id = crate::fix::highest_id(&model).saturating_add(1);
        let on = [Terminal::A, Terminal::B, Terminal::C];
        let element = Load::new(id, request.node, Watts(kw * 1e3), Vars(0.0)).on(&on);
        let mut asked = Study { request: Vec::new(), fix: Vec::new(), decision: None, ..study.clone() };
        match request.kind {
            Kind::Load => {
                model.loads.push(element);
                asked.homes.fixed.push(id);
            }
            Kind::Solar => model.generators.push(element),
        }
        let street = Street::read(model, &asked)?;
        let (filled, unrated) = (self.filled.clone(), self.unrated.clone());
        let (rules, twins) = (self.rules.clone(), self.twins.clone());
        Ok((Street { filled, unrated, rules, twins, limited: self.limited, ..street }, asked))
    }
}

/// A request at a street as it will be in one year.
struct Desk<'a> {
    street: &'a Street,
    study: &'a Study,
    request: &'a Request,
    /// The year, by its place in the study.
    year: usize,
    /// Futures in which the street breaks a limit without the request.
    already: u32,
    options: &'a RunOptions,
}

impl<'a> Desk<'a> {
    fn new(
        street: &'a Street,
        study: &'a Study,
        request: &'a Request,
        year: u16,
        options: &'a RunOptions,
    ) -> Result<Desk<'a>, Vec<Problem>> {
        let year = study.years.iter().position(|y| *y == year).unwrap_or_default();
        let already = count(street, study, year, options)?;
        Ok(Desk { street, study, request, year, already, options })
    }

    fn accepted(&self, broken: u32) -> bool {
        f64::from(broken) <= self.study.accept * f64::from(FUTURES)
    }

    /// Whether `kw` fit, and in how many futures a limit then breaks.
    fn fits(&self, kw: f64) -> Result<(bool, u32), Vec<Problem>> {
        let (with, asked) = self.street.asking(self.study, self.request, kw)?;
        let broken = count(&with, &asked, self.year, self.options)?;
        let fits = self.accepted(broken) || (!self.accepted(self.already) && self.harmless(&with, &asked)?);
        Ok((fits, broken))
    }

    /// Whether the street with the request breaks no limit that it does not break as far without
    /// it, element by element and season by season, in any future. Both are calculated at the same
    /// moments, those that load either of them most.
    fn harmless(&self, with: &Street, asked: &Study) -> Result<bool, Vec<Problem>> {
        let harm = AtomicBool::new(false);
        let numbers: Vec<u32> = (1..=FUTURES).collect();
        let worse = |with: &Beyond, without: &Beyond| {
            with.iter().any(|(of, by)| match of {
                // Without a solution nothing says how much worse it gets.
                (season, Limit::NoSolution, _) => {
                    self.request.kind == Kind::Load || *season == Season::Summer
                }
                _ => *by > without.get(of).copied().unwrap_or(0.0) + FURTHER,
            })
        };
        let found = in_parallel(&numbers, threads(self.options), |future| {
            if harm.load(Ordering::Relaxed) {
                return Ok(());
            }
            let draw = |street, study, steps| judge::draw(street, study, *future, steps);
            let worst = Steps::Worst(self.year);
            let both = [draw(self.street, self.study, worst), draw(with, asked, worst)];
            let mut steps: Vec<usize> = both.iter().flat_map(Drawn::steps).collect();
            steps.sort_unstable();
            steps.dedup();
            let these = Steps::These(self.year, &steps);
            let without = judge::beyond(self.street, self.study, &[draw(self.street, self.study, these)])?;
            if worse(&judge::beyond(with, asked, &[draw(with, asked, these)])?[0], &without[0]) {
                harm.store(true, Ordering::Relaxed);
            }
            Ok(())
        });
        found.into_iter().collect::<Result<(), gridflow::Error>>().map_err(|e| vec![refused(&e)])?;
        Ok(!harm.into_inner())
    }

    /// The most steps of [`STEP_KW`] that fit, when `most` do not.
    fn steps(&self, most: u32) -> Result<u32, Vec<Problem>> {
        let (mut low, mut high) = (0, most);
        while high - low > 1 {
            let middle = u32::midpoint(low, high);
            if self.fits(f64::from(middle) * STEP_KW)?.0 { low = middle } else { high = middle }
        }
        Ok(low)
    }

    /// Until when the street holds with `kw`, from the request's year on.
    fn until(&self, kw: f64) -> Result<Option<u16>, Vec<Problem>> {
        let (with, asked) = self.street.asking(self.study, self.request, kw)?;
        let (verdict, _) = crate::settle(&with, &asked, self.options).map_err(|p| vec![p])?;
        let holds = |y: &&crate::YearCount| f64::from(y.broken) <= asked.accept * f64::from(y.futures);
        Ok(verdict.years.iter().skip(self.year).take_while(holds).last().map(|y| y.year))
    }
}

/// Futures of the first [`FUTURES`] in which a street breaks a limit in one year.
fn count(street: &Street, study: &Study, year: usize, options: &RunOptions) -> Result<u32, Vec<Problem>> {
    let numbers: Vec<u32> = (1..=FUTURES).collect();
    let found = crate::judged(street, study, &numbers, Steps::Worst(year), options).map_err(|p| vec![p])?;
    Ok(found.iter().filter(|f| !f.broken.is_empty()).count() as u32)
}

/// Answers a request on the street as it is, without looking at fixes or a decision.
///
/// # Errors
/// A node that is no low-voltage node, or what `gridflow` refuses.
pub fn ask(
    street: &Street,
    study: &Study,
    request: &Request,
    options: &RunOptions,
) -> Result<Offer, Vec<Problem>> {
    answer(street, study, request, &[], &[], options)
}

/// Answers a request: whether it fits in its year, the most that does, how long a limit is broken
/// with it, and with which fixes it fits. `with` are the streets with a fix by its place among
/// `fixes`.
///
/// It fits if the street with it still holds in that year by the study's own accepted share. Where
/// the street does not hold without it, no load can be promised anything; a request that breaks no
/// limit further, such as a solar system where winter evenings are the trouble, still fits.
pub(crate) fn answer(
    street: &Street,
    study: &Study,
    request: &Request,
    with: &[(usize, Street)],
    fixes: &[Fixed],
    options: &RunOptions,
) -> Result<Offer, Vec<Problem>> {
    let decision = study.decision.as_ref();
    let decided = |index: usize| decision.is_some_and(|d| fixes[index].fix.name == d.fix);
    let there = with.iter().find(|(i, _)| decided(*i) && decision.is_some_and(|d| d.year <= request.year));
    let counted = there.map(|(index, _)| fixes[*index].fix.name.clone());
    let street = there.map_or(street, |(_, street)| street);
    let desk = Desk::new(street, study, request, request.year, options)?;
    let mut offer = Offer {
        request: request.clone(),
        fits: true,
        most_kw: None,
        broken: [desk.already; 2],
        examined: FUTURES,
        settled: true,
        until: None,
        minutes: None,
        futures: 0,
        counted,
        ways: None,
        said: Text::same(""),
    };
    let mut kw = request.kw.unwrap_or_default();
    if let Some(kw) = request.kw {
        (offer.fits, offer.broken[1]) = desk.fits(kw)?;
        if !offer.fits {
            offer.most_kw = Some(f64::from(desk.steps((kw / STEP_KW).ceil() as u32)?) * STEP_KW);
        }
    } else {
        // Doubled until it does not fit, then halved.
        let top = (MAX_KW / STEP_KW) as u32;
        let mut most = 16;
        while most < top && desk.fits(f64::from(most) * STEP_KW)?.0 {
            most = (most * 2).min(top);
        }
        kw = f64::from(desk.steps(most)?) * STEP_KW;
        (offer.fits, offer.most_kw) = (kw > 0.0, Some(kw));
        if offer.fits {
            offer.broken[1] = desk.fits(kw)?.1;
        }
    }
    if desk.accepted(desk.already) {
        let [low, high] = range(offer.broken[1], FUTURES, 0.025);
        offer.settled = request.kw.is_none() || !(low < study.accept && study.accept < high);
    }
    if offer.fits {
        offer.until = desk.until(kw)?;
    } else if let Some(kw) = request.kw {
        offer.futures = SAMPLE as u32;
        offer.minutes = Some(minutes(&desk, kw)?);
    }
    if !offer.fits && !with.is_empty() {
        let mut ways = Vec::new();
        // A request without a power asks how much fits, which has no yes with a fix.
        for (index, street) in with.iter().filter(|_| request.kw.is_some()) {
            let fixed = &fixes[*index];
            let service = decision.filter(|_| decided(*index)).map_or(0, |d| d.year);
            let Some(from) = study.years.iter().find(|y| **y >= service.max(request.year)) else { continue };
            if Desk::new(street, study, request, *from, options)?.fits(kw)?.0 {
                ways.push(Way {
                    fix: fixed.fix.name.clone(),
                    from: *from,
                    eur: fixed.price.as_ref().map(|price| price.eur),
                    decided: decided(*index),
                    bridge: fixed.is_bridge(),
                });
            }
        }
        order(&mut ways);
        offer.ways = request.kw.is_some().then_some(ways);
    }
    offer.said = said(&offer, study.accept);
    Ok(offer)
}

/// The decided fix first, bridges last, otherwise by cost, unknown costs after known ones.
fn order(ways: &mut [Way]) {
    let key = |w: &Way| (!w.decided, w.bridge, w.eur.is_none());
    ways.sort_by(|a, b| key(a).cmp(&key(b)).then(a.eur.unwrap_or(0.0).total_cmp(&b.eur.unwrap_or(0.0))));
}

/// Puts other names and costs of the fixes into an answer. `fix` gives both by the name before.
pub(crate) fn restate(
    offer: &mut Offer,
    accept: f64,
    fix: impl Fn(&str) -> Option<(String, Option<f64>)>,
) -> Option<()> {
    if let Some(name) = &mut offer.counted {
        *name = fix(name)?.0;
    }
    for way in offer.ways.iter_mut().flatten() {
        (way.fix, way.eur) = fix(&way.fix)?;
    }
    offer.ways.iter_mut().for_each(|ways| order(ways));
    offer.said = said(offer, accept);
    Some(())
}

/// The minutes a request adds: broken with it at full power and not without it, middle and most.
fn minutes(desk: &Desk<'_>, kw: f64) -> Result<[u32; 2], Vec<Problem>> {
    let (with, asked) = desk.street.asking(desk.study, desk.request, kw)?;
    let numbers: Vec<u32> = (1..=SAMPLE as u32).collect();
    let added = in_parallel(&numbers, threads(desk.options), |future| {
        let at = |street, study| judge::measure(street, study, *future, desk.year, Some(1));
        Ok(at(&with, &asked)?.minutes.saturating_sub(at(desk.street, desk.study)?.minutes))
    });
    let added: Result<Vec<u32>, gridflow::Error> = added.into_iter().collect();
    let mut added = added.map_err(|e| vec![refused(&e)])?;
    added.sort_unstable();
    Ok([added[(added.len() - 1) / 2], added[added.len() - 1]])
}

/// A number as each language writes it.
fn decimal(kw: f64) -> Text {
    let en = format!("{kw}");
    Text { de: en.replace('.', ","), en }
}

/// The answer in words, the same on the command line, in the report and on the desk.
fn said(offer: &Offer, accept: f64) -> Text {
    let Offer { request, broken: [already, with], examined, .. } = offer;
    let year = request.year;
    let mut parts: Vec<Text> = Vec::new();
    if let Some(name) = &offer.counted {
        let name = printable(name);
        parts.push(text!(
            "With {name}, decided and in service by then:",
            "Mit „{name}“, beschlossen und dann in Betrieb:"
        ));
    }
    let most = decimal(offer.most_kw.unwrap_or_default());
    parts.push(match (request.kw, offer.fits) {
        (Some(_), true) => Text::new("It fits.", "Sie passt."),
        (Some(_), false) if offer.most_kw > Some(0.0) => Text::new(
            format!("It does not fit; at most {} kW do.", most.en),
            format!("Sie passt nicht; höchstens {} kW passen.", most.de),
        ),
        (Some(_), false) => {
            Text::new("It does not fit, not even in part.", "Sie passt nicht, auch nicht zum Teil.")
        }
        (None, true) => {
            Text::new(format!("Up to {} kW fit.", most.en), format!("Bis zu {} kW passen.", most.de))
        }
        (None, false) => Text::new("Nothing fits.", "Nichts passt."),
    });
    let holds = f64::from(*already) <= accept * f64::from(*examined);
    parts.push(match holds {
        true => {
            let Text { en, de } = decimal((accept * 1000.0).round() / 10.0);
            text!(
                "In {year} a limit breaks in {with} of {examined} futures with it and in {already} without; {en} % are accepted.",
                "{year} reißt mit ihr in {with} von {examined} Zukünften eine Grenze, ohne sie in {already}; zugelassen sind {de} %."
            )
        }
        false if offer.fits => text!(
            "In {year} the street breaks a limit in {already} of {examined} futures without it already; it breaks none of them further.",
            "{year} reißt schon ohne sie in {already} von {examined} Zukünften eine Grenze; sie lässt keine davon weiter reißen."
        ),
        false => text!(
            "In {year} the street breaks a limit in {already} of {examined} futures without it already, more than is accepted.",
            "{year} reißt schon ohne sie in {already} von {examined} Zukünften eine Grenze, mehr als zugelassen."
        ),
    });
    if !offer.settled {
        parts.push(Text::new(
            "This is close: other draws could say otherwise.",
            "Das ist knapp: Andere Ziehungen könnten anders ausfallen.",
        ));
    }
    if let Some(until) = offer.until.filter(|_| holds) {
        parts.push(text!("The street then holds until {until}.", "Die Straße hält dann bis {until}."));
    }
    if request.kw.is_none() && offer.fits && holds && offer.most_kw > Some(0.0) {
        parts.push(Text::new(
            "That uses up the accepted share: nothing is left for others.",
            "Damit ist der zugelassene Anteil ausgeschöpft: Für andere bleibt nichts.",
        ));
    }
    if let Some([middle, longest]) = offer.minutes {
        let [middle, longest] = [middle, longest].map(|m| format!("{:.1}", f64::from(m) / 60.0));
        let futures = offer.futures;
        let text = text!(
            "At full power it adds {middle} h of the six days examined in which a limit breaks in the middle of {futures} futures, {longest} h at most: what a flexible connection would limit.",
            "Mit voller Leistung reißt an den sechs betrachteten Tagen in der mittleren von {futures} Zukünften {middle} h länger eine Grenze, höchstens {longest} h: So lange würde ein flexibler Netzanschluss begrenzen."
        );
        let comma = |t: String, n: &str| t.replace(&format!("{n} h"), &format!("{} h", n.replace('.', ",")));
        parts.push(Text { de: comma(comma(text.de, &middle), &longest), en: text.en });
    }
    if let Some(ways) = &offer.ways {
        parts.push(if ways.is_empty() {
            Text::new("With no fix of the study it fits.", "Mit keiner Maßnahme der Studie passt sie.")
        } else {
            let each: Vec<Text> = ways.iter().take(3).map(way).collect();
            let list = |of: fn(&Text) -> &str| each.iter().map(of).collect::<Vec<_>>().join("; ");
            Text::new(format!("It fits {}.", list(|t| &t.en)), format!("Sie passt {}.", list(|t| &t.de)))
        });
    }
    let list = |of: fn(&Text) -> &str| parts.iter().map(of).collect::<Vec<_>>().join(" ");
    Text::new(list(|t| &t.en), list(|t| &t.de))
}

/// A way to connect it, in a few words.
fn way(way: &Way) -> Text {
    let (name, from) = (printable(&way.fix), way.from);
    let eur = way.eur.map(crate::text::euros);
    let cost = eur.map_or(Text::new("cost unknown", "Kosten unbekannt"), |eur| {
        Text::new(format!("{eur} EUR"), format!("{} €", eur.replace(',', ".")))
    });
    let mut notes = vec![cost];
    if way.decided {
        notes.push(Text::new("decided", "beschlossen"));
    }
    if way.bridge {
        notes = vec![Text::new("a bridge only", "nur eine Brücke")];
    }
    let list = |of: fn(&Text) -> &str| notes.iter().map(of).collect::<Vec<_>>().join(", ");
    let (en, de) = (list(|t| &t.en), list(|t| &t.de));
    text!("from {from} with {name} ({en})", "ab {from} mit „{name}“ ({de})")
}
