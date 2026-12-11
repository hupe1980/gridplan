//! Figures in a grid that are possible but implausible: a wrong unit, a slip, a default of the
//! program it was exported from. Nothing is corrected; the planner looks.

use crate::connect::{Connection, have, large_loads};
use crate::problem::Text;
use crate::study::{Device, Study};
use gridflow::{Id, Model};
use serde::Serialize;
use std::collections::BTreeSet;

/// Something to look at before trusting an answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Hint {
    /// The elements it is about.
    pub elements: Vec<Id>,
    /// What was found and what is usual.
    pub text: Text,
}

// Usual figures, wide on purpose: what lies outside is more often a slip than a street.
/// 0.5 ohm are 2.4 km of 150 mm² aluminium (0.206 ohm/km, IEC 60228).
const MOST_OHM: f64 = 0.5;
const RATED_A: [f64; 2] = [30.0, 1_000.0];
const TRANSFORMER_KVA: [f64; 2] = [30.0, 2_500.0];
const SHORT_CIRCUIT: [f64; 2] = [0.03, 0.08];
const UNLOADED: [f64; 2] = [0.95, 1.07];
/// More than this share of one-phase homes on the same phase, of at least this many.
const CROWDED: (f64, usize) = (0.7, 6);

/// What to look at. `unloaded` is the lowest and highest voltage without any load.
pub(crate) fn hints(
    model: &Model,
    judged: &BTreeSet<Id>,
    unloaded: [f64; 2],
    connections: &[Connection],
    study: &Study,
) -> Vec<Hint> {
    let mut found = Vec::new();
    let mut hint = |elements: Vec<Id>, en: String, de: String| {
        if !elements.is_empty() {
            found.push(Hint { elements, text: Text { en, de } });
        }
    };
    let outside = |value: f64, [from, to]: [f64; 2]| !(from..=to).contains(&value);
    let cables = || model.lines.iter().filter(|l| judged.contains(&l.from));
    let which = |odd: &dyn Fn(&gridflow::model::SequenceParameters) -> bool| -> Vec<Id> {
        cables().filter(|l| l.sequence.as_ref().is_some_and(odd)).map(|l| l.id).collect()
    };
    hint(
        which(&|s| s.r1.0 > MOST_OHM),
        format!("A cable has more than {MOST_OHM} ohm, as much as 2.4 km of 150 mm² aluminium. Is it in milliohm, or per km?"),
        "Ein Kabel hat mehr als 0,5 Ohm, so viel wie 2,4 km mit 150 mm² Aluminium. Sind es Milliohm oder Ohm je km?".into(),
    );
    hint(
        which(&|s| s.x1.0 > 2.0 * s.r1.0),
        "A cable has more than twice as much reactance as resistance; in low voltage it is usually less than half. Are r and x swapped?".into(),
        "Ein Kabel hat mehr als doppelt so viel Reaktanz wie Widerstand; in der Niederspannung ist es meist weniger als die Hälfte. Sind r und x vertauscht?".into(),
    );
    hint(
        which(&|s| s.r0.is_some_and(|r0| r0.0 < 1.5 * s.r1.0)),
        "The zero-sequence resistance of a cable is hardly above the positive-sequence one; with a neutral of the same size it is about four times as high. One-phase loads look harmless then.".into(),
        "Der Nullwiderstand eines Kabels liegt kaum über dem Mitwiderstand; mit gleich starkem Neutralleiter ist er etwa viermal so hoch. Einphasige Lasten wirken dann harmlos.".into(),
    );
    hint(
        cables().filter(|l| l.i_rated.is_some_and(|i| outside(i.0, RATED_A))).map(|l| l.id).collect(),
        "A cable is rated below 30 A or above 1,000 A; cables in a street have 100 to 400 A.".into(),
        "Ein Kabel ist mit weniger als 30 A oder mehr als 1.000 A bemessen; üblich sind in einer Straße 100 bis 400 A.".into(),
    );
    let transformers = |odd: &dyn Fn(&gridflow::model::Transformer) -> bool| -> Vec<Id> {
        model.transformers.iter().filter(|t| odd(t)).map(|t| t.id).collect()
    };
    hint(
        transformers(&|t| outside(t.sn.0 / 1e3, TRANSFORMER_KVA)),
        "A transformer is smaller than 30 kVA or larger than 2,500 kVA; substations in a street have 100 to 1,000 kVA.".into(),
        "Ein Trafo ist kleiner als 30 kVA oder größer als 2.500 kVA; üblich sind in Ortsnetzstationen 100 bis 1.000 kVA.".into(),
    );
    hint(
        transformers(&|t| outside(t.uk, SHORT_CIRCUIT)),
        "A transformer has a relative short-circuit voltage below 3 % or above 8 %; 4 and 6 % are usual."
            .into(),
        "Ein Trafo hat eine relative Kurzschlussspannung unter 3 % oder über 8 %; üblich sind 4 und 6 %."
            .into(),
    );
    if unloaded.iter().any(|u| outside(*u, UNLOADED)) {
        let [low, high] = unloaded.map(|u| format!("{:.1}", u * 100.0));
        hint(
            model.sources.iter().filter(|s| s.status).map(|s| s.node).collect(),
            format!(
                "Without any load the voltage is {low} to {high} % of the rated one; 100 to 105 % are usual. Look at the source voltage, the ratio and the tap."
            ),
            format!(
                "Ganz ohne Last liegt die Spannung bei {} bis {} % der Nennspannung; üblich sind 100 bis 105 %. Sieh dir Einspeisespannung, Übersetzung und Stufe an.",
                low.replace('.', ","),
                high.replace('.', ",")
            ),
        );
    }
    about_homes(model, connections, study, &mut hint);
    found
}

/// What to look at in the homes: their size, their devices and their phases.
fn about_homes(
    model: &Model,
    connections: &[Connection],
    study: &Study,
    hint: &mut impl FnMut(Vec<Id>, String, String),
) {
    let homes = || connections.iter().filter(|c| c.homes > 0);
    let one_phase: Vec<(Id, usize)> =
        homes().filter(|c| c.phases.len() == 1).map(|c| (c.load, c.phases[0])).collect();
    hint(
        large_loads(model, connections, study),
        "A load has more than three times the power usual in this grid and counts as one home. Is it a house with several flats (homes.count), or a shop or farm (homes.fixed)?".into(),
        "Eine Last hat mehr als das Dreifache der in diesem Netz üblichen Leistung und zählt als ein Haushalt. Ist es ein Haus mit mehreren Wohnungen (homes.count) oder ein Betrieb (homes.fixed)?".into(),
    );
    let all: u32 = connections.iter().map(|c| c.homes).sum();
    for device in Device::ALL {
        let have = have(connections, device);
        let year = study.years.first().copied().unwrap_or_default();
        let stated = study.share(device, year);
        if f64::from(have) > stated * f64::from(all) + 0.5 {
            let with =
                |c: &&Connection| c.known[device as usize] > 0 || (device == Device::Solar && c.roofed > 0);
            let [en, de] = match device {
                Device::HeatPump => ["a heat pump", "eine Wärmepumpe"],
                Device::Car => ["a car", "ein E-Auto"],
                Device::Solar => ["a solar system", "eine Solaranlage"],
            };
            let percent = format!("{:.0}", stated * 100.0);
            hint(
                homes().filter(with).map(|c| c.load).collect(),
                format!(
                    "{have} of {all} homes have {en} today, but the study states {percent} % for {year}. The known ones stay; is the growth too low?"
                ),
                format!(
                    "{have} von {all} Haushalten haben heute {de}, die Studie nennt für {year} aber {percent} %. Die bekannten bleiben; ist der Zuwachs zu niedrig?"
                ),
            );
        }
    }
    for phase in 0..3 {
        let here: Vec<Id> = one_phase.iter().filter(|(_, p)| *p == phase).map(|(id, _)| *id).collect();
        if one_phase.len() >= CROWDED.1 && here.len() as f64 > CROWDED.0 * one_phase.len() as f64 {
            let [en, de] = [["a", "b", "c"][phase], ["L1", "L2", "L3"][phase]];
            hint(
                here.clone(),
                format!(
                    "{} of {} one-phase homes are on phase {en}. Is that known, or a default of the export?",
                    here.len(),
                    one_phase.len()
                ),
                format!(
                    "{} von {} einphasig angeschlossenen Haushalten hängen an {de}. Ist das bekannt oder eine Vorgabe des Exports?",
                    here.len(),
                    one_phase.len()
                ),
            );
        }
    }
}
