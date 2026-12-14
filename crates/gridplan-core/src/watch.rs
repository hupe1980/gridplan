//! Which voltages and loadings decide a street, as linear functions of its homes' power.
//!
//! A year has hundreds of moments and few of them matter. The derivatives of the power flow
//! ([`gridflow::Sensitivities`]) rank them; what is judged is the full power flow of the moments
//! predicted worst.

use crate::connect::{Connection, with_power};
use gridflow::model::Side;
use gridflow::{Error, Grid, Id, Model, Options, SensitivityOptions, SitePhase, Symmetry, Terminal};
use std::collections::{BTreeMap, BTreeSet};

const PHASES: [Terminal; 3] = [Terminal::A, Terminal::B, Terminal::C];
/// One value stands for another if it reacts at least as strongly to every home, up to this
/// share of its strongest reaction.
const ALIKE: f64 = 0.05;
/// Power per home at the working point, on the phase looked at and on the others, in W. The
/// difference makes the conductor of that phase the one whose loading is reported.
const POWER_W: [f64; 2] = [200.0, 50.0];

/// What a watch predicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A phase voltage, relative to the rated one.
    Voltage,
    /// The loading of a conductor, relative to what it may carry; negative when fed backwards.
    Loading,
}

/// A value as a linear function of the homes' power.
#[derive(Clone, Debug)]
pub(crate) struct Watch {
    pub kind: Kind,
    /// The value without any home or solar system.
    pub base: f64,
    /// Its change per watt and var of every connection, phase by phase.
    pub p: Vec<f64>,
    pub q: Vec<f64>,
}

/// The busbar behind a regulated transformer.
#[derive(Clone, Debug)]
pub(crate) struct Busbar {
    /// The three phase voltages.
    pub phases: [Watch; 3],
    /// The band the regulator leaves alone.
    band: [f32; 2],
    /// Voltage at every position relative to the one at the working point, the middle first.
    positions: Vec<f32>,
}

impl Busbar {
    /// By what the regulator multiplies a voltage: the position nearest the middle that brings
    /// it into the band, or the last one.
    pub fn scale(&self, voltage: f32) -> f32 {
        let outside =
            |scale: &f32| (self.band[0] - voltage * scale).max(voltage * scale - self.band[1]).max(0.0);
        self.positions.iter().copied().min_by(|a, b| outside(a).total_cmp(&outside(b))).unwrap_or(1.0)
    }
}

/// The values that can be the lowest, the highest or the most loaded of the street. Loadings are
/// relative to what a branch may carry, `allowed`, so that the most loaded is the nearest its limit.
pub(crate) fn watches(
    model: &Model,
    connections: &[Connection],
    judged: &BTreeSet<Id>,
    allowed: &dyn Fn(Id) -> f64,
) -> Result<(Vec<Watch>, Option<Busbar>), Error> {
    let regulated = model.regulators.iter().find(|r| r.status).and_then(|regulator| {
        let transformer = model.transformers.iter().find(|t| t.id == regulator.transformer)?;
        let node = if regulator.side == Side::From { transformer.from } else { transformer.to };
        Some((regulator, transformer, transformer.tap?, node))
    });
    let mut bars: Vec<Watch> = Vec::new();
    let mut position = 0;
    let mut rated_busbar = 1.0;
    let width = connections.len() * 3;
    let mut order: Vec<Id> = Vec::new();
    let mut voltages: Vec<Vec<Watch>> = vec![Vec::new(); 3];
    let mut loadings: Vec<Vec<Watch>> = vec![Vec::new(); 3];
    for (phase, terminal) in PHASES.iter().enumerate() {
        let at = |c: &Connection| c.phases.contains(&phase);
        let sites: BTreeSet<Id> = connections.iter().filter(|c| at(c)).map(|c| c.node).collect();
        if sites.is_empty() {
            continue;
        }
        let options = SensitivityOptions {
            nodes: Some(sites.into_iter().collect()),
            phase: SitePhase::One(*terminal),
            transformers: Some(Vec::new()),
            solve: Options { symmetry: Symmetry::Asymmetric, ..Options::default() },
        };
        // Fixed loads the street cannot carry are a broken future, found when it is judged.
        let with =
            |fixed| Grid::new(working_point(model, connections, phase, fixed))?.sensitivities(&options);
        let found = with(true).or_else(|_| with(false))?;
        let columns: Vec<(usize, usize)> = connections
            .iter()
            .enumerate()
            .filter(|(_, c)| at(c))
            .filter_map(|(index, c)| Some((index * 3 + phase, found.column(c.node, Some(*terminal))?)))
            .collect();
        let fill = |watch: &mut Watch, (p, q): (&[f64], &[f64]), (rows, row): (usize, usize), by: f64| {
            for (to, from) in &columns {
                watch.p[*to] = p[from * rows + row] / by;
                watch.q[*to] = q[from * rows + row] / by;
                // Every phase is added once, at about the power it has at the working point.
                watch.base -= watch.p[*to] * POWER_W[0] * f64::from(connections[to / 3].homes);
            }
        };
        let empty = |kind, base| Watch { kind, base, p: vec![0.0; width], q: vec![0.0; width] };
        let nodes = found.solution.nodes();
        let rated: BTreeMap<Id, f64> = (0..nodes.len()).map(|r| (nodes.node[r], nodes.base[r])).collect();
        position = found.solution.regulators().tap.first().copied().unwrap_or(0);
        let mut nth = [0; 3];
        for row in 0..found.rows() {
            let of = PHASES.iter().position(|t| *t == found.terminal[row]);
            let Some(of) = of.filter(|_| judged.contains(&found.node[row])) else { continue };
            let rated = rated.get(&found.node[row]).copied().unwrap_or(f64::NAN);
            if voltages[of].len() == nth[of] {
                voltages[of].push(empty(Kind::Voltage, 0.0));
            }
            if of == 0 && phase == 0 {
                order.push(found.node[row]);
            }
            if of == phase {
                voltages[of][nth[of]].base += found.u[row] / rated;
            }
            let from = (found.du_dp.as_slice(), found.du_dq.as_slice());
            fill(&mut voltages[of][nth[of]], from, (found.rows(), row), rated);
            nth[of] += 1;
        }
        for row in (0..found.branches()).filter(|row| !found.loading[*row].is_nan()) {
            let limit = allowed(found.branch[row]);
            let mut watch = empty(Kind::Loading, found.loading[row] / limit);
            let from = (found.dloading_dp.as_slice(), found.dloading_dq.as_slice());
            fill(&mut watch, from, (found.branches(), row), limit);
            loadings[phase].push(watch);
        }
    }
    // Every phase's voltages are in the same order of nodes.
    if let Some((_, _, _, node)) = regulated {
        rated_busbar = model.nodes.iter().find(|n| n.id == node).map_or(1.0, |n| n.u_rated.0);
        let row = order.iter().position(|n| *n == node);
        bars = voltages.iter().filter_map(|of| of.get(row?).cloned()).collect();
    }
    let busbar =
        regulated.zip(<[Watch; 3]>::try_from(bars).ok()).map(|((regulator, transformer, tap, _), phases)| {
            let (set, half) = (regulator.u_set.0 / rated_busbar, regulator.u_band.0 / rated_busbar / 2.0);
            // More turns on the controlled side raise its voltage, more on the other side lower it.
            let tapped = if tap.side == Side::From { transformer.u1.0 } else { transformer.u2.0 };
            let turns = |pos: i32| {
                let turns = 1.0 + tap.shift_at(pos) / tapped;
                if tap.side == regulator.side { turns } else { 1.0 / turns }
            };
            let mut positions: Vec<i32> = (tap.min.min(tap.max)..=tap.max.max(tap.min)).collect();
            positions.sort_by_key(|pos| (pos - tap.pos).abs());
            Busbar {
                phases,
                band: [(set - half) as f32, (set + half) as f32],
                positions: positions.iter().map(|pos| (turns(*pos) / turns(position)) as f32).collect(),
            }
        });
    Ok((voltages.into_iter().chain(loadings).flat_map(strongest).collect(), busbar))
}

/// The grid, with its fixed loads or without, and a little power at every home, most of it on one phase.
fn working_point(model: &Model, connections: &[Connection], phase: usize, fixed: bool) -> Model {
    let mut point = model.clone();
    point.loads.retain(|l| fixed && connections.iter().all(|c| c.load != l.id));
    for connection in connections {
        let Some(load) = model.loads.iter().find(|l| l.id == connection.load) else { continue };
        let power = |p: &usize| POWER_W[usize::from(*p != phase)] * f64::from(connection.homes);
        let power: Vec<f64> = connection.phases.iter().map(power).collect();
        point.loads.push(with_power(load, power, vec![0.0; connection.phases.len()]));
    }
    point
}

/// Drops what another value stands for.
fn strongest(mut all: Vec<Watch>) -> Vec<Watch> {
    let strength = |w: &Watch| w.p.iter().map(|x| x.abs()).sum::<f64>();
    all.sort_by(|a, b| strength(b).total_cmp(&strength(a)));
    let mut kept: Vec<Watch> = Vec::new();
    for watch in all {
        let stands_for = |other: &Watch| {
            let slack = ALIKE * other.p.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            other.p.iter().zip(&watch.p).all(|(o, w)| {
                let w = if *o < 0.0 { -w } else { *w };
                w <= o.abs() + slack && w >= -slack
            })
        };
        if strength(&watch) > 0.0 && !kept.iter().any(stands_for) {
            kept.push(watch);
        }
    }
    kept
}
