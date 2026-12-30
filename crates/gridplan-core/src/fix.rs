//! Fixes: what can be done about a street, and what it does to the grid.

use crate::home::{Assumption, OWN, Words};
use crate::problem::{Problem, Text, printable, text};
use crate::study::month_problem;
use gridflow::model::{Line, Regulator, Side, Tap};
use gridflow::units::{VoltAmperes, Volts, Watts};
use gridflow::{Id, Model};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Most fixes in a study.
pub const MAX_FIXES: usize = 8;
/// Most sizes a rule enlarges a transformer by.
const MAX_STEPS: usize = 5;

/// Tap positions of a regulated transformer above and below the middle, and the voltage of one.
const TAPS: i32 = 4;
const TAP_STEP: f64 = 0.025;
/// Width of the band the regulator leaves alone.
const TAP_BAND: f64 = 1.6 * TAP_STEP;

/// Something that can be done about a street: one measure or several together.
///
/// `second_cable` and `transformer_steps` are rules: they come to a node and a size in every
/// street, so a study that follows another one has them too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fix {
    /// What the planner calls it.
    pub name: String,
    /// A second cable of the same type beside the existing one, from the substation to this node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_cable_to: Option<Id>,
    /// Second cables beside every feeder in which a limit breaks, over this share of the way from
    /// the substation to the farthest home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_cable: Option<f64>,
    /// A larger transformer, by its rated power in kVA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transformer_kva: Option<f64>,
    /// A transformer so many sizes larger, by the sizes of the price list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transformer_steps: Option<usize>,
    /// A transformer that holds this voltage at the substation, relative to the rated one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regulated_voltage: Option<f64>,
    /// Controllable devices are held at the power § 14a EnWG guarantees them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub limit_14a: bool,
    /// House connections are turned onto other phases, feeder by feeder, so that the phases carry
    /// about the same.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub balance_phases: bool,
    /// What it costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,
}

/// What a fix costs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    /// Euros.
    pub eur: f64,
    /// Where the figure comes from.
    pub source: String,
    /// When it was published or agreed, `YYYY-MM`.
    pub date: String,
}

impl Fix {
    /// Whether it puts another transformer into the substation.
    pub(crate) fn changes_transformer(&self) -> bool {
        self.transformer_kva.is_some() || self.transformer_steps.is_some() || self.regulated_voltage.is_some()
    }

    /// Whether it belongs to its street: it names a node, a size or a cost of its own.
    pub(crate) fn is_own(&self) -> bool {
        self.second_cable_to.is_some() || self.transformer_kva.is_some() || self.cost.is_some()
    }

    /// What the model assumes about the measures of this fix.
    pub(crate) fn assumptions(&self) -> Vec<Assumption> {
        let of = |used: bool, text: Words, source: Words| used.then_some(Assumption { text, source });
        [
            of(
                self.second_cable.is_some(),
                Words {
 en: "A second cable by a rule lies beside the feeder in which a limit breaks in most futures although the rest of the fix is there, then beside the next, until at most half of the accepted share of futures breaks a limit in other feeders. The first 100 futures and the last year count.",
 de: "Ein zweites Kabel nach Regel liegt neben dem Abgang, in dem trotz der übrigen Maßnahme in den meisten Zukünften eine Grenze reißt, dann neben dem nächsten, bis in anderen Abgängen höchstens in der Hälfte des zugelassenen Anteils der Zukünfte eine reißt. Es zählen die ersten 100 Zukünfte und das letzte Jahr.",
 },
                OWN,
            ),
            of(
                self.second_cable_to.is_some() || self.second_cable.is_some(),
                Words {
 en: "A second cable has the type of the one beside it and connects at every node on its way.",
 de: "Ein zweites Kabel hat den Typ des vorhandenen und wird an jedem Knoten auf dem Weg angeschlossen.",
 },
                Words {
 en: "usual practice: Liu et al., EnInnov 2014; Arnold, Planungsgrundsätze für Niederspannungsnetze, 2019",
 de: "übliche Praxis: Liu et al., EnInnov 2014; Arnold, Planungsgrundsätze für Niederspannungsnetze, 2019",
 },
            ),
            of(
                self.transformer_kva.is_some() || self.transformer_steps.is_some(),
                Words {
 en: "A larger transformer has the same relative short-circuit voltage and losses as the present one.",
 de: "Ein größerer Trafo hat dieselbe relative Kurzschlussspannung und dieselben relativen Verluste wie der vorhandene.",
 },
                OWN,
            ),
            of(
                self.regulated_voltage.is_some(),
                Words {
 en: "A regulated transformer has nine positions of 2.5 % and acts when its low-voltage side is 2 % off the set point.",
 de: "Ein regelbarer Trafo hat neun Stufen zu 2,5 % und schaltet, wenn die Unterspannung 2 % vom Sollwert abweicht.",
 },
                Words {
 en: "positions: TU Clausthal, project e-home; band 1.6 steps wide: Arnold 2019, section 5.5.5",
 de: "Stufen: TU Clausthal, Projekt e-home; Band von 1,6 Stufen: Arnold 2019, Abschnitt 5.5.5",
 },
            ),
            of(
                self.limit_14a,
                Words {
 en: "§ 14a: every car charger above 4.2 kW draws 4.2 kW at all times and charges longer; so does a heat pump with its heating element, above 11 kW with 40 % of both. All take part, also those installed before 2024, which need not.",
 de: "§ 14a: Jede Wallbox über 4,2 kW zieht höchstens 4,2 kW und lädt länger, ebenso jede Wärmepumpe mit ihrem Heizstab, über 11 kW mit 40 % von beidem. Alle machen mit, auch Geräte von vor 2024, die nicht müssten.",
 },
                Words {
 en: "BNetzA BK6-22-300, Anlage 1, Ziffer 4.5; holding the limit at all times: gridplan's own, the hardest use of the rule",
 de: "BNetzA BK6-22-300, Anlage 1, Ziffer 4.5; Begrenzung zu jeder Zeit: eigene Annahme von gridplan, die härteste Anwendung der Regel",
 },
            ),
            of(
                self.balance_phases,
                Words {
 en: "Turning phases: once, in the first year in which the street breaks a limit too often without it, house connections are turned by one or two positions of the phase sequence (L1→L2→L3→L1, so the sequence stays), feeder by feeder, the one that evens the phases most first, until no turn takes away 5 % of the feeder's unevenness. The operator is assumed to know the devices every home has by then; those that arrive later find the phases as they are. Devices that switch a home's phase by the moment reach more and are not modelled. Only three-phase connections are turned; one-phase ones keep the phase of the grid file. The count is the mean over the first 100 futures, rounded up.",
 de: "Phasen tauschen: Einmal, im ersten Jahr, in dem in der Straße ohne es zu oft eine Grenze reißt, werden Hausanschlüsse um eine oder zwei Stellen der Phasenfolge gedreht (L1→L2→L3→L1, die Drehrichtung bleibt), Abgang für Abgang, zuerst der, der die Phasen am meisten ausgleicht, bis kein Drehen mehr 5 % der Schieflast des Abgangs nimmt. Angenommen ist, dass der Netzbetreiber die Geräte kennt, die jedes Haus dann hat; später kommende finden die Phasen vor, wie sie sind. Geräte, die die Phase eines Hauses von Moment zu Moment wechseln, erreichen mehr und sind nicht abgebildet. Gedreht werden nur dreiphasige Anschlüsse; einphasige behalten die Phase der Netzdatei. Gezählt wird der Mittelwert über die ersten 100 Zukünfte, aufgerundet.",
 },
                Words {
 en: "dynamic phase switching reaches more: Cleenwerck, arXiv 2612.05641, 2026; the turn at the house connection keeps the sequence: VDE-AR-N 4100",
 de: "dynamisches Umschalten erreicht mehr: Cleenwerck, arXiv 2612.05641, 2026; das Drehen am Hausanschluss behält die Drehrichtung: VDE-AR-N 4100",
 },
            ),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Everything wrong with the fixes of a study, before looking at a grid.
pub(crate) fn problems(fixes: &[Fix], wrong: &mut impl FnMut(Text, Text)) {
    if fixes.len() > MAX_FIXES {
        let count = fixes.len();
        wrong(
            "fix".into(),
            text!(
                "{count} fixes; at most {MAX_FIXES} can be compared at once",
                "{count} Maßnahmen. Höchstens {MAX_FIXES} lassen sich auf einmal vergleichen."
            ),
        );
    }
    for (index, fix) in fixes.iter().enumerate() {
        let place = || place(fix);
        if fix.name.trim().is_empty() || fix.name.chars().count() > 60 {
            wrong(
                place(),
                Text::new(
                    "give it a name of up to 60 characters",
                    "Gib ihr einen Namen mit höchstens 60 Zeichen.",
                ),
            );
        }
        if fix.name.chars().any(char::is_control) {
            wrong(
                place(),
                Text::new(
                    "the name holds a control character; use plain text on one line",
                    "Der Name enthält ein Steuerzeichen. Nimm einfachen Text in einer Zeile.",
                ),
            );
        }
        if fixes[..index].iter().any(|other| other.name == fix.name) {
            wrong(
                place(),
                Text::new("another fix has the same name", "Eine andere Maßnahme hat denselben Namen."),
            );
        }
        measures(fix, wrong);
        if let Some(cost) = &fix.cost {
            if !(cost.eur >= 0.0 && cost.eur < 1e9) {
                wrong(
                    place(),
                    Text::new("cost.eur is an amount in euros", "cost.eur ist ein Betrag in Euro."),
                );
            }
            if cost.source.trim().is_empty() || cost.source.chars().any(char::is_control) {
                wrong(
                    place(),
                    Text::new(
                        "cost.source says in plain text where the figure comes from",
                        "cost.source sagt in einfachem Text, woher der Betrag stammt.",
                    ),
                );
            }
            if let Some(problem) = month_problem(&cost.date) {
                wrong(place(), Problem::new("cost.date", problem).whole());
            }
        }
    }
}

/// What is wrong with the measures of a fix.
fn measures(fix: &Fix, wrong: &mut impl FnMut(Text, Text)) {
    let place = || place(fix);
    let cables = [fix.second_cable_to.is_some(), fix.second_cable.is_some()];
    let larger = [fix.transformer_kva.is_some(), fix.transformer_steps.is_some()];
    if cables == [true; 2] || larger == [true; 2] {
        wrong(
            place(),
            Text::new(
                "says the same thing twice; give second_cable_to or second_cable, transformer_kva or transformer_steps",
                "Sagt dasselbe zweimal. Gib second_cable_to oder second_cable an, transformer_kva oder transformer_steps.",
            ),
        );
    }
    if fix.second_cable.is_some_and(|share| !(0.1..=1.0).contains(&share)) {
        wrong(
            place(),
            Text::new(
                "second_cable is a share of the way to the farthest home from 0.1 to 1, such as 0.65",
                "second_cable ist ein Anteil des Wegs bis zum fernsten Haus von 0.1 bis 1, etwa 0.65.",
            ),
        );
    }
    if fix.transformer_steps.is_some_and(|steps| !(1..=MAX_STEPS).contains(&steps)) {
        wrong(
            place(),
            text!(
                "transformer_steps is a number of sizes from 1 to {MAX_STEPS}",
                "transformer_steps ist eine Zahl von Größen von 1 bis {MAX_STEPS}."
            ),
        );
    }
    let measures =
        [cables, larger, [fix.limit_14a, fix.regulated_voltage.is_some()], [fix.balance_phases; 2]];
    if !measures.concat().contains(&true) {
        wrong(
            place(),
            Text::new(
                "does nothing; give second_cable, transformer_steps, regulated_voltage, balance_phases or limit_14a, or second_cable_to a node and transformer_kva a size",
                "Bewirkt nichts. Gib second_cable, transformer_steps, regulated_voltage, balance_phases oder limit_14a an, oder mit second_cable_to einen Knoten und mit transformer_kva eine Größe.",
            ),
        );
    }
    if fix.regulated_voltage.is_some_and(|u| !(0.9..=1.1).contains(&u)) {
        wrong(
            place(),
            Text::new(
                "regulated_voltage is a share of the rated voltage, such as 1.02",
                "regulated_voltage ist ein Anteil der Nennspannung, etwa 1.02.",
            ),
        );
    }
}

fn place(fix: &Fix) -> Text {
    let name = printable(&fix.name);
    text!("fix \"{name}\"", "Maßnahme „{name}“")
}

/// Why a street with a fix cannot be had.
pub(crate) enum Stop {
    /// The fix says something wrong about this grid.
    Wrong(Vec<Problem>),
    /// It is right but does nothing here.
    Nothing(Text),
}

/// Whether a fix does nothing only because the price list ends too early.
pub(crate) fn lacks_size(why: &Text) -> bool {
    why.en.starts_with("the price list has no ")
}

/// A grid with a fix, and the lines added to it. `sizes` are those of the price list, rising;
/// `cables` the nodes a rule for second cables came to.
pub(crate) fn apply(
    fix: &Fix,
    model: &Model,
    sizes: &[f64],
    cables: &[Id],
) -> Result<(Model, BTreeSet<Id>), Stop> {
    let mut changed = model.clone();
    let mut problems = Vec::new();
    let mut wrong = |message: Text| problems.push(Problem::new(place(fix), message));
    let mut next = highest_id(model);
    let mut new_id = || {
        next = next.saturating_add(1);
        next
    };
    let mut twins = BTreeSet::new();
    for node in fix.second_cable_to.iter().chain(cables) {
        match way(model, *node) {
            Some(lines) if !lines.is_empty() => {
                for (_, line) in lines {
                    let twin = Line { id: new_id(), ..line.clone() };
                    twins.insert(twin.id);
                    changed.lines.push(twin);
                }
            }
            _ => wrong(Text::new(
                "second_cable_to is no node that lines reach from the substation",
                "second_cable_to ist kein Knoten, den Leitungen von der Station aus erreichen.",
            )),
        }
    }
    let mut closed = changed.transformers.iter_mut().filter(|t| t.from_status && t.to_status);
    let transformer = closed.next().filter(|_| closed.next().is_none());
    match transformer {
        None if fix.changes_transformer() => {
            return Err(Stop::Nothing(Text::new(
                "the grid has no transformer in service, or more than one",
                "Das Netz hat keinen Trafo in Betrieb oder mehrere.",
            )));
        }
        None => {}
        Some(transformer) => {
            let now = transformer.sn.0 / 1e3;
            let step = fix.transformer_steps.map(|steps| {
                let larger = sizes.iter().filter(|kva| **kva > now * 1.001);
                larger.copied().nth(steps.saturating_sub(1)).ok_or_else(|| {
                    let en = if steps == 1 { "size".into() } else { format!("{steps} sizes") };
                    let de = if steps == 1 { "Größe".into() } else { format!("{steps} Größen") };
                    Stop::Nothing(text!(
                        "the price list has no {en} above the present {now} kVA",
                        "Die Preisliste nennt keine {de} über den heutigen {now} kVA."
                    ))
                })
            });
            if let Some(kva) = fix.transformer_kva.map(Ok).or(step).transpose()? {
                let larger = kva * 1e3 / transformer.sn.0;
                if !(larger > 1.0 && larger <= 20.0) {
                    wrong(text!(
                        "transformer_kva must be above the present {now} kVA",
                        "transformer_kva muss über den heutigen {now} kVA liegen."
                    ));
                }
                transformer.sn = VoltAmperes(kva * 1e3);
                transformer.pk = Watts(transformer.pk.0 * larger);
                transformer.p0 = Watts(transformer.p0.0 * larger);
            }
            if let Some(voltage) = fix.regulated_voltage {
                if changed.regulators.iter().any(|r| r.transformer == transformer.id) {
                    return Err(Stop::Nothing(Text::new(
                        "the transformer is regulated already",
                        "Der Trafo wird schon geregelt.",
                    )));
                }
                // A fixed tap position becomes part of the ratio the new taps start from.
                if let Some(tap) = transformer.tap.take() {
                    match tap.side {
                        Side::From => transformer.u1.0 += tap.shift(),
                        Side::To => transformer.u2.0 += tap.shift(),
                    }
                }
                let low = if transformer.u1.0 < transformer.u2.0 { Side::From } else { Side::To };
                let (side, high) = match low {
                    Side::From => (Side::To, transformer.u2.0),
                    Side::To => (Side::From, transformer.u1.0),
                };
                let tap = Tap {
                    side,
                    pos: 0,
                    min: -TAPS,
                    max: TAPS,
                    nom: 0,
                    size: Volts(high * TAP_STEP),
                    angle_deg: 0.0,
                };
                transformer.tap = Some(tap);
                let node = if low == Side::From { transformer.from } else { transformer.to };
                let rated = model.nodes.iter().find(|n| n.id == node).map_or(400.0, |n| n.u_rated.0);
                let set = [voltage, TAP_BAND].map(|share| Volts(rated * share));
                changed.regulators.push(Regulator::new(new_id(), transformer.id, set[0], set[1]).side(low));
            }
        }
    }
    if problems.is_empty() { Ok((changed, twins)) } else { Err(Stop::Wrong(problems)) }
}

/// The node at which a second cable ends that goes a share of the way to the farthest of `homes`.
/// Ways are metres, or ohm if the grid does not say how long all its lines are. `None` if no line
/// leads there.
pub(crate) fn end(model: &Model, homes: &[Id], share: f64) -> Option<Id> {
    let long = crate::profile::measure(model, &BTreeSet::new());
    let of = |lines: &[(Id, &Line)]| lines.iter().map(|(_, line)| long(line)).sum::<f64>();
    let mut ways: Vec<_> = homes.iter().filter_map(|home| Some((*home, way(model, *home)?))).collect();
    ways.sort_by(|a, b| of(&b.1).total_cmp(&of(&a.1)).then(a.0.cmp(&b.0)));
    let (_, mut farthest) = ways.into_iter().next()?;
    farthest.reverse();
    let (all, mut gone) = (of(&farthest), 0.0);
    let reaches = |(_, line): &(Id, &Line)| {
        gone += long(line);
        gone >= share * all * (1.0 - 1e-9)
    };
    farthest.into_iter().find(reaches).map(|(node, _)| node)
}

/// The low-voltage sides of the transformers in service, or the sources without one.
pub(crate) fn busbars(model: &Model) -> Vec<Id> {
    let closed = model.transformers.iter().filter(|t| t.from_status && t.to_status);
    let bars: Vec<Id> = closed.map(|t| if t.u1.0 < t.u2.0 { t.from } else { t.to }).collect();
    if bars.is_empty() {
        return model.sources.iter().filter(|s| s.status).map(|s| s.node).collect();
    }
    bars
}

/// The lines between a node and the substation, along the way with the fewest, each with its end
/// away from the substation.
fn way(model: &Model, node: Id) -> Option<Vec<(Id, &Line)>> {
    let starts = busbars(model);
    let mut ways: BTreeMap<Id, Vec<(Id, Option<&Line>)>> = BTreeMap::new();
    let lines = model.lines.iter().filter(|l| l.from_status && l.to_status);
    let links = model.links.iter().filter(|l| l.from_status && l.to_status);
    for (from, to, line) in lines.map(|l| (l.from, l.to, Some(l))).chain(links.map(|l| (l.from, l.to, None)))
    {
        ways.entry(from).or_default().push((to, line));
        ways.entry(to).or_default().push((from, line));
    }
    let mut over: BTreeMap<Id, Option<(Id, Option<&Line>)>> = starts.iter().map(|s| (*s, None)).collect();
    let mut open: VecDeque<Id> = starts.into();
    while let Some(at) = open.pop_front() {
        for (to, line) in ways.get(&at).into_iter().flatten() {
            if !over.contains_key(to) {
                over.insert(*to, Some((at, *line)));
                open.push_back(*to);
            }
        }
    }
    let mut lines = Vec::new();
    let mut node = node;
    while let Some((before, line)) = over.get(&node)? {
        lines.extend(line.map(|line| (node, line)));
        node = *before;
    }
    Some(lines)
}

/// The highest id in use; ids are unique across all elements of a grid.
pub(crate) fn highest_id(model: &Model) -> Id {
    let nodes = model.nodes.iter().map(|e| e.id);
    let branches = model.lines.iter().map(|e| e.id).chain(model.links.iter().map(|e| e.id));
    let units = model.loads.iter().chain(&model.generators).map(|e| e.id);
    let others = model.transformers.iter().map(|e| e.id).chain(model.sources.iter().map(|e| e.id));
    let rest = model.shunts.iter().map(|e| e.id).chain(model.regulators.iter().map(|e| e.id));
    let measured = model.measurements.iter().map(gridflow::model::Measurement::id);
    nodes.chain(branches).chain(units).chain(others).chain(rest).chain(measured).max().unwrap_or(0)
}
