//! What a fix builds and what that costs: quantities from the grid, rates from the study.

use crate::fix::{Cost, Fix};
use crate::problem::{Text, text};
use crate::study::{Study, month_problem, source_problems};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Rates for what fixes build.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prices {
    /// Euros per metre of second cable, laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cable_m: Option<f64>,
    /// Euros for a transformer, fitted, by its rated power in kVA.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub transformer: BTreeMap<String, f64>,
    /// Euros a regulated transformer costs more than another one of its size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regulated: Option<f64>,
    /// Euros for turning one house connection onto other phases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_turn: Option<f64>,
    /// Where the rates come from.
    pub source: String,
    /// When they were published or agreed, `YYYY-MM`.
    pub date: String,
}

/// How long before a part is in service the work on it has to begin, in months: planning, permits,
/// delivery and building together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeadTimes {
    /// A second cable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cable: Option<u16>,
    /// A transformer, regulated or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transformer: Option<u16>,
    /// House connections turned onto other phases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_turn: Option<u16>,
    /// Where the figures come from.
    pub source: String,
    /// When they were published or agreed, `YYYY-MM`.
    pub date: String,
}

/// Twenty years, in months.
const MOST_MONTHS: u16 = 240;

/// A figure without which something stays unknown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    /// Where it belongs, such as `prices.cable_m` or `lead_time.transformer`; `grid.` begins what
    /// the grid file lacks.
    pub entry: String,
    /// What is unknown and which figure is missing.
    #[serde(flatten)]
    pub text: Text,
}

impl Missing {
    pub(crate) fn new(entry: impl Into<String>, text: Text) -> Missing {
        Missing { entry: entry.into(), text }
    }
}

/// The month by which work has to begin to be in service from January of `year`.
pub(crate) fn start(year: u16, months: u16) -> String {
    let month = (u32::from(year) * 12).saturating_sub(months.into());
    format!("{:04}-{:02}", month / 12, month % 12 + 1)
}

/// What a fix builds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Work {
    /// Whether it lays a second cable.
    pub cable: bool,
    /// The nodes to which it leads, one for each feeder.
    pub cable_to: Vec<gridflow::Id>,
    /// How many metres, if the grid says how long its lines are.
    pub cable_m: Option<f64>,
    /// Rated power of a new transformer in kVA. A regulated one replaces the present one even if
    /// it is no larger.
    pub transformer_kva: Option<f64>,
    /// Whether the new transformer is regulated.
    pub regulated: bool,
    /// House connections turned onto other phases, once: the mean over the first futures, rounded
    /// up. `None` if the fix turns none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turned: Option<u32>,
}

/// What a fix costs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Price {
    /// Euros.
    pub eur: f64,
    /// The part for cable, if the cost can be divided.
    pub cable_eur: Option<f64>,
    /// The part for the transformer, if the cost can be divided.
    pub transformer_eur: Option<f64>,
    /// Whether the fix states this cost itself, in place of the rates.
    pub own: bool,
}

impl Work {
    /// Nothing at all.
    pub(crate) const NONE: Work = Work {
        cable: false,
        cable_to: Vec::new(),
        cable_m: None,
        transformer_kva: None,
        regulated: false,
        turned: None,
    };

    /// Whether anything is built. A limit under § 14a builds nothing.
    pub fn builds(&self) -> bool {
        self.cable || self.transformer_kva.is_some() || self.turned.is_some()
    }

    /// The longest lead time of what is built, in months. `None` if nothing is.
    pub(crate) fn months(&self, times: Option<&LeadTimes>) -> Result<Option<u16>, Missing> {
        if !self.builds() {
            return Ok(None);
        }
        let Some(times) = times else {
            return Err(Missing::new(
                "lead_time",
                Text::new(
                    "start unknown: the study states no lead times",
                    "Beginn unbekannt: Die Studie nennt keine Vorlaufzeiten",
                ),
            ));
        };
        let parts = [
            (self.cable, times.cable, "cable", "a cable", "ein Kabel"),
            (
                self.transformer_kva.is_some(),
                times.transformer,
                "transformer",
                "a transformer",
                "einen Trafo",
            ),
            (
                self.turned.is_some(),
                times.phase_turn,
                "phase_turn",
                "turning house connections",
                "das Drehen von Hausanschlüssen",
            ),
        ];
        let mut most = None;
        for (_, months, field, en, de) in parts.into_iter().filter(|(built, ..)| *built) {
            let Some(months) = months else {
                return Err(Missing::new(
                    format!("lead_time.{field}"),
                    text!(
                        "start unknown: lead_time.{field} is missing, the months for {en}",
                        "Beginn unbekannt: In lead_time fehlt {field}, die Monate für {de}"
                    ),
                ));
            };
            most = most.max(Some(months));
        }
        Ok(most)
    }

    /// What this costs by the rates, or which figure is missing.
    fn by(&self, rates: &Prices) -> Result<Price, Missing> {
        let missing = |entry: &str, field: &str, en: &str, de: &str| {
            Err(Missing::new(
                format!("prices.{entry}"),
                text!(
                    "cost unknown: prices.{field} is missing, {en}",
                    "Kosten unbekannt: In prices fehlt {field}, {de}"
                ),
            ))
        };
        let cable_eur = match (self.cable, self.cable_m, rates.cable_m) {
            (false, ..) => None,
            (_, None, _) => {
                return Err(Missing::new(
                    LENGTH,
                    Text::new(
                        "cost unknown: the grid does not say how long the cable is",
                        "Kosten unbekannt: Das Netz nennt die Länge des Kabels nicht",
                    ),
                ));
            }
            (.., None) => {
                return missing(
                    "cable_m",
                    "cable_m",
                    "the rate per metre of cable",
                    "der Satz je Meter Kabel",
                );
            }
            (_, Some(metres), Some(rate)) => Some((metres * rate).round()),
        };
        let transformer_eur = match self.transformer_kva {
            None => None,
            Some(kva) => {
                let of = |(size, _): &(&String, &f64)| {
                    size.parse::<f64>().is_ok_and(|size| (size - kva).abs() < 1e-6)
                };
                let Some((_, rate)) = rates.transformer.iter().find(of) else {
                    let [en, de] = [format!("the rate for {kva} kVA"), format!("der Satz für {kva} kVA")];
                    return missing(&format!("transformer.{kva}"), "transformer", &en, &de);
                };
                match (self.regulated, rates.regulated) {
                    (false, _) => Some(rate.round()),
                    (true, Some(more)) => Some((rate + more).round()),
                    (true, None) => {
                        return missing(
                            "regulated",
                            "regulated",
                            "what a regulated transformer costs more",
                            "der Aufschlag für einen regelbaren Trafo",
                        );
                    }
                }
            }
        };
        let turn_eur = match (self.turned, rates.phase_turn) {
            (None, _) => 0.0,
            (Some(_), None) => {
                return missing(
                    "phase_turn",
                    "phase_turn",
                    "the rate for turning a house connection",
                    "der Satz für das Drehen eines Hausanschlusses",
                );
            }
            (Some(count), Some(rate)) => (f64::from(count) * rate).round(),
        };
        let eur = cable_eur.unwrap_or(0.0) + transformer_eur.unwrap_or(0.0) + turn_eur;
        Ok(Price { eur, cable_eur, transformer_eur, own: false })
    }
}

/// The entry of a cable whose length the grid does not give.
pub(crate) const LENGTH: &str = "grid.length";

/// What a fix costs: what it states itself, or quantities times rates; otherwise the figure that
/// is missing.
pub(crate) fn price(fix: &Fix, work: &Work, study: &Study) -> (Option<Price>, Option<Missing>) {
    if let Some(Cost { eur, .. }) = fix.cost {
        // One sum is divided only if all of it is for one thing.
        let only = |this: bool, other: bool| (this && !other).then_some(eur);
        let (new, turns) = (work.transformer_kva.is_some(), work.turned.is_some());
        let price = Price {
            eur,
            cable_eur: only(work.cable, new || turns),
            transformer_eur: only(new, work.cable || turns),
            own: true,
        };
        return (Some(price), None);
    }
    if !work.builds() {
        return (None, None);
    }
    let Some(rates) = &study.prices else {
        let text = Text::new(
            "cost unknown: the study states no prices",
            "Kosten unbekannt: Die Studie nennt keine Preise",
        );
        return (None, Some(Missing::new("prices", text)));
    };
    match work.by(rates) {
        Ok(price) => (Some(price), None),
        Err(missing) => (None, Some(missing)),
    }
}

/// Everything wrong with the lead times.
pub(crate) fn lead_time_problems(times: &LeadTimes, wrong: &mut impl FnMut(&str, Text)) {
    let LeadTimes { cable, transformer, phase_turn, source, date } = times;
    let parts = [
        ("lead_time.cable", cable),
        ("lead_time.transformer", transformer),
        ("lead_time.phase_turn", phase_turn),
    ];
    for (field, months) in parts {
        if months.is_some_and(|months| months > MOST_MONTHS) {
            wrong(
                field,
                text!(
                    "give whole months, up to {MOST_MONTHS}",
                    "Gib ganze Monate an, höchstens {MOST_MONTHS}."
                ),
            );
        }
    }
    if parts.iter().all(|(_, months)| months.is_none()) {
        wrong(
            "lead_time",
            Text::new(
                "states no lead time; give cable, transformer or phase_turn in months",
                "Nennt keine Vorlaufzeit. Gib cable, transformer oder phase_turn in Monaten an.",
            ),
        );
    }
    source_problems("lead_time", source, date, wrong);
}

/// Everything wrong with the rates.
pub(crate) fn problems(prices: &Prices, wrong: &mut impl FnMut(&str, Text)) {
    let Prices { cable_m, transformer, regulated, phase_turn, source, date } = prices;
    let amount = |eur: f64| (0.0..1e7).contains(&eur);
    let euros = || Text::new("give an amount in euros", "Gib einen Betrag in Euro an.");
    for (field, rate) in
        [("prices.cable_m", cable_m), ("prices.regulated", regulated), ("prices.phase_turn", phase_turn)]
    {
        if rate.is_some_and(|eur| !amount(eur)) {
            wrong(field, euros());
        }
    }
    for (size, eur) in transformer {
        if !size.parse::<f64>().is_ok_and(|kva| kva > 0.0 && kva < 1e5) {
            let size = crate::problem::printable(size);
            wrong(
                "prices.transformer",
                text!(
                    "\"{size}\" is no size in kVA; write {{ 400 = 30000 }}",
                    "„{size}“ ist keine Größe in kVA. Schreib {{ 400 = 30000 }}."
                ),
            );
        }
        if !amount(*eur) {
            wrong("prices.transformer", euros());
        }
    }
    if cable_m.is_none() && transformer.is_empty() && regulated.is_none() && phase_turn.is_none() {
        wrong(
            "prices",
            Text::new(
                "states no rate; give cable_m, transformer, regulated or phase_turn",
                "Nennt keinen Satz. Gib cable_m, transformer, regulated oder phase_turn an.",
            ),
        );
    }
    source_problems("prices", source, date, wrong);
}

/// What a planner decided for a street.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// The name of one of the study's fixes.
    pub fix: String,
    /// The year from which it is in service.
    pub year: u16,
    /// Why this one.
    pub reason: String,
    /// Who decided: a person or a team.
    pub by: String,
    /// When, `YYYY-MM`.
    pub date: String,
}

/// Everything wrong with a decision.
pub(crate) fn decision_problems(decision: &Decision, fixes: &[Fix], wrong: &mut impl FnMut(&str, Text)) {
    if !fixes.iter().any(|fix| fix.name == decision.fix) {
        wrong(
            "decision.fix",
            Text::new(
                "the study has no fix of this name; decide for one it states, or withdraw the decision",
                "Die Studie hat keine Maßnahme dieses Namens. Entscheide dich für eine, die sie nennt, oder nimm die Entscheidung zurück.",
            ),
        );
    }
    if !(2000..=2100).contains(&decision.year) {
        wrong(
            "decision.year",
            Text::new(
                "give the year from which it is in service, such as 2029",
                "Gib das Jahr an, ab dem sie in Betrieb ist, etwa 2029.",
            ),
        );
    }
    for (field, value, most) in
        [("decision.reason", &decision.reason, 300), ("decision.by", &decision.by, 60)]
    {
        if value.trim().is_empty() || value.chars().count() > most || value.chars().any(char::is_control) {
            wrong(
                field,
                text!(
                    "write up to {most} characters of plain text on one line",
                    "Schreib höchstens {most} Zeichen einfachen Text in einer Zeile."
                ),
            );
        }
    }
    if let Some(problem) = month_problem(&decision.date) {
        wrong("decision.date", problem);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rates() -> Prices {
        let transformer = [("400".to_owned(), 30_000.0)].into();
        let (source, date) = ("test".into(), "2026-12".into());
        Prices {
            cable_m: Some(150.0),
            transformer,
            regulated: Some(7_500.0),
            phase_turn: Some(400.0),
            source,
            date,
        }
    }

    #[test]
    fn a_cost_is_the_sum_of_its_parts_or_names_what_is_missing() {
        let all = Work {
            cable: true,
            cable_to: vec![116],
            cable_m: Some(320.4),
            transformer_kva: Some(400.0),
            regulated: true,
            turned: None,
        };
        let price = all.by(&rates()).unwrap();
        assert_eq!((price.cable_eur, price.transformer_eur), (Some(48_060.0), Some(37_500.0)));
        assert_eq!(price.eur, 85_560.0);

        let missing = |work: Work, rates: Prices| work.by(&rates).unwrap_err();
        let said = missing(Work { cable_m: None, ..all.clone() }, rates());
        assert!(said.text.en.contains("how long") && said.text.de.contains("Länge"));
        assert!(
            missing(Work { transformer_kva: Some(630.0), ..all.clone() }, rates())
                .text
                .de
                .contains("für 630 kVA")
        );
        assert!(missing(all.clone(), Prices { cable_m: None, ..rates() }).text.en.contains("prices.cable_m"));
        assert!(
            missing(all.clone(), Prices { regulated: None, ..rates() }).text.en.contains("prices.regulated")
        );

        let turns = Work { turned: Some(7), ..Work::NONE };
        assert!(turns.builds());
        assert_eq!(turns.by(&rates()).unwrap().eur, 2_800.0);
        let said = missing(turns, Prices { phase_turn: None, ..rates() });
        assert!(said.text.en.contains("prices.phase_turn") && said.text.de.contains("Hausanschluss"));
        let both = Work { turned: Some(2), ..all };
        assert_eq!(both.by(&rates()).unwrap().eur, 85_560.0 + 800.0);
    }
}
