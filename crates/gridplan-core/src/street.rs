//! The street: which homes hang where, taken from a grid.

use crate::connect::{Connection, have, phases_of, total_w, with_power};
use crate::fix::{Fix, Stop};
use crate::judge::Finding;
use crate::price::Work;
use crate::problem::{Problem, Text, grid as of_grid, printable, refused, text};
use crate::study::{Device, Study};
use crate::watch::{Busbar, Watch};
use gridflow::model::{Impedance, Load};
use gridflow::units::Ohms;
use gridflow::{FourWire, Grid, Id, Limits, Model, Options, Symmetry};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Most elements in a grid.
pub const MAX_ELEMENTS: usize = 5_000;
/// Rated voltages below this are low voltage (IEC 60038).
const LOW_VOLTAGE_V: f64 = 1_000.0;

/// What the rules of a fix come to in a street, from its first futures.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    /// The nodes to which second cables lead, one for each feeder that needs one.
    #[serde(default)]
    pub cables: Vec<Id>,
    /// The year in which house connections are turned onto other phases, once.
    #[serde(default)]
    pub turn: Option<u16>,
}

/// A grid read as a street.
#[derive(Clone, Debug)]
pub struct Street {
    pub(crate) model: Model,
    pub(crate) grid: Grid,
    /// The loads that are homes and the solar systems of the grid file, by id.
    pub connections: Vec<Connection>,
    /// Number of feeders: the parts left when the substation's busbar is taken out.
    pub feeders: usize,
    /// The feeder of a node, named by its first node.
    pub(crate) feeder: BTreeMap<Id, Id>,
    /// The feeder of a line.
    pub(crate) lines: BTreeMap<Id, Id>,
    /// Lines without a rating; their loading cannot be judged.
    pub unrated: Vec<Id>,
    /// Lines whose zero-sequence impedance follows from the stated neutral.
    pub filled: Vec<Id>,
    /// What looks implausible in the grid.
    pub hints: Vec<crate::Hint>,
    /// The names the export gives the elements, by id; empty for gridflow's JSON.
    pub names: BTreeMap<Id, String>,
    /// Low-voltage nodes, whose voltage is judged.
    pub judged: BTreeSet<Id>,
    /// Whether controllable devices are limited.
    pub(crate) limited: bool,
    /// What the rules of its fix came to.
    pub rules: Rules,
    /// Lines that double another one.
    pub(crate) twins: BTreeSet<Id>,
    /// The same street with each fix of the study, before its rules came to anything; or
    /// why the fix does nothing here.
    pub(crate) fixed: Vec<Result<Street, Text>>,
    /// The values that decide, used only to choose moments.
    pub(crate) watches: Vec<Watch>,
    /// The busbar of a regulated transformer.
    pub(crate) busbar: Option<Busbar>,
    /// The generator that stands for the new solar systems of each connection, when they set
    /// their reactive power by Q(U); `None` for a solar system of the grid file.
    pub(crate) inverters: Vec<Option<Id>>,
}

impl Street {
    /// What has to be built for a fix, from the street with it.
    pub(crate) fn work(&self, fix: &Fix) -> Work {
        let twins = self.model.lines.iter().filter(|l| self.twins.contains(&l.id));
        let metres: Option<Vec<f64>> = twins.map(|l| l.length.map(|m| m.0)).collect();
        let new = fix.changes_transformer();
        let mut closed = self.model.transformers.iter().filter(|t| t.from_status && t.to_status);
        Work {
            cable: !self.twins.is_empty(),
            cable_to: fix.second_cable_to.iter().chain(&self.rules.cables).copied().collect(),
            cable_m: metres.filter(|all| !all.is_empty()).map(|all| all.iter().sum::<f64>().round()),
            transformer_kva: closed.next().filter(|_| new).map(|t| t.sn.0 / 1e3),
            regulated: fix.regulated_voltage.is_some(),
            turned: None,
        }
    }

    /// Whether the street has a neutral of its own, so that voltages are judged against it.
    pub fn four_wire(&self) -> bool {
        self.model.nodes.iter().any(|n| n.terminals.contains(&gridflow::Terminal::N))
    }

    /// Reads a grid in gridflow's JSON format for a study.
    ///
    /// # Errors
    /// Every problem found in the grid, or in the study's statements about it.
    pub fn new(grid_json: &str, study: &Study) -> Result<Street, Vec<Problem>> {
        let limits = Limits {
            bytes: crate::study::MAX_FILE_BYTES as usize,
            elements: MAX_ELEMENTS,
            ..Limits::default()
        };
        let grid = Grid::from_json_with(grid_json, &limits).map_err(|e| refused(&e))?;
        let mut model = grid.model().clone();
        let filled = fill_zero_sequence(&mut model, study)?;
        let mut street = Street { filled, ..Street::read(model, study)? };
        let mut problems = Vec::new();
        for fix in &study.fix {
            match street.with(fix, study, &Rules::default()) {
                Ok(fixed) => street.fixed.push(Ok(fixed)),
                Err(Stop::Nothing(why)) => street.fixed.push(Err(why)),
                Err(Stop::Wrong(found)) => problems.extend(found),
            }
        }
        for request in study.request.iter().filter(|r| !street.judged.contains(&r.node)) {
            let name = printable(&request.name);
            problems.push(Problem::new(
                text!("request \"{name}\"", "Anfrage „{name}“"),
                Text::new(
                    "node is no low-voltage node of the grid",
                    "node ist kein Niederspannungsknoten des Netzes.",
                ),
            ));
        }
        if problems.is_empty() { Ok(street) } else { Err(problems) }
    }

    /// The street with a fix whose rules came to `rules`.
    fn with(&self, fix: &Fix, study: &Study, rules: &Rules) -> Result<Street, Stop> {
        let (model, twins) = crate::fix::apply(fix, &self.model, &study.sizes(), &rules.cables)?;
        let mut fixed = Street::read(model, study).map_err(Stop::Wrong)?;
        fixed.unrated.retain(|line| !twins.contains(line));
        let (rules, filled) = (rules.clone(), self.filled.clone());
        Ok(Street { limited: fix.limit_14a, rules, twins, filled, ..fixed })
    }

    /// The street with a fix of the study, by its place there, whose rules came to `rules` before.
    ///
    /// # Errors
    /// No such fix or node.
    pub fn with_fix(&self, study: &Study, index: usize, rules: &Rules) -> Result<Street, Vec<Problem>> {
        let none = || vec![Problem::new("fix", Text::new("no such fix", "Diese Maßnahme gibt es nicht."))];
        self.with(study.fix.get(index).ok_or_else(none)?, study, rules).map_err(|stop| match stop {
            Stop::Wrong(problems) => problems,
            Stop::Nothing(why) => vec![Problem::new("fix", why)],
        })
    }

    /// The nodes to which second cables lead by the rule of a fix: to the stated share of every
    /// feeder that needs one. `found` are futures of the street with the rest of the fix.
    pub(crate) fn needed(&self, study: &Study, share: f64, found: &[Finding]) -> Vec<Id> {
        let futures = found.iter().map(|f| f.future).collect::<BTreeSet<_>>().len();
        let enough = study.accept / 2.0 * futures as f64;
        // Devices only arrive, so the last year asks most. A street that cannot carry it at all
        // does not say where, and an earlier year has to.
        let of_year = |year: &u16| -> Vec<&BTreeSet<Id>> {
            let breaks = |f: &&Finding| f.year == *year && !f.feeders.is_empty();
            found.iter().filter(breaks).map(|f| &f.feeders).collect()
        };
        let mut open =
            study.years.iter().rev().map(of_year).find(|open| !open.is_empty()).unwrap_or_default();
        let mut chosen: BTreeSet<Id> = BTreeSet::new();
        while open.len() as f64 > enough {
            let mut counts: BTreeMap<Id, usize> = BTreeMap::new();
            let without = open.iter().flat_map(|feeders| feeders.difference(&chosen));
            without.for_each(|feeder| *counts.entry(*feeder).or_default() += 1);
            // The first among equals.
            let Some((feeder, _)) = counts.into_iter().rev().max_by_key(|(_, count)| *count) else { break };
            chosen.insert(feeder);
            open.retain(|feeders| !feeders.is_subset(&chosen));
        }
        let end = |feeder: &Id| {
            let homes = self.connections.iter().filter(|c| self.feeder.get(&c.node) == Some(feeder));
            crate::fix::end(&self.model, &homes.map(|c| c.node).collect::<Vec<_>>(), share)
        };
        chosen.iter().filter_map(end).collect()
    }

    pub(crate) fn read(model: Model, study: &Study) -> Result<Street, Vec<Problem>> {
        let model = four_wired(model, study)?;
        let net = Net::of(&model);
        let judged: BTreeSet<Id> =
            model.nodes.iter().filter(|n| n.u_rated.0 < LOW_VOLTAGE_V).map(|n| n.id).collect();

        let connections = crate::connect::connections(&model, study, &judged, &net.supplied)?;
        let inverters = inverters(&model, &connections, study);
        let used = used(&model, &connections, &inverters, study);
        let grid = Grid::new(used.clone()).map_err(|e| refused(&e))?;
        // Without loads the power flow always has a solution, so what fails here is missing data.
        let empty = Grid::new(Model { loads: Vec::new(), ..used.clone() });
        let unbalanced = Options { symmetry: Symmetry::Asymmetric, ..Options::default() };
        let solved = empty.and_then(|g| g.solve(&unbalanced)).map_err(|e| refused(&e))?;
        let unloaded = unloaded(&solved, &judged);
        let hints = crate::hint::hints(&model, &judged, unloaded, &connections, study);
        let (watches, busbar) = crate::watch::watches(&used, &connections, &judged, &|branch| {
            crate::judge::allowed(&model, study, branch)
        })
        .map_err(|e| {
            // A street that cannot carry a few hundred watts per home mostly has a slip in its data.
            let hints = hints.iter().map(|h| {
                let elements = &h.elements;
                Problem::new(text!("grid, {elements:?}", "Netz, {elements:?}"), h.text.clone())
            });
            hints.chain(refused(&e)).collect::<Vec<_>>()
        })?;
        let unrated = model.lines.iter().filter(|l| l.i_rated.is_none()).map(|l| l.id).collect();
        let feeder_of =
            |l: &gridflow::model::Line| net.feeders.get(&l.to).or_else(|| net.feeders.get(&l.from));
        let lines = model.lines.iter().filter_map(|l| Some((l.id, *feeder_of(l)?))).collect();
        Ok(Street {
            model,
            grid,
            connections,
            lines,
            feeders: net.feeders.values().collect::<BTreeSet<_>>().len(),
            feeder: net.feeders,
            unrated,
            filled: Vec::new(),
            hints,
            names: BTreeMap::new(),
            judged,
            limited: false,
            rules: Rules::default(),
            twins: BTreeSet::new(),
            fixed: Vec::new(),
            watches,
            busbar,
            inverters,
        })
    }

    /// The loads and generators the study lists as fixed.
    pub(crate) fn constant(&self, study: &Study) -> Vec<crate::Constant> {
        let listed = |l: &&Load| l.status && study.homes.fixed.contains(&l.id);
        let each = |l: &Load, sign: f64| crate::Constant { id: l.id, kw: sign * total_w(l) / 1e3 };
        let loads = self.model.loads.iter().filter(listed).map(|l| each(l, 1.0));
        loads.chain(self.model.generators.iter().filter(listed).map(|g| each(g, -1.0))).collect()
    }

    /// Homes in the street.
    pub fn homes(&self) -> u32 {
        self.connections.iter().map(|c| c.homes).sum()
    }

    /// Solar systems the grid file has.
    pub fn roofs(&self) -> u32 {
        self.connections.iter().filter(|c| c.roof.is_some()).count() as u32
    }

    /// Homes that have a device today: those the study lists and those with a solar system of
    /// the grid file.
    pub fn have(&self, device: Device) -> u32 {
        have(&self.connections, device)
    }

    /// The share of the homes without a device today that have one in a year, so that all homes
    /// together reach the share the study states.
    pub(crate) fn share(&self, study: &Study, device: Device, year: u16) -> f64 {
        let (homes, have) = (f64::from(self.homes()), f64::from(self.have(device)));
        let missing = study.share(device, year) * homes - have;
        if homes > have { (missing / (homes - have)).clamp(0.0, 1.0) } else { 0.0 }
    }
}

/// The grid as it is calculated: solar systems are loads whose power changes and is negative, and
/// new ones that set their reactive power by Q(U) are generators, switched on where there are any.
fn used(model: &Model, connections: &[Connection], inverters: &[Option<Id>], study: &Study) -> Model {
    let mut used = model.clone();
    let is_roof = |id: Id| connections.iter().any(|c| c.load == id && c.roof.is_some());
    let (roofs, others) = used.generators.into_iter().partition(|g| is_roof(g.id));
    let roofs: Vec<Load> = roofs;
    used.generators = others;
    used.loads.extend(
        roofs.iter().map(|g| with_power(g, vec![0.0; phases_of(g).len()], vec![0.0; phases_of(g).len()])),
    );
    let ids = connections.iter().zip(inverters).filter_map(|(c, id)| Some((c, (*id)?)));
    used.generators.extend(ids.map(|(c, id)| inverter(c, id, study, 1.0)));
    used
}

/// An id for the inverter of every home connection when new solar systems follow Q(U): after
/// every element of the grid.
fn inverters(model: &Model, connections: &[Connection], study: &Study) -> Vec<Option<Id>> {
    let q_u = study.reactive.as_ref().is_some_and(|r| r.curve == crate::study::Curve::QU);
    let mut next = crate::fix::highest_id(model);
    let mut id = || {
        next += 1;
        next
    };
    connections.iter().map(|c| (q_u && c.roof.is_none()).then(&mut id)).collect()
}

/// The new solar systems of a connection as one generator with the Q(U) characteristic of
/// VDE-AR-N 4105:2026-03 §5.7.2.4, Fig. 7, with `kva` rated: its reactive power at either end is
/// that of the study's cos φ at rated power. Its active power is set per moment.
pub(crate) fn inverter(connection: &Connection, id: Id, study: &Study, kva: f64) -> Load {
    let cos = study.reactive.as_ref().map_or(1.0, |r| r.solar);
    let sn = kva * 1e3;
    let phases: Vec<gridflow::Terminal> =
        connection.phases.iter().map(|p| crate::connect::TERMINALS[*p]).collect();
    let control = gridflow::model::Control::Vde4105Qu {
        // A cos φ of 1 still needs a limit above 0; it stays negligible.
        q_max_var: sn * (1.0 - cos * cos).sqrt().max(1e-6),
        watt_priority: false,
    };
    Load::new(id, connection.node, gridflow::units::Watts(0.0), gridflow::units::Vars(0.0))
        .on(&phases)
        .controlled(gridflow::units::VoltAmperes(sn), control)
}

/// The street four-wire if the study states its earthing: every low-voltage cable with a neutral of
/// the stated size, earthed at the transformer, solidly unless stated, and through the stated
/// resistance at every home, over earth of 100 Ω·m unless stated. A street that is four-wire already stays as it is.
fn four_wired(model: Model, study: &Study) -> Result<Model, Vec<Problem>> {
    let (Some(earthing), Some(cable)) = (&study.earthing, &study.cable) else {
        return Ok(model);
    };
    // gridflow builds the nodes at or below 1 kV four-wire (IEC 60038).
    let low: BTreeSet<Id> =
        model.nodes.iter().filter(|n| n.u_rated.0 <= LOW_VOLTAGE_V).map(|n| n.id).collect();
    let mut options = FourWire::new(Some(Impedance::new(Ohms(earthing.customer_ohm), Ohms(0.0))));
    if let Some(ohm) = earthing.transformer_ohm {
        options = options.substation(Impedance::new(Ohms(ohm), Ohms(0.0)));
    }
    if let Some(rho) = earthing.earth_ohm_m {
        options = options.earth_resistivity(rho);
    }
    for line in &model.lines {
        if line.sequence.is_some() && low.contains(&line.from) && low.contains(&line.to) {
            options = options.neutral(line.id, cable.neutral);
        }
    }
    let grid = Grid::new(model).map_err(|e| refused(&e))?;
    let four = grid.four_wire(&options).map_err(|e| refused(&e))?;
    Ok(four.model().clone())
}

/// Fills in the zero-sequence impedances a grid file does not give from the neutral the study
/// states, after IEC 60909-2 for a multicore cable with return through the fourth conductor.
fn fill_zero_sequence(model: &mut Model, study: &Study) -> Result<Vec<Id>, Vec<Problem>> {
    let lines = model.lines.iter_mut().filter_map(|l| Some((l.id, l.sequence.as_mut()?)));
    let missing: Vec<_> = lines.filter(|(_, s)| s.r0.is_none() || s.x0.is_none()).collect();
    let ids: Vec<Id> = missing.iter().map(|(id, _)| *id).collect();
    if let Some(cable) = &study.cable {
        for (_, s) in missing {
            s.r0 = s.r0.or(Some(Ohms(s.r1.0 * (1.0 + 3.0 / cable.neutral))));
            s.x0 = s.x0.or(Some(Ohms(s.x1.0 * 4.0)));
        }
    } else if let Some(first) = ids.first() {
        let (count, [en, de]) = (ids.len(), crate::starter::CABLE);
        return Err(vec![Problem::new(
            of_grid(),
            text!(
                "{count} cables have no zero-sequence impedance, {first} the first of them; one-phase loads need it. \
                 If you know the neutral, state it in the study:\n\n{en}",
                "{count} Kabel haben keine Nullimpedanz, {first} als erstes. Einphasige Lasten brauchen sie. \
                 Wenn du den Neutralleiter kennst, schreib ihn in die Studie:\n\n{de}"
            ),
        )]);
    }
    Ok(ids)
}

/// The lowest and the highest low voltage, relative to the rated one.
fn unloaded(solved: &gridflow::Solution, judged: &BTreeSet<Id>) -> [f64; 2] {
    let nodes = solved.nodes();
    let voltages = nodes.u_neutral_pu();
    let phase = |r: &usize| nodes.terminal[*r] != gridflow::Terminal::N;
    let low = (0..nodes.len()).filter(|r| phase(r) && judged.contains(&nodes.node[*r]) && voltages[*r] > 0.0);
    low.fold([f64::MAX, f64::MIN], |[a, b], r| [a.min(voltages[r]), b.max(voltages[r])])
}

type Ways = BTreeMap<Id, Vec<Id>>;

struct Net {
    supplied: BTreeSet<Id>,
    /// Every node of a feeder with the first node of it.
    feeders: BTreeMap<Id, Id>,
}

impl Net {
    fn of(model: &Model) -> Net {
        let mut ways = Ways::new();
        let mut join = |from: Id, to: Id, closed: bool| {
            if closed {
                ways.entry(from).or_default().push(to);
                ways.entry(to).or_default().push(from);
            }
        };
        model.lines.iter().for_each(|l| join(l.from, l.to, l.from_status && l.to_status));
        model.links.iter().for_each(|l| join(l.from, l.to, l.from_status && l.to_status));
        model.transformers.iter().for_each(|t| join(t.from, t.to, t.from_status && t.to_status));
        let sources: Vec<Id> = model.sources.iter().filter(|s| s.status).map(|s| s.node).collect();
        let supplied = reached(&ways, &sources, &BTreeSet::new());

        // Feeders start at the low-voltage side of the transformers, or at the source without one.
        let closed: Vec<_> = model.transformers.iter().filter(|t| t.from_status && t.to_status).collect();
        let busbars: Vec<Id> = if closed.is_empty() {
            sources
        } else {
            closed.iter().map(|t| if t.u1.0 < t.u2.0 { t.from } else { t.to }).collect()
        };
        let mut known: BTreeSet<Id> = closed.iter().flat_map(|t| [t.from, t.to]).collect();
        known.extend(&busbars);
        let mut feeders = BTreeMap::new();
        for start in busbars.iter().filter_map(|bar| ways.get(bar)).flatten() {
            if !known.contains(start) {
                let nodes = reached(&ways, &[*start], &known);
                feeders.extend(nodes.iter().map(|node| (*node, *start)));
                known.extend(nodes);
            }
        }
        Net { supplied, feeders }
    }
}

/// Every node reached from `starts` without entering `barred`.
fn reached(ways: &Ways, starts: &[Id], barred: &BTreeSet<Id>) -> BTreeSet<Id> {
    let mut seen: BTreeSet<Id> = starts.iter().copied().collect();
    let mut open: Vec<Id> = starts.to_vec();
    while let Some(node) = open.pop() {
        for next in ways.get(&node).into_iter().flatten() {
            if !barred.contains(next) && seen.insert(*next) {
                open.push(*next);
            }
        }
    }
    seen
}
