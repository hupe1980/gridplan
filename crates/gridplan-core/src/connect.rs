//! What hangs on a grid: homes behind loads, solar systems, and what is there today.

use crate::problem::{Problem, Text, grid, text};
use crate::study::{Device, Study};
use gridflow::model::{Connection as Wiring, Load, PowerSpec};
use gridflow::{Id, Model, Terminal};
use std::collections::{BTreeMap, BTreeSet};

/// Most homes in a street.
pub const MAX_HOMES: u32 = 1_000;

/// What draws power in a street and changes over the day: a load with the homes behind it, or a
/// solar system the grid file has.
#[derive(Clone, Debug)]
pub struct Connection {
    /// The load's or generator's id.
    pub load: Id,
    /// Its node.
    pub node: Id,
    /// Homes behind it; none behind a solar system.
    pub homes: u32,
    /// Homes that have each device today, in the order of [`Device::ALL`].
    pub known: [u32; 3],
    /// Homes whose solar system is one of the grid file.
    pub roofed: u32,
    /// Rated power in kW per phase of a solar system of the grid file.
    pub(crate) roof: Option<[f64; 3]>,
    /// The phases it is connected to, as indices 0 to 2, in the order of the grid file.
    pub phases: Vec<usize>,
}

/// The homes and solar systems of a grid, by id.
///
/// # Errors
/// Every load, generator and statement of the study that cannot be read as meant.
pub(crate) fn connections(
    model: &Model,
    study: &Study,
    judged: &BTreeSet<Id>,
    supplied: &BTreeSet<Id>,
) -> Result<Vec<Connection>, Vec<Problem>> {
    let mut problems = Vec::new();
    let known: BTreeSet<Id> = model.loads.iter().map(|l| l.id).collect();
    let mut counts = BTreeMap::new();
    for (key, count) in &study.homes.count {
        match key.parse::<Id>() {
            Ok(id) if known.contains(&id) => {
                counts.insert(id, *count);
            }
            _ => problems.push(Problem::new(format!("homes.count.{key}"), not_a_load(&known))),
        }
    }
    let generators: BTreeSet<Id> = model.generators.iter().map(|g| g.id).collect();
    for id in &study.homes.fixed {
        if !known.contains(id) && !generators.contains(id) {
            problems.push(Problem::new(format!("homes.fixed, {id}"), not_a_load(&known)));
        }
    }

    let mut connections = Vec::new();
    for load in model.loads.iter().filter(|l| l.status) {
        let id = load.id;
        let place = text!("grid, load {id}", "Netz, Last {id}");
        if !supplied.contains(&load.node) {
            problems.push(Problem::new(
                place,
                Text::new(
                    "has no closed way to a source; close a switch or remove the load",
                    "Hat keinen geschlossenen Weg zur Einspeisung. Schließ einen Schalter oder nimm die Last heraus.",
                ),
            ));
            continue;
        }
        if study.homes.fixed.contains(&load.id) {
            continue;
        }
        if load.connection != Wiring::Wye || load.control.is_some() {
            problems.push(Problem::new(
                place,
                Text::new(
                    "is no plain star-connected load; list it in homes.fixed",
                    "Ist keine einfache Last in Sternschaltung. Führ sie in homes.fixed auf.",
                ),
            ));
            continue;
        }
        if !judged.contains(&load.node) {
            problems.push(Problem::new(
                place,
                Text::new(
                    "is not in low voltage; list it in homes.fixed",
                    "Hängt nicht in der Niederspannung. Führ sie in homes.fixed auf.",
                ),
            ));
            continue;
        }
        let phases = phases_of(load);
        let homes = counts.get(&load.id).copied().unwrap_or(1);
        let (load, node) = (load.id, load.node);
        connections.push(Connection { load, node, homes, phases, known: [0; 3], roofed: 0, roof: None });
    }
    roofs(model, study, judged, supplied, &mut connections, &mut problems);
    place_known(study, &mut connections, &mut problems);
    if connections.iter().all(|c| c.homes == 0) && problems.is_empty() {
        problems.push(Problem::new(
            grid(),
            Text::new(
                "has no home; every load is one unless it is listed in homes.fixed",
                "Hat keinen Haushalt. Jede Last ist einer, wenn sie nicht in homes.fixed steht.",
            ),
        ));
    }
    let homes = connections.iter().fold(0_u32, |sum, c| sum.saturating_add(c.homes));
    if homes > MAX_HOMES {
        problems.push(Problem::new(
            "homes",
            text!(
                "{homes} homes; at most {MAX_HOMES} can be studied at once",
                "{homes} Haushalte. Höchstens {MAX_HOMES} lassen sich auf einmal untersuchen."
            ),
        ));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    // Fixed order, whatever the order in the file.
    connections.sort_by_key(|c| c.load);
    Ok(connections)
}

/// Adds the solar systems of the grid file.
fn roofs(
    model: &Model,
    study: &Study,
    judged: &BTreeSet<Id>,
    supplied: &BTreeSet<Id>,
    connections: &mut Vec<Connection>,
    problems: &mut Vec<Problem>,
) {
    let solar = |g: &&Load| g.status && judged.contains(&g.node) && !study.homes.fixed.contains(&g.id);
    for generator in model.generators.iter().filter(solar) {
        let id = generator.id;
        let place = text!("grid, generator {id}", "Netz, Erzeuger {id}");
        let phases = phases_of(generator);
        let roof = roof(generator, &phases);
        if !supplied.contains(&generator.node) {
            problems.push(Problem::new(place, Text::new(
                    "has no closed way to a source; close a switch or remove it",
                    "Hat keinen geschlossenen Weg zur Einspeisung. Schließ einen Schalter oder nimm ihn heraus.",
                )));
        } else if let Some(roof) = roof {
            // One home at its node has this system and gets no other.
            let homes = connections.iter_mut().filter(|c| c.node == generator.node);
            if let Some(home) = homes.into_iter().find(|c| c.roofed < c.homes) {
                home.roofed += 1;
            }
            let (load, node) = (generator.id, generator.node);
            let roof = Some(roof);
            connections.push(Connection { load, node, homes: 0, phases, known: [0; 3], roofed: 0, roof });
        } else {
            problems.push(Problem::new(
                place,
                Text::new(
                    "is no plain star-connected solar system; list it in homes.fixed to keep its power at all times",
                    "Ist keine einfache Solaranlage in Sternschaltung. In homes.fixed behält er immer seine Leistung.",
                ),
            ));
        }
    }
}

/// Homes behind some connections that have a device today.
pub(crate) fn have(connections: &[Connection], device: Device) -> u32 {
    let roofed = |c: &Connection| if device == Device::Solar { c.roofed } else { 0 };
    connections.iter().map(|c| c.known[device as usize] + roofed(c)).sum()
}

/// The power of a load on all phases, in W.
pub(crate) fn total_w(load: &Load) -> f64 {
    match &load.p {
        PowerSpec::Total(p) => *p,
        PowerSpec::PerPhase(each) => each.iter().sum(),
    }
}

pub(crate) fn large_loads(model: &Model, connections: &[Connection], study: &Study) -> Vec<Id> {
    let homes = model.loads.iter().filter(|l| connections.iter().any(|c| c.load == l.id));
    let mut loads: Vec<(f64, Id)> = homes.map(|l| (total_w(l), l.id)).filter(|(p, _)| *p > 0.0).collect();
    loads.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some((median, _)) = loads.get(loads.len() / 2).copied() else { return Vec::new() };
    let said = |id: &Id| study.homes.count.contains_key(&id.to_string());
    let mut large: Vec<Id> =
        loads.into_iter().filter(|(p, id)| *p > 3.0 * median && !said(id)).map(|(_, id)| id).collect();
    large.sort_unstable();
    large
}

/// Gives the homes the devices the study lists for them.
fn place_known(study: &Study, connections: &mut [Connection], problems: &mut Vec<Problem>) {
    for device in Device::ALL {
        for id in study.homes.known.of(device) {
            let place = format!("homes.known.{}, {id}", device.key());
            match connections.iter_mut().find(|c| c.load == *id && c.homes > 0) {
                None => problems.push(Problem::new(
                    place,
                    Text::new("is no load with homes", "Ist keine Last mit Haushalten."),
                )),
                Some(c) => {
                    c.known[device as usize] += 1;
                    let taken = c.known[device as usize] + if device == Device::Solar { c.roofed } else { 0 };
                    if taken > c.homes {
                        problems.push(Problem::new(
                            place,
                            Text::new(
                                "is listed for more homes than it has; a solar system of the grid file counts already",
                                "Steht für mehr Haushalte da, als die Last hat. Eine Solaranlage der Netzdatei zählt schon mit.",
                            ),
                        ));
                    }
                }
            }
        }
    }
}

/// The rated power in kW per phase of a generator that can be a solar system.
fn roof(generator: &Load, phases: &[usize]) -> Option<[f64; 3]> {
    let mut kw = [0.0; 3];
    match &generator.p {
        PowerSpec::Total(p) => phases.iter().for_each(|k| kw[*k] = p / phases.len() as f64 / 1e3),
        PowerSpec::PerPhase(each) => phases.iter().zip(each).for_each(|(k, p)| kw[*k] = p / 1e3),
    }
    let plain = generator.connection == Wiring::Wye && generator.control.is_none();
    (plain && kw.iter().all(|p| *p >= 0.0)).then_some(kw)
}

fn not_a_load(known: &BTreeSet<Id>) -> Text {
    let some: Vec<String> = known.iter().take(5).map(ToString::to_string).collect();
    let some = some.join(", ") + if known.len() > 5 { ", …" } else { "" };
    text!(
        "is no load of the grid; its loads are {some}",
        "Ist keine Last des Netzes. Dessen Lasten sind {some}."
    )
}

/// The phases by their index.
pub(crate) const TERMINALS: [Terminal; 3] = [Terminal::A, Terminal::B, Terminal::C];

/// The phases of a load as indices, in the order its powers are given.
pub(crate) fn phases_of(load: &Load) -> Vec<usize> {
    let index = |t: &Terminal| match t {
        Terminal::A => Some(0),
        Terminal::B => Some(1),
        Terminal::C => Some(2),
        Terminal::N => None,
    };
    load.phases.as_ref().map_or_else(|| vec![0, 1, 2], |list| list.iter().filter_map(index).collect())
}

/// The load with the given power per phase of `phases`.
pub(crate) fn with_power(load: &Load, p: Vec<f64>, q: Vec<f64>) -> Load {
    Load { p: PowerSpec::PerPhase(p), q: PowerSpec::PerPhase(q), ..load.clone() }
}
