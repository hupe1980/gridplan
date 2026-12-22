//! A connection request: does it fit, and if not, how much does and how often a limit would act.
//!
//! Before refusing a connection where only part of the capacity is free, an operator offers a
//! flexible connection agreement that states the size of the limit and the periods in which it
//! applies (§ 17 Abs. 2 S. 2 and Abs. 2b EnWG as amended by BT-Drs. 21/9679, in force 2027-01-01).

use crate::home::{Assumption, Words};
use crate::judge::Limit;
use crate::problem::{Problem, Text, printable, text};
use crate::street::Street;
use crate::study::Study;
use crate::verdict::LOOKS;
use crate::{RunOptions, SAMPLE};
use gridflow::model::Load;
use gridflow::units::{Vars, Watts};
use gridflow::{Id, Terminal};
use serde::{Deserialize, Serialize};

/// Most requests in a study.
pub const MAX_REQUESTS: usize = 8;
/// Most power of a request in kW.
const MAX_KW: f64 = 10_000.0;
/// The step the most that fits is rounded down to, in kW.
const STEP_KW: f64 = 0.5;
/// Halvings of the search for the most that fits.
const HALVINGS: usize = 8;

/// Something somebody asks to connect.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// What the planner calls it.
    pub name: String,
    /// The node it connects to.
    pub node: Id,
    /// Its power in kW: drawn, or fed in at its peak.
    pub kw: f64,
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
    /// Whether, at full power, it breaks a limit in none of the futures examined that the future
    /// does not break without it.
    pub fits: bool,
    /// Futures that break a limit in that year without it already; such a limit is not blamed on it.
    pub already: u32,
    /// Futures it is judged on.
    pub examined: u32,
    /// The most that fits, rounded down to 0.5 kW; `None` if all of it fits.
    pub most_kw: Option<f64>,
    /// Minutes of the six days examined that it adds in which a limit is broken, at full power: middle
    /// and longest over the futures of the lowest numbers. `None` if it fits.
    pub minutes: Option<[u32; 2]>,
    /// Futures the minutes come from.
    pub futures: u32,
}

/// What every answer to a request assumes.
pub const ASSUMED: Assumption = Assumption {
    text: Words {
        en: "A connection request is answered alone, on the street as it is, in its year: a load draws its power at every step, solar feeds in on the clear day like the systems of the grid file. It fits if in none of the first 200 futures it breaks a limit that future does not break without it; a limit a future breaks already is not blamed on it. The minutes it adds count on the five cold days and the clear day examined, not on a year.",
        de: "Eine Anschlussanfrage wird allein beantwortet, an der Straße, wie sie ist, in ihrem Jahr: Eine Last zieht ihre Leistung zu jeder Zeit, eine Solaranlage speist am klaren Tag ein wie die Anlagen der Netzdatei. Sie passt, wenn sie in keiner der ersten 200 Zukünfte eine Grenze reißen lässt, die diese Zukunft ohne sie hält; eine Grenze, die eine Zukunft schon reißt, wird ihr nicht angelastet. Die Minuten, die sie hinzufügt, zählen an den fünf kalten Tagen und dem klaren Tag, nicht über ein Jahr.",
    },
    source: Words {
        en: "flexible connection before refusal: § 17 (2) S. 2 and (2b) EnWG, BT-Drs. 21/9679",
        de: "flexibler Netzanschluss vor einer Ablehnung: § 17 Abs. 2 S. 2 und Abs. 2b EnWG, BT-Drs. 21/9679",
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
        if !(request.kw > 0.0 && request.kw <= MAX_KW) {
            wrong(
                place(),
                Text::new(
                    "kw is the power in kW, above 0 and up to 10000",
                    "kw ist die Leistung in kW, über 0 und höchstens 10000.",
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
    /// The street with a request of `kw` at its node, and the study that judges it: the years up
    /// to the request's. A load is a fixed load of the grid file, solar a solar system of it.
    pub(crate) fn asking(
        &self,
        study: &Study,
        request: &Request,
        kw: f64,
    ) -> Result<(Street, Study), Vec<Problem>> {
        let name = printable(&request.name);
        let place = || text!("request \"{name}\"", "Anfrage „{name}“");
        if !self.judged.contains(&request.node) {
            return Err(vec![Problem::new(
                place(),
                Text::new(
                    "node is no low-voltage node of the grid",
                    "node ist kein Niederspannungsknoten des Netzes.",
                ),
            )]);
        }
        let mut model = self.model.clone();
        let id = crate::fix::highest_id(&model).saturating_add(1);
        let element = Load::new(id, request.node, Watts(kw * 1e3), Vars(0.0)).on(&[
            Terminal::A,
            Terminal::B,
            Terminal::C,
        ]);
        let mut asked = Study { request: Vec::new(), fix: Vec::new(), decision: None, ..study.clone() };
        asked.years.retain(|year| *year <= request.year);
        match request.kind {
            Kind::Load => {
                model.loads.push(element);
                asked.homes.fixed.push(id);
            }
            Kind::Solar => model.generators.push(element),
        }
        let street = Street::read(model, &asked)?;
        Ok((Street { filled: self.filled.clone(), ..street }, asked))
    }
}

/// Answers a request: whether it fits in its year at full power, the most that does, and how long
/// a limit is broken with it.
///
/// A request is judged against the street without it, future by future: the futures are drawn
/// from their seeds, so future `k` is the same with and without it. It fits if in none of the first
/// [`LOOKS`]`[1]` futures it breaks a limit that future does not break already. A future that breaks
/// a limit without it is not blamed on it for that limit, so a solar system is not refused for a
/// winter evening's low voltage, and the answer never contradicts the street's own verdict.
///
/// # Errors
/// A node that is no low-voltage node, or what `gridflow` refuses.
pub fn ask(
    street: &Street,
    study: &Study,
    request: &Request,
    options: &RunOptions,
) -> Result<Offer, Vec<Problem>> {
    let numbers = 1..=LOOKS[1];
    let broken = |kw: f64| -> Result<Vec<Vec<Limit>>, Vec<Problem>> {
        let (with, asked) = street.asking(study, request, kw)?;
        let mut found = crate::futures(&with, &asked, numbers.clone(), options).map_err(|p| vec![p])?;
        found.retain(|finding| finding.year == request.year);
        found.sort_by_key(|finding| finding.future);
        Ok(found.into_iter().map(|finding| finding.broken).collect())
    };
    let without = broken(0.0)?;
    let holds = |kw: f64| -> Result<bool, Vec<Problem>> {
        let with = broken(kw)?;
        Ok(with.iter().zip(&without).all(|(with, without)| with.iter().all(|limit| without.contains(limit))))
    };
    let mut offer = Offer {
        request: request.clone(),
        fits: false,
        already: without.iter().filter(|limits| !limits.is_empty()).count() as u32,
        examined: without.len() as u32,
        most_kw: None,
        minutes: None,
        futures: 0,
    };
    if holds(request.kw)? {
        offer.fits = true;
        return Ok(offer);
    }
    let (mut low, mut high) = (0.0, request.kw);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(low, high);
        if holds(middle)? { low = middle } else { high = middle }
    }
    offer.most_kw = Some((low / STEP_KW).floor() * STEP_KW);
    // The minutes it adds: broken with it at full power and not without it.
    let (with, asked) = street.asking(study, request, request.kw)?;
    let (alone, _) = street.asking(study, request, 0.0)?;
    let mut minutes = Vec::with_capacity(SAMPLE);
    for future in 1..=SAMPLE as u32 {
        let at = |street: &Street| {
            crate::measure(street, &asked, future, request.year, options).map_err(|p| vec![p])
        };
        if let (Some(with), Some(without)) = (at(&with)?, at(&alone)?) {
            minutes.push(with.minutes.saturating_sub(without.minutes));
        }
    }
    minutes.sort_unstable();
    if let (Some(middle), Some(most)) = (minutes.get(minutes.len().saturating_sub(1) / 2), minutes.last()) {
        offer.minutes = Some([*middle, *most]);
    }
    offer.futures = minutes.len() as u32;
    Ok(offer)
}
