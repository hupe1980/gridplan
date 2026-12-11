//! The voltage along the street at one moment.

use crate::judge::Moment;
use crate::{Finding, Street, Study};
use gridflow::model::{Line, MatrixParameters};
use gridflow::{Id, Model, Terminal};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The voltages of a street at one moment, in the order a planner draws them: over the way from
/// the substation.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Profile {
    /// Every low-voltage node.
    pub nodes: Vec<Way>,
    /// Whether distances are metres. Otherwise they are ohm, because the grid does not say how
    /// long all its lines are; with one type of cable both are proportional.
    pub metres: bool,
    /// The closed lines and links between them.
    pub lines: Vec<[Id; 2]>,
}

/// A node on the way from the substation.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Way {
    /// The node.
    pub node: Id,
    /// The node before it; `None` at the substation.
    pub before: Option<Id>,
    /// The way from the substation, in metres or ohm.
    pub distance: f64,
    /// Voltage of the phases a to c, relative to the rated one; `None` for a phase not there.
    pub voltage: [Option<f64>; 3],
}

/// The voltage along the street at one moment of a finding. `None` if the study has no such year
/// or the moment has no solution.
pub fn profile(street: &Street, study: &Study, finding: &Finding, at: Moment) -> Option<Profile> {
    let mut voltages: BTreeMap<Id, [Option<f64>; 3]> = BTreeMap::new();
    for (node, phase, value) in crate::judge::voltages(street, study, finding.future, finding.year, at)? {
        let phase = [Terminal::A, Terminal::B, Terminal::C].iter().position(|p| *p == phase)?;
        voltages.entry(node).or_default()[phase] = Some(value);
    }
    let known = |id: &Id| voltages.contains_key(id);
    let (ways, metres) = ways(&street.model, &street.twins);
    let mut nodes: Vec<Way> = Vec::new();
    let mut seen: BTreeSet<Id> = BTreeSet::new();
    let mut open: VecDeque<(Id, Option<Id>, f64)> =
        crate::fix::busbars(&street.model).into_iter().map(|bar| (bar, None, 0.0)).collect();
    while let Some((node, before, distance)) = open.pop_front() {
        let Some(voltage) = voltages.get(&node).copied().filter(|_| seen.insert(node)) else { continue };
        nodes.push(Way { node, before, distance, voltage });
        for (from, to, length) in &ways {
            if *from == node {
                open.push_back((*to, Some(node), distance + length));
            } else if *to == node {
                open.push_back((*from, Some(node), distance + length));
            }
        }
    }
    let lines = ways.iter().filter(|(from, to, _)| known(from) && known(to)).map(|w| [w.0, w.1]).collect();
    Some(Profile { nodes, metres, lines })
}

/// The closed lines and links without added second cables, each with its metres if all lines
/// have them, or else its resistance in ohm, and which of the two it is.
fn ways(model: &Model, twins: &BTreeSet<Id>) -> (Vec<(Id, Id, f64)>, bool) {
    let lines = || model.lines.iter().filter(|l| l.from_status && l.to_status && !twins.contains(&l.id));
    let metres = lines().all(|l| l.length.is_some());
    let long = measure(model, twins);
    let links = model.links.iter().filter(|l| l.from_status && l.to_status).map(|l| (l.from, l.to, 0.0));
    (lines().map(|l| (l.from, l.to, long(l))).chain(links).collect(), metres)
}

/// How long a line is: in metres if all closed lines but `twins` have them, or else in ohm.
pub(crate) fn measure(model: &Model, twins: &BTreeSet<Id>) -> impl Fn(&Line) -> f64 + use<> {
    let mut lines = model.lines.iter().filter(|l| l.from_status && l.to_status && !twins.contains(&l.id));
    let metres = lines.all(|l| l.length.is_some());
    let ohm = |l: &Line| {
        // Self less mutual resistance is the positive-sequence one.
        let of_matrix = |m: &MatrixParameters| Some(m.r_ohm.first()?.first()? - m.r_ohm.first()?.get(1)?);
        l.sequence.as_ref().map(|s| s.r1.0).or_else(|| of_matrix(l.matrix.as_ref()?)).unwrap_or(0.0)
    };
    move |l| l.length.filter(|_| metres).map_or_else(|| ohm(l), |length| length.0)
}
