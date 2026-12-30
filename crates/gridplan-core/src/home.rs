//! One home: when its devices arrive, how large they are, and its power over the examined days.

use crate::draw::Draw;
use crate::study::{Device, Study};
use serde::Serialize;

/// Minutes one time step lasts; EN 50160 assesses 10-minute means.
pub const STEP_MINUTES: usize = 10;
/// Time steps in a day.
pub const DAY: usize = 24 * 60 / STEP_MINUTES;
/// Cold working days examined.
pub const COLD_DAYS: usize = 5;
/// Time steps examined: the cold working days, then one sunny day.
pub const STEPS: usize = (COLD_DAYS + 1) * DAY;

/// Probability of a car coming home in each hour of a working day, in percent.
const ARRIVAL: [f64; 24] = [
    0.7, 0.7, 0.7, 0.7, 0.7, 0.7, 0.7, 0.7, 2.5, 2.5, 5.7, 5.7, 5.7, 8.0, 8.0, 8.0, 11.0, 11.0, 11.0, 4.7,
    4.7, 4.7, 0.7, 0.7,
];
/// Kilometres driven on a working day, and their probability in percent.
const DISTANCE_KM: [f64; 9] = [0.0, 5.0, 10.0, 20.0, 30.0, 50.0, 100.0, 200.0, 300.0];
const DISTANCE: [f64; 9] = [34.5, 5.5, 9.0, 12.0, 9.0, 12.0, 10.5, 5.5, 1.5];
const CAR_KWH_PER_KM: f64 = 0.24;
const CAR_KW: f64 = 11.0;
/// A car that charges on one phase: 16 A.
const CAR_ONE_PHASE_KW: f64 = 3.7;
const CAR_ONE_PHASE: f64 = 0.25;

/// Household use above standby over a winter working day, relative to 18:00: the mean of 34
/// measured houses (`WPuQ`: Schlemminger et al., Scientific Data 9:56, 2022; `just homes`).
const USE: [f64; 24] = [
    0.15, 0.09, 0.07, 0.09, 0.13, 0.27, 0.40, 0.37, 0.39, 0.44, 0.50, 0.54, 0.58, 0.64, 0.55, 0.56, 0.68,
    0.93, 1.00, 0.92, 0.79, 0.62, 0.45, 0.29,
];
// Chosen so that groups of 1 to 30 homes peak like measured ones; see the tests.
const STANDBY_KW: [f64; 2] = [0.08, 0.22];
const EVENING_KW: [f64; 2] = [0.05, 0.25];
const APPLIANCE_KW: [f64; 2] = [2.0, 4.6];
const APPLIANCE: f64 = 0.09;
/// tan φ of households and heat pumps: cos φ 0.97, inductive.
pub(crate) const TAN_PHI: f64 = 0.25;

const HEAT_PUMP_KW: [f64; 2] = [2.0, 4.0];
const HEAT_PUMP_RUNS: [f64; 2] = [0.7, 1.0];
/// The share of small heat pumps on one phase; the others use three.
const HEAT_PUMP_ONE_PHASE: f64 = 0.5;
/// The heating element of a heat pump, on three phases, and the share of half hours it runs.
const ELEMENT_KW: [f64; 2] = [3.0, 6.0];
const ELEMENT_RUNS: [f64; 2] = [0.0, 0.05];
/// Steps the element stays on.
const ELEMENT_STEPS: usize = 30 / STEP_MINUTES;
/// Larger devices connect to three phases (VDE-AR-N 4100 and 4105: 4.6 kVA unbalance).
const ONE_PHASE_UP_TO_KW: f64 = 4.6;
const SOLAR_KW: [f64; 2] = [5.0, 12.0];
const SOLAR_PEAK: f64 = 0.85;
/// Half the length of a summer day in hours, around solar noon at 13:00.
const SOLAR_HALF_DAY_H: f64 = 8.0;

/// The power § 14a EnWG guarantees a controllable device (BK6-22-300, Anlage 1, Ziffer 4.5.1).
/// A heat pump counts with its heating element; above 11 kW it gets this share instead.
const GUARANTEED_KW: f64 = 4.2;
const GUARANTEED_SHARE_ABOVE_KW: f64 = 11.0;
const GUARANTEED_SHARE: f64 = 0.4;

/// A text of the model in both languages gridplan speaks: English for programs and the command
/// line, German for the report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Words {
    /// English.
    pub en: &'static str,
    /// German.
    pub de: &'static str,
}

/// An assumption of the model, with where it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Assumption {
    /// What is assumed.
    pub text: Words,
    /// Where it comes from.
    pub source: Words,
}

const FNN: Words = Words {
    en: "VDE FNN/BDEW, Ermittlung von Gleichzeitigkeitsfaktoren für Ladevorgänge an privaten Ladepunkten",
    de: "VDE FNN/BDEW, Ermittlung von Gleichzeitigkeitsfaktoren für Ladevorgänge an privaten Ladepunkten",
};
const WPUQ: Words = Words {
    en: "compared with 34 measured houses in Lower Saxony, 2018 to 2020 (WPuQ: Schlemminger et al., Scientific Data 9:56, 2022)",
    de: "verglichen mit 34 gemessenen Häusern in Niedersachsen, 2018 bis 2020 (WPuQ: Schlemminger u. a., Scientific Data 9:56, 2022)",
};
pub(crate) const OWN: Words = Words { en: "gridplan's own assumption", de: "eigene Annahme von gridplan" };

/// Everything the model assumes beyond the study file.
pub const ASSUMPTIONS: &[Assumption] = &[
    Assumption {
        text: Words {
            en: "Five cold working days and one clear summer day are examined, as 10-minute means. A year may hold worse ones.",
            de: "Betrachtet werden fünf kalte Werktage und ein klarer Sommertag in 10-Minuten-Mittelwerten. Ein Jahr kann schlimmere Tage haben.",
        },
        source: Words {
            en: "10 minutes: EN 50160 and Storch et al., EnInnov 2026; the choice of days: gridplan's own",
            de: "10 Minuten: EN 50160 und Storch et al., EnInnov 2026; Wahl der Tage: eigene Annahme von gridplan",
        },
    },
    Assumption {
        text: Words {
            en: "One 10-minute mean outside the voltage band or above the loading allowed breaks a limit: the rating, unless the study states higher limits for cyclic loading. EN 50160 allows exceptions, so this errs on the safe side.",
            de: "Ein einziger 10-Minuten-Mittelwert außerhalb des Spannungsbands oder über der zulässigen Auslastung reißt eine Grenze: der Bemessung, wenn die Studie keine höheren Grenzen für zyklische Belastung nennt. EN 50160 lässt Ausnahmen zu: Die Rechnung liegt auf der sicheren Seite.",
        },
        source: OWN,
    },
    Assumption {
        text: Words {
            en: "A car charges from the moment it comes home, with 11 kW, one in four with 3.7 kW on one phase; 24 kWh per 100 km, 38 km on an average working day.",
            de: "Ein E-Auto lädt, sobald es heimkommt, mit 11 kW, jedes vierte mit 3,7 kW auf einer Phase; 24 kWh je 100 km, 38 km an einem mittleren Werktag.",
        },
        source: FNN,
    },
    Assumption {
        text: Words {
            en: "A household uses 0.08 to 0.22 kW at all times, 0.05 to 0.25 kW more in the evening, and now and then an appliance of 2 to 4.6 kW on one phase: about 0.6 kW on an average evening. Homes that heat water or cook for many need more.",
            de: "Ein Haushalt braucht ständig 0,08 bis 0,22 kW, abends 0,05 bis 0,25 kW mehr und ab und zu ein Gerät mit 2 bis 4,6 kW auf einer Phase: an einem mittleren Abend etwa 0,6 kW. Wer Wasser elektrisch erwärmt oder für viele kocht, braucht mehr.",
        },
        source: WPUQ,
    },
    Assumption {
        text: Words {
            en: "A heat pump draws 2 to 4 kW unless the study says otherwise and runs 70 to 100 % of a cold day; none runs in summer. Up to 4.6 kW every second one uses one phase. Its heating element of 3 to 6 kW on three phases runs up to 5 % of the time. The measured ones use water of 10 to 12 °C; one that uses outside air draws more for the same heat.",
            de: "Eine Wärmepumpe zieht 2 bis 4 kW, wenn die Studie nichts anderes sagt, und läuft 70 bis 100 % eines kalten Tages; im Sommer läuft keine. Bis 4,6 kW hängt jede zweite an einer Phase. Ihr Heizstab mit 3 bis 6 kW auf drei Phasen läuft bis zu 5 % der Zeit. Die gemessenen nutzen Wasser von 10 bis 12 °C; eine mit Außenluft zieht für dieselbe Wärme mehr.",
        },
        source: WPUQ,
    },
    Assumption {
        text: Words {
            en: "A solar system has 5 to 12 kW unless the study says otherwise and reaches 85 % of that on the clear day, all at once; no storage, nothing on the cold days. Up to 4.6 kW it feeds one phase.",
            de: "Eine Solaranlage hat 5 bis 12 kW, wenn die Studie nichts anderes sagt, und erreicht am klaren Tag 85 % davon, alle zugleich; kein Speicher, nichts an den kalten Tagen. Bis 4,6 kW speist sie auf einer Phase ein.",
        },
        source: OWN,
    },
    Assumption {
        text: Words {
            en: "Households and heat pumps have cos φ 0.97; cars and solar systems have 1.",
            de: "Haushalte und Wärmepumpen haben cos φ 0,97, E-Autos und Solaranlagen 1.",
        },
        source: OWN,
    },
    Assumption {
        text: Words {
            en: "A device that has arrived stays. Which phase a one-phase device uses is drawn at random.",
            de: "Ein Gerät, das da ist, bleibt. An welcher Phase ein einphasiges Gerät hängt, wird ausgelost.",
        },
        source: OWN,
    },
    Assumption {
        text: Words {
            en: "Fixed loads and fixed generators of the grid file keep the power stated there at all times, and the source its voltage.",
            de: "Feste Lasten und feste Erzeuger der Netzdatei behalten jederzeit die dort genannte Leistung, die Einspeisung ihre Spannung.",
        },
        source: OWN,
    },
];

/// Where a grid has generators in low voltage.
pub(crate) const ROOFS: Assumption = Assumption {
    text: Words {
        en: "Every generator the grid file has in low voltage is a solar system of the power stated there, unless the study lists it as fixed. Its home gets no second one.",
        de: "Jeder Erzeuger, den die Netzdatei in der Niederspannung hat, ist eine Solaranlage mit der dort genannten Leistung, außer die Studie führt ihn als fest. Sein Haushalt bekommt keine zweite.",
    },
    source: OWN,
};

/// Where a study lists devices that are there today.
pub(crate) const KNOWN: Assumption = Assumption {
    text: Words {
        en: "The stated share of homes with a device contains the known ones; new ones fill it up in homes drawn at random.",
        de: "Der angegebene Anteil der Haushalte mit einem Gerät enthält die bekannten; neue füllen ihn in ausgelosten Haushalten auf.",
    },
    source: OWN,
};

/// Where zero-sequence impedances follow from the stated neutral.
pub(crate) const NEUTRAL: Assumption = Assumption {
    text: Words {
        en: "Where the grid file gives no zero-sequence impedance, unbalanced current returns through a neutral of the stated size and not through the earth: R0 = R1 + 3 RN, X0 = 4 X1. Earth return and earthing at the homes are left out; with a four-wire street (earthing) they are not, and the answer can move either way.",
        de: "Wo die Netzdatei keine Nullimpedanz nennt, fließt unsymmetrischer Strom durch einen Neutralleiter der angegebenen Stärke zurück und nicht durch die Erde: R0 = R1 + 3 RN, X0 = 4 X1. Rückfluss über Erde und Erdung an den Häusern fehlen; mit einer vieradrigen Straße (earthing) nicht, und die Antwort kann sich in beide Richtungen verschieben.",
    },
    source: Words {
        en: "IEC 60909-2, multicore cable without metallic sheath, return through the fourth conductor",
        de: "IEC 60909-2, mehradriges Kabel ohne metallischen Mantel, Rückleitung über den vierten Leiter",
    },
};

/// Solar systems that feed in all they make.
pub(crate) const FEED_FULL: Assumption = Assumption {
    text: Words {
        en: "Solar systems feed into the street all they make beyond the home's own use; no cap at the connection. A cap on new systems, such as the EEG's for rooftop systems, is stated with [feed_in].",
        de: "Solaranlagen speisen alles in die Straße, was der Haushalt nicht selbst braucht; keine Grenze am Anschluss. Eine Grenze für neue Anlagen, etwa die des EEG für Dachanlagen, gehört unter [feed_in].",
    },
    source: OWN,
};

/// Solar systems that draw no reactive power.
pub(crate) const REACTIVE_NONE: Assumption = Assumption {
    text: Words {
        en: "Solar systems draw no reactive power, cos φ 1. The Q(U) characteristic new systems leave the factory with under VDE-AR-N 4105:2026, or the cos φ(P) an operator asks for instead, is stated with [reactive].",
        de: "Solaranlagen beziehen keine Blindleistung, cos φ 1. Die Kennlinie Q(U), mit der neue Anlagen nach VDE-AR-N 4105:2026 ausgeliefert werden, oder das cos φ(P), das ein Netzbetreiber stattdessen verlangt, gehört unter [reactive].",
    },
    source: OWN,
};

/// Peak shaving in planning.
pub(crate) const SHAVED: Assumption = Assumption {
    text: Words {
        en: "Peak shaving: every solar system, those there today too, is counted with at most the stated share of its rated power, taken as its module power; with a cap on what it feeds in, the smaller of the two counts. The street is planned for that, and the operator has to be able to limit the systems.",
        de: "Spitzenkappung: Jede Solaranlage, auch die von heute, zählt mit höchstens dem angegebenen Anteil ihrer Nennleistung, die als Modulleistung gilt; mit einer Einspeisegrenze zählt der kleinere Wert. Die Straße wird dafür geplant, und der Netzbetreiber muss die Anlagen abregeln können.",
    },
    source: Words {
        en: "§ 11 (2) EnWG, BGBl. 2026 I Nr. 425, up to 3 % of a year's energy; as a power: VDE FNN, Spitzenkappung, 2017, Table 1",
        de: "§ 11 Abs. 2 EnWG, BGBl. 2026 I Nr. 425, bis zu 3 % der Jahresenergie; als Leistung: VDE FNN, Spitzenkappung, 2017, Tabelle 1",
    },
};

/// No peak shaving.
pub(crate) const NOT_SHAVED: Assumption = Assumption {
    text: Words {
        en: "Solar systems are counted with all they make on the clear day. From 2027 operators have to plan with up to 3 % of a year's energy shaved off every system; state it with [peak_shaving].",
        de: "Solaranlagen zählen mit allem, was sie am klaren Tag erzeugen. Ab 2027 müssen Netzbetreiber mit einer Kappung von bis zu 3 % der Jahresenergie jeder Anlage planen; das gehört unter [peak_shaving].",
    },
    source: Words {
        en: "§ 11 (2) EnWG, BGBl. 2026 I Nr. 425, in force 2027-01-01",
        de: "§ 11 Abs. 2 EnWG, BGBl. 2026 I Nr. 425, in Kraft ab 1.1.2027",
    },
};

/// New solar systems that draw reactive power by cos φ(P).
pub(crate) const REACTIVE: Assumption = Assumption {
    text: Words {
        en: "New solar systems draw reactive power by cos φ(P): none up to half their rated power, then more in a straight line to the stated cos φ at rated power, from what they make after a cap. Systems in the grid file or in a home today draw none.",
        de: "Neue Solaranlagen beziehen Blindleistung nach cos φ(P): keine bis zur halben Nennleistung, dann in gerader Linie mehr bis zum angegebenen cos φ bei Nennleistung, aus dem, was sie nach einer Grenze erzeugen. Anlagen aus der Netzdatei oder heute schon in einem Haus beziehen keine.",
    },
    source: Words {
        en: "VDE-AR-N 4105:2026-03 §5.7.2.4, cos φ(P) characteristic",
        de: "VDE-AR-N 4105:2026-03 §5.7.2.4, Kennlinie cos φ(P)",
    },
};

/// New solar systems that set their reactive power by Q(U).
pub(crate) const REACTIVE_Q_U: Assumption = Assumption {
    text: Words {
        en: "New solar systems set their reactive power by the voltage at their connection, the mean of its phases, Q(U): none from 0.97 to 1.03 of the rated voltage, then in a straight line to the reactive power of the stated cos φ at rated power, drawn at 1.07 and above, given at 0.93 and below, at once, while they make power. A connection's new systems act as one inverter of their summed rated power, sharing the reactive power equally among its phases; rated power in kVA is taken as that in kW. Systems in the grid file or in a home today draw none.",
        de: "Neue Solaranlagen stellen ihre Blindleistung nach der Spannung an ihrem Anschluss ein, dem Mittel seiner Außenleiter, Q(U): keine von 0,97 bis 1,03 der Nennspannung, dann in gerader Linie bis zur Blindleistung des angegebenen cos φ bei Nennleistung, bezogen ab 1,07, abgegeben bis 0,93, sofort, solange sie Leistung erzeugen. Die neuen Anlagen eines Anschlusses wirken wie ein Wechselrichter ihrer summierten Nennleistung, der die Blindleistung gleich auf seine Außenleiter verteilt; die Nennleistung in kVA gilt als die in kW. Anlagen aus der Netzdatei oder heute schon in einem Haus beziehen keine.",
    },
    source: Words {
        en: "VDE-AR-N 4105:2026-03 §5.7.2.4, Fig. 7, Q(U) characteristic",
        de: "VDE-AR-N 4105:2026-03 §5.7.2.4, Bild 7, Kennlinie Q(U)",
    },
};

/// New solar systems under a feed-in cap.
pub(crate) const FEED_CAPPED: Assumption = Assumption {
    text: Words {
        en: "At a connection, what new solar systems send into the street, after the home's own use, is capped at the stated share of their rated power; the rest is not generated. Systems in the grid file or in a home today feed in all they make.",
        de: "An einem Anschluss ist, was neue Solaranlagen nach dem Eigenverbrauch in die Straße schicken, auf den angegebenen Anteil ihrer Nennleistung begrenzt; der Rest wird nicht erzeugt. Anlagen aus der Netzdatei oder heute schon in einem Haus speisen alles ein.",
    },
    source: Words {
        en: "§ 9 EEG 2027, cap on active power fed in at the grid connection point",
        de: "§ 9 EEG 2027, Begrenzung der Wirkleistungseinspeisung am Netzverknüpfungspunkt",
    },
};

/// Medium voltage that does not change.
pub(crate) const MEDIUM_FIXED: Assumption = Assumption {
    text: Words {
        en: "Medium voltage stays at the grid file's source voltage at every moment. On a cold evening it is often lower, on a sunny noon higher; state both with [medium_voltage].",
        de: "Die Mittelspannung bleibt in jedem Moment bei der Spannung der Einspeisung aus der Netzdatei. An einem kalten Abend ist sie oft niedriger, an einem sonnigen Mittag höher; beide gehören unter [medium_voltage].",
    },
    source: OWN,
};

/// A street built four-wire.
pub(crate) const FOUR_WIRE: Assumption = Assumption {
    text: Words {
        en: "The street is four-wire, TN-C-S: every low-voltage cable carries a neutral of the stated size, its impedances from the cable's positive sequence by Carson's equations over earth of 100 Ω·m unless stated; zero-sequence data of the grid file are not used. The neutral is earthed at the transformer, solidly unless a resistance is stated, and through the stated resistance at every home, not at cabinets. Voltages are judged against the neutral.",
        de: "Die Straße ist vieradrig, TN-C-S: Jedes Niederspannungskabel führt einen Neutralleiter der angegebenen Stärke, seine Impedanzen aus der Mitimpedanz des Kabels nach Carson über Erde von 100 Ω·m, wenn nichts anderes angegeben ist; Nullimpedanzen der Netzdatei bleiben unbenutzt. Der Neutralleiter ist am Trafo geerdet, fest, wenn kein Widerstand angegeben ist, und an jedem Haus über den angegebenen Widerstand, nicht an Kabelverteilern. Spannungen werden gegen den Neutralleiter bewertet.",
    },
    source: Words {
        en: "IEC 60364-1:2005, TN-C-S system; Carson, Wave Propagation in Overhead Wires with Ground Return, Bell System Technical Journal 5 (1926)",
        de: "IEC 60364-1:2005, TN-C-S-System; Carson, Wave Propagation in Overhead Wires with Ground Return, Bell System Technical Journal 5 (1926)",
    },
};

/// Cars that wait for a cheap window.
pub(crate) const TARIFF: Assumption = Assumption {
    text: Words {
        en: "A car that waits for the tariff's window and comes home outside it starts charging when the window opens, plus its share of the spread; one that comes home within it starts at once. The window closes at 06:00. Heat pumps do not follow the tariff.",
        de: "Ein E-Auto, das auf das Zeitfenster des Tarifs wartet und außerhalb davon heimkommt, lädt ab Beginn des Fensters, versetzt um seinen Teil der Streuung; eines, das darin heimkommt, sofort. Das Fenster endet um 6 Uhr. Wärmepumpen folgen dem Tarif nicht.",
    },
    source: Words {
        en: "Hein et al., Price-Optimized EV and Heat-Pump Scheduling Can Exceed Uncoordinated Feeder Peaks, arXiv 2610.05916; Hirth, arXiv 2610.34133",
        de: "Hein u. a., Price-Optimized EV and Heat-Pump Scheduling Can Exceed Uncoordinated Feeder Peaks, arXiv 2610.05916; Hirth, arXiv 2610.34133",
    },
};

/// When a cheap window closes, in minutes since midnight.
const WINDOW_CLOSES: f64 = 6.0 * 60.0;

/// One phase of three, or all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Wired {
    One(usize),
    Three,
}

impl Wired {
    fn by_power(kw: f64, phase: usize) -> Wired {
        if kw <= ONE_PHASE_UP_TO_KW { Wired::One(phase) } else { Wired::Three }
    }

    fn add(self, to: &mut [f64; 3], kw: f64) {
        match self {
            Wired::One(phase) => to[phase] += kw,
            Wired::Three => to.iter_mut().for_each(|p| *p += kw / 3.0),
        }
    }
}

/// A home in one future. Everything is drawn from (seed, future, load, number), so it is the
/// same home in every year and in every variant of the grid.
#[derive(Clone, Debug)]
pub struct Home {
    key: [u64; 4],
    /// The device has arrived once the share of homes exceeds this.
    arrives: [f64; 3],
    kw: [f64; 3],
    wired: [Wired; 3],
    standby: f64,
    evening: f64,
    runs: f64,
    element_kw: f64,
    element_runs: f64,
    /// For a car that waits for a tariff's window: when it opens, and the car's offset, in minutes.
    waits: Option<(f64, f64)>,
    /// The most a solar system makes, relative to its rated power.
    most_sun: f64,
}

impl Home {
    /// Draws a home. With `limited`, devices keep to what § 14a EnWG guarantees them
    /// (BK6-22-300, Anlage 1, Ziffer 4.5.1) and need longer.
    pub fn draw(study: &Study, future: u32, load: i64, number: u32, limited: bool) -> Home {
        let key = [u64::from(study.seed), u64::from(future), load as u64, u64::from(number)];
        let mut draw = keyed(key, 0);
        let arrives = [draw.unit(), draw.unit(), draw.unit()];
        let size = |device: Device, usual| study.growth.of(device).kw.unwrap_or(usual);
        let one_phase_car = draw.unit() < CAR_ONE_PHASE;
        let car = if one_phase_car { CAR_ONE_PHASE_KW } else { CAR_KW };
        let kw = [
            draw.within(size(Device::HeatPump, HEAT_PUMP_KW)),
            study.growth.car.kw.map_or(car, |range| draw.within(range)),
            draw.within(size(Device::Solar, SOLAR_KW)),
        ];
        let phases = [draw.pick(&[1.0; 3]), draw.pick(&[1.0; 3]), draw.pick(&[1.0; 3])];
        let mut wired = [0, 1, 2].map(|d| Wired::by_power(kw[d], phases[d]));
        if draw.unit() >= HEAT_PUMP_ONE_PHASE {
            wired[0] = Wired::Three;
        }
        let mut home = Home {
            key,
            arrives,
            kw,
            wired,
            standby: draw.within(STANDBY_KW),
            evening: draw.within(EVENING_KW),
            runs: draw.within(HEAT_PUMP_RUNS),
            element_kw: draw.within(ELEMENT_KW),
            element_runs: draw.within(ELEMENT_RUNS),
            waits: None,
            most_sun: most_sun(study),
        };
        // Drawn on a stream of its own, so a study without a tariff keeps every other draw.
        if let Some(tariff) = &study.tariff {
            let mut draw = keyed(key, 5);
            let (waits, offset) = (draw.unit(), draw.unit());
            let opens = tariff.opens().map(f64::from);
            home.waits = opens
                .filter(|_| waits < tariff.share)
                .map(|opens| (opens, offset * f64::from(tariff.spread)));
        }
        if limited {
            home.limit();
        }
        home
    }

    /// Holds the devices at what § 14a EnWG guarantees them; they run longer for it.
    fn limit(&mut self) {
        let [heat_pump, car, _] = self.kw;
        let both = heat_pump + self.element_kw;
        let share = if both > GUARANTEED_SHARE_ABOVE_KW { both * GUARANTEED_SHARE } else { 0.0 };
        let most = GUARANTEED_KW.max(share);
        self.kw[0] = heat_pump.min(most);
        self.runs = (self.runs * heat_pump / self.kw[0]).min(1.0);
        let element = self.element_kw.min(most - self.kw[0]);
        self.element_runs =
            if element > 0.0 { (self.element_runs * self.element_kw / element).min(1.0) } else { 0.0 };
        self.element_kw = element;
        self.kw[1] = car.min(GUARANTEED_KW);
    }

    /// Whether the home has a device when this share of homes has one.
    pub fn has(&self, device: Device, share: f64) -> bool {
        self.arrives[device as usize] < share
    }

    /// The rated kW of a device, a heat pump with its heating element.
    pub(crate) fn rated_kw(&self, device: Device) -> f64 {
        let element = if device == Device::HeatPump { self.element_kw } else { 0.0 };
        self.kw[device as usize] + element
    }

    /// The rated kW of a solar system that arrives within the study's years, 0 for one the home
    /// has today or none: only a new system falls under a cap for new ones.
    pub(crate) fn new_solar_kw(&self, share: f64) -> f64 {
        let arrives = self.arrives[Device::Solar as usize];
        if arrives >= 0.0 && arrives < share { self.kw[Device::Solar as usize] } else { 0.0 }
    }

    /// Adds what a new solar system draws in kvar, `per_kw` of its rated power step by step, on
    /// the phases it feeds.
    pub(crate) fn add_solar_reactive(&self, to: &mut [[f64; 3]], share: f64, per_kw: &[f64]) {
        let kw = self.new_solar_kw(share);
        if kw > 0.0 {
            to.iter_mut()
                .zip(per_kw)
                .filter(|(_, q)| **q > 0.0)
                .for_each(|(p, q)| self.wired[2].add(p, kw * q));
        }
    }

    /// Adds the household's power in kW per phase to every step.
    pub fn add_household(&self, to: &mut [[f64; 3]]) {
        let mut draw = keyed(self.key, 1);
        for (step, p) in to.iter_mut().enumerate() {
            let activity = USE[hour(step)];
            Wired::Three.add(p, self.standby + self.evening * activity);
            // Both numbers are drawn in any case, so one step never shifts the next.
            let (runs, what) = (draw.unit(), draw.unit());
            if runs < APPLIANCE * activity {
                let phase = (what * 3.0) as usize % 3;
                let size = (what * 3.0).fract();
                p[phase] += APPLIANCE_KW[0] + (APPLIANCE_KW[1] - APPLIANCE_KW[0]) * size;
            }
        }
    }

    /// Adds the power of the heat pump and its heating element in kW per phase to every step.
    pub fn add_heat_pump(&self, to: &mut [[f64; 3]]) {
        let (mut draw, mut element) = (keyed(self.key, 2), keyed(self.key, 4));
        for half_hour in to[..COLD_DAYS * DAY].chunks_mut(ELEMENT_STEPS) {
            let heats = element.unit() < self.element_runs;
            for p in half_hour {
                if draw.unit() < self.runs {
                    self.wired[0].add(p, self.kw[0]);
                }
                if heats {
                    Wired::Three.add(p, self.element_kw);
                }
            }
        }
    }

    /// Adds the car's power in kW per phase to every step.
    pub fn add_car(&self, to: &mut [[f64; 3]]) {
        for (start, end) in self.charging() {
            let last = (end / STEP_MINUTES as f64) as usize;
            for step in (start / STEP_MINUTES as f64) as usize..=last {
                let from = (step * STEP_MINUTES) as f64;
                let overlap = end.min(from + STEP_MINUTES as f64) - start.max(from);
                if let Some(p) = to.get_mut(step) {
                    self.wired[1].add(p, self.kw[1] * overlap / STEP_MINUTES as f64);
                }
            }
        }
    }

    /// When the car charges, in minutes from the first day's midnight. A charge may run past
    /// midnight into the next day, but not from the cold days into the summer day.
    fn charging(&self) -> Vec<(f64, f64)> {
        let mut draw = keyed(self.key, 3);
        let mut charges: Vec<(f64, f64)> = Vec::new();
        for day in 0..=COLD_DAYS {
            let km = DISTANCE_KM[draw.pick(&DISTANCE)];
            let arrival = waited((draw.pick(&ARRIVAL) as f64 + draw.unit()) * 60.0, self.waits);
            let (first, last) = if day < COLD_DAYS { (0, COLD_DAYS) } else { (COLD_DAYS, COLD_DAYS + 1) };
            let [first, season_ends] = [first, last].map(|d| (d * 24 * 60) as f64);
            // A car still charging when the next trip ends charges that trip afterwards.
            let busy = charges.last().map_or(first, |(_, end)| end.max(first));
            let start = ((day * 24 * 60) as f64 + arrival).max(busy);
            let end = (start + km * CAR_KWH_PER_KM / self.kw[1] * 60.0).min(season_ends);
            if end > start {
                charges.push((start, end));
            }
        }
        charges
    }

    /// Adds the solar system's feed-in, as negative power in kW per phase, to every step.
    pub fn add_solar(&self, to: &mut [[f64; 3]]) {
        sunny(to, self.most_sun, |p, sun| self.wired[2].add(p, -self.kw[2] * sun));
    }

    /// Says that a device is in the home from the first year on.
    pub(crate) fn already_has(&mut self, device: Device) {
        self.arrives[device as usize] = -1.0;
    }

    /// Says that the home never gets a device, because the grid file has it.
    pub(crate) fn never_gets(&mut self, device: Device) {
        self.arrives[device as usize] = f64::INFINITY;
    }
}

/// When a car that comes home at `arrival` starts, in minutes since that day's midnight.
fn waited(arrival: f64, waits: Option<(f64, f64)>) -> f64 {
    let Some((opens, offset)) = waits else { return arrival };
    let within = if opens >= WINDOW_CLOSES {
        arrival >= opens || arrival < WINDOW_CLOSES
    } else {
        (opens..WINDOW_CLOSES).contains(&arrival)
    };
    match () {
        () if within => arrival,
        () if arrival < opens => opens + offset,
        () => opens + 24.0 * 60.0 + offset,
    }
}

/// The most a solar system is counted with, relative to its rated power: all of it, or what peak
/// shaving leaves.
pub(crate) fn most_sun(study: &Study) -> f64 {
    study.peak_shaving.as_ref().map_or(1.0, |shaving| shaving.solar)
}

/// Calls `add` for every step with sun, with the power of a solar system relative to its rated
/// one, `most` at the most.
pub(crate) fn sunny(to: &mut [[f64; 3]], most: f64, add: impl Fn(&mut [f64; 3], f64)) {
    for (step, p) in to.iter_mut().enumerate().skip(COLD_DAYS * DAY) {
        let time = ((step % DAY) as f64 + 0.5) * STEP_MINUTES as f64 / 60.0;
        let away = (time - 13.0) / SOLAR_HALF_DAY_H;
        let height = 1.0 - away * away;
        if height > 0.0 {
            add(p, (SOLAR_PEAK * height).min(most));
        }
    }
}

fn keyed(key: [u64; 4], purpose: u64) -> Draw {
    Draw::keyed(&[key[0], key[1], key[2], key[3], purpose])
}

fn hour(step: usize) -> usize {
    step % DAY * STEP_MINUTES / 60
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_that_waits_starts_when_the_window_opens_or_at_once_within_it() {
        let late = Some((22.0 * 60.0, 30.0));
        assert_eq!(waited(18.0 * 60.0, late), 22.0 * 60.0 + 30.0);
        assert_eq!(waited(23.0 * 60.0, late), 23.0 * 60.0);
        assert_eq!(waited(3.0 * 60.0, late), 3.0 * 60.0);
        let early = Some((60.0, 0.0));
        assert_eq!(waited(30.0, early), 60.0);
        assert_eq!(waited(18.0 * 60.0, early), 25.0 * 60.0);
        assert_eq!(waited(2.0 * 60.0, early), 2.0 * 60.0);
        assert_eq!(waited(18.0 * 60.0, None), 18.0 * 60.0);
    }

    fn study() -> Study {
        let mut study = Study::from_toml(crate::demo::STUDY).unwrap();
        study.growth.car.kw = Some([11.0, 11.0]);
        study
    }

    /// Table of the peak power exceeded once a year, charging points of 11 kW, VDE FNN/BDEW.
    #[test]
    fn cars_reach_the_published_peaks_within_15_percent() {
        for (cars, published) in [(20, 77.0), (50, 143.0), (150, 286.0)] {
            let study = study();
            let futures = 730;
            let mut peaks = Vec::new();
            for future in 0..futures {
                let mut total = vec![[0.0; 3]; STEPS];
                for car in 0..cars {
                    Home::draw(&study, future, 1, car, false).add_car(&mut total);
                }
                for day in total[..COLD_DAYS * DAY].chunks(DAY) {
                    peaks.push(day.iter().map(|p| p.iter().sum::<f64>()).fold(0.0, f64::max));
                }
            }
            peaks.sort_by(|a, b| b.total_cmp(a));
            // Ten years of days: exceeded once a year is the tenth highest.
            let peak = peaks[peaks.len() / 365 - 1];
            assert!(
                (peak / published - 1.0).abs() < 0.15,
                "{cars} cars: {peak:.0} kW, published {published}"
            );
        }
    }

    #[test]
    fn a_device_that_has_arrived_stays() {
        let study = study();
        for number in 0..200 {
            let home = Home::draw(&study, 1, 1, number, false);
            for device in Device::ALL {
                let has: Vec<bool> = (0..=10).map(|s| home.has(device, f64::from(s) / 10.0)).collect();
                assert!(!has[0] && has[10] && has.windows(2).all(|w| w[0] <= w[1]), "{has:?}");
            }
        }
    }

    /// Highest 30-minute mean per home within five working days: the median over `groups` groups
    /// of `homes` homes, in total and on the worst phase.
    fn peaks(homes: u32, add: impl Fn(&Home, &mut [[f64; 3]])) -> [f64; 2] {
        let (study, groups) = (study(), 400);
        let mut found = [Vec::new(), Vec::new()];
        for future in 0..groups {
            let mut total = vec![[0.0; 3]; STEPS];
            for number in 0..homes {
                add(&Home::draw(&study, future, 1, number, false), &mut total);
            }
            let mut highest = [0.0_f64; 2];
            for half_hour in total[..COLD_DAYS * DAY].chunks(3) {
                let phases = [0, 1, 2].map(|k| half_hour.iter().map(|p| p[k]).sum::<f64>() / 3.0);
                highest[0] = highest[0].max(phases.iter().sum());
                highest[1] = phases.iter().fold(highest[1], |m, p| m.max(*p));
            }
            found[0].push(highest[0] / f64::from(homes));
            found[1].push(highest[1] / f64::from(homes));
        }
        found.map(|mut of| {
            of.sort_by(f64::total_cmp);
            of[of.len() / 2]
        })
    }

    fn near(homes: u32, what: &str, model: f64, measured: f64, [low, high]: [f64; 2]) {
        let ratio = model / measured;
        assert!((low..=high).contains(&ratio), "{homes} homes, {what}: {model:.2} kW, measured {measured}");
    }

    // The measured figures below are printed by `just homes`, from the open dataset WPuQ.

    #[test]
    fn households_peak_like_measured_ones() {
        for (homes, total, phase) in
            [(1, 2.25, 1.73), (3, 1.33, 0.89), (10, 0.89, 0.47), (20, 0.76, 0.36), (30, 0.74, 0.32)]
        {
            let [of_total, of_phase] = peaks(homes, Home::add_household);
            near(homes, "total", of_total, total, [0.9, 1.2]);
            near(homes, "worst phase", of_phase, phase, [0.9, 1.2]);
        }
    }

    #[test]
    fn heat_pumps_peak_like_measured_ones_on_the_coldest_days() {
        for (homes, total) in [(3, 4.10), (10, 3.29), (20, 3.07), (28, 3.03)] {
            let [of_total, _] = peaks(homes, Home::add_heat_pump);
            near(homes, "total", of_total, total, [0.95, 1.2]);
        }
    }

    #[test]
    fn a_limit_holds_for_heat_pump_and_heating_element_together() {
        let mut study = study();
        for range in [[2.0, 4.0], [8.0, 12.0]] {
            study.growth.heat_pump.kw = Some(range);
            for number in 0..200 {
                let free = Home::draw(&study, 1, 1, number, false);
                let limited = Home::draw(&study, 1, 1, number, true);
                let both = free.kw[0] + free.element_kw;
                let most = if both > 11.0 { (both * 0.4).max(4.2) } else { 4.2 };
                let mut power = vec![[0.0; 3]; STEPS];
                limited.add_heat_pump(&mut power);
                assert!(power.iter().all(|p| p.iter().sum::<f64>() <= most + 1e-9));
                assert!(limited.runs >= free.runs || limited.kw[0] >= free.kw[0]);
            }
        }
    }
}
