//! Judging futures: which moments load the street most, and what the power flow says there.

use crate::connect::{Connection, with_power};
use crate::home::{COLD_DAYS, DAY, Home, STEP_MINUTES, STEPS, TAN_PHI, sunny};
use crate::street::Street;
use crate::study::{Device, Study};
use crate::watch::{Kind, Watch};
use gridflow::{Batch, BatchSolution, Error, Grid, Id, Options, Profile, Symmetry, Terminal};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Voltages and loadings are compared with this slack, far below any figure that matters.
const SLACK: f64 = 1e-9;
/// Moments calculated for each of lowest voltage, highest voltage and highest loading.
const KEEP: usize = 8;

/// A limit of the street.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limit {
    /// A voltage below the band.
    LowVoltage,
    /// A voltage above the band.
    HighVoltage,
    /// A line or transformer above its rating.
    Overload,
    /// The power flow has no solution: the street cannot carry this load at all.
    NoSolution,
}

/// When something happens within the examined days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moment {
    /// `winter` for the cold working days, `summer` for the clear day.
    pub season: Season,
    /// The day within the season, from 1.
    pub day: u8,
    /// Minutes since midnight at the start of the 10-minute step.
    pub minute: u16,
}

/// A season examined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    /// The cold working days.
    Winter,
    /// The clear day.
    Summer,
}

impl Moment {
    fn at(step: usize) -> Moment {
        let cold = step < COLD_DAYS * DAY;
        Moment {
            season: if cold { Season::Winter } else { Season::Summer },
            day: if cold { step / DAY + 1 } else { 1 } as u8,
            minute: (step % DAY * STEP_MINUTES) as u16,
        }
    }

    /// The time step of this moment.
    fn step(self) -> usize {
        let before =
            if self.season == Season::Winter { usize::from(self.day).saturating_sub(1) } else { COLD_DAYS };
        before * DAY + usize::from(self.minute) / STEP_MINUTES
    }
}

/// A calculated value with its place and time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Relative to the rated voltage, or to the rating.
    pub value: f64,
    /// The node or branch.
    pub element: Id,
    /// The phase of a voltage: `a`, `b` or `c`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Terminal>,
    /// When.
    pub at: Moment,
}

/// One future in one year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// The future's number, from 1.
    pub future: u32,
    /// The year.
    pub year: u16,
    /// Homes with a heat pump.
    pub heat_pumps: u32,
    /// Homes with a car.
    pub cars: u32,
    /// Homes with a solar system.
    pub solar: u32,
    /// The lowest voltage of all homes' nodes and cabinets.
    pub lowest: Option<Reading>,
    /// The highest voltage.
    pub highest: Option<Reading>,
    /// The highest loading of a line or transformer.
    pub loading: Option<Reading>,
    /// The limits broken; empty if the year holds.
    pub broken: Vec<Limit>,
    /// The feeders in which a voltage or a line breaks a limit, for rules that act on them.
    #[serde(skip)]
    pub(crate) feeders: BTreeSet<Id>,
}

impl Finding {
    /// The reading behind a broken limit.
    pub fn reading(&self, limit: Limit) -> Option<Reading> {
        match limit {
            Limit::LowVoltage => self.lowest,
            Limit::HighVoltage => self.highest,
            Limit::Overload => self.loading,
            Limit::NoSolution => None,
        }
    }
}

/// Power per connection and phase in one future, with the moments worth calculating.
pub(crate) struct Drawn {
    future: u32,
    /// Homes with each device, per year.
    devices: Vec<[u32; 3]>,
    /// (index of the year, step).
    moments: Vec<(usize, usize)>,
    /// Active and reactive power in W and var: moment by moment, connection by connection, phase a to c.
    power: Vec<[f64; 2]>,
}

/// Draws one future and chooses its moments in every year.
pub(crate) fn draw(street: &Street, study: &Study, future: u32, every_step: bool) -> Drawn {
    let count = street.connections.len();
    let homes: Vec<Vec<Home>> = street
        .connections
        .iter()
        .map(|c| (0..c.homes).map(|n| home(street, study, future, c, n)).collect())
        .collect();
    // kW per connection, step and phase: all of it, and the part that draws reactive power.
    let mut total = vec![vec![[0.0; 3]; STEPS]; count];
    for (p, homes) in total.iter_mut().zip(&homes) {
        for home in homes {
            home.add_household(p);
        }
    }
    let mut inductive = total.clone();
    for (p, connection) in total.iter_mut().zip(&street.connections) {
        if let Some(roof) = connection.roof {
            sunny(p, |p, sun| p.iter_mut().zip(roof).for_each(|(p, kw)| *p -= kw * sun));
        }
    }
    let mut drawn = Drawn { future, devices: Vec::new(), moments: Vec::new(), power: Vec::new() };
    let mut before = [f64::NEG_INFINITY; 3];
    for (y, year) in study.years.iter().enumerate() {
        let shares = Device::ALL.map(|d| street.share(study, d, *year));
        // Devices only arrive, so each is added in the year it comes and stays.
        let arrives = |h: &Home, d: Device| h.has(d, shares[d as usize]) && !h.has(d, before[d as usize]);
        for (c, homes) in homes.iter().enumerate() {
            for home in homes {
                if arrives(home, Device::HeatPump) {
                    home.add_heat_pump(&mut total[c]);
                    home.add_heat_pump(&mut inductive[c]);
                }
                if arrives(home, Device::Car) {
                    home.add_car(&mut total[c]);
                }
                if arrives(home, Device::Solar) {
                    home.add_solar(&mut total[c]);
                }
            }
        }
        before = shares;
        let have = |d: Device| homes.iter().flatten().filter(|h| h.has(d, shares[d as usize])).count() as u32;
        let mut devices = Device::ALL.map(have);
        devices[Device::Solar as usize] += street.roofs();
        drawn.devices.push(devices);
        let steps = if every_step { (0..STEPS).collect() } else { moments(street, &total, &inductive) };
        for step in steps {
            drawn.moments.push((y, step));
            for (c, connection) in street.connections.iter().enumerate() {
                let active = wired(&connection.phases, total[c][step]);
                let reactive = wired(&connection.phases, inductive[c][step]);
                let both = active.iter().zip(reactive);
                drawn.power.extend(both.map(|(p, q)| [p * 1e3, q * TAN_PHI * 1e3]));
            }
        }
    }
    drawn
}

/// One home of a connection, with the devices it has today.
fn home(street: &Street, study: &Study, future: u32, connection: &Connection, number: u32) -> Home {
    let mut home = Home::draw(study, future, connection.load, number, street.limited);
    for device in Device::ALL {
        let roofed = if device == Device::Solar { connection.roofed } else { 0 };
        if number < roofed {
            home.never_gets(device);
        } else if number < roofed + connection.known[device as usize] {
            home.already_has(device);
        }
    }
    home
}

/// The steps with the lowest and the highest voltage and the highest loading, as predicted.
/// Only a ranking; what is judged is the power flow.
fn moments(street: &Street, total: &[Vec<[f64; 3]>], inductive: &[Vec<[f64; 3]>]) -> Vec<usize> {
    // Every connection's power on each phase, active then reactive, as six rows of steps. Single
    // precision is plenty for a ranking, and these sums are most of the work of a study.
    let mut power = vec![[0.0_f32; STEPS]; total.len() * 6];
    for (c, rows) in power.chunks_mut(6).enumerate() {
        let phases = &street.connections[c].phases;
        for step in 0..STEPS {
            let active = wired(phases, total[c][step]);
            let reactive = wired(phases, inductive[c][step]);
            for phase in 0..3 {
                rows[phase][step] = (active[phase] * 1e3) as f32;
                rows[phase + 3][step] = (reactive[phase] * TAN_PHI * 1e3) as f32;
            }
        }
    }
    let predict = |watch: &Watch| {
        let mut value = [watch.base as f32; STEPS];
        for (row, power) in power.iter().enumerate() {
            let of = if row % 6 < 3 { &watch.p } else { &watch.q };
            let weight = of[row / 6 * 3 + row % 3] as f32;
            for (value, power) in value.iter_mut().zip(power) {
                *value += weight * power;
            }
        }
        value
    };
    // What a regulated transformer does to every voltage.
    let mut scale = [1.0_f32; STEPS];
    if let Some(busbar) = &street.busbar {
        let phases = busbar.phases.each_ref().map(predict);
        for (step, scale) in scale.iter_mut().enumerate() {
            *scale = busbar.scale(phases.iter().map(|p| p[step]).sum::<f32>() / 3.0);
        }
    }
    let mut lowest = [f32::INFINITY; STEPS];
    let mut highest = [f32::NEG_INFINITY; STEPS];
    let mut loading = [0.0_f32; STEPS];
    for watch in &street.watches {
        for (step, value) in predict(watch).iter().enumerate() {
            match watch.kind {
                Kind::Voltage => {
                    lowest[step] = lowest[step].min(value * scale[step]);
                    highest[step] = highest[step].max(value * scale[step]);
                }
                Kind::Loading => loading[step] = loading[step].max(value.abs()),
            }
        }
    }
    let mut chosen = Vec::new();
    for (of, sign) in [(lowest, -1.0), (highest, 1.0), (loading, 1.0)] {
        let mut steps: Vec<usize> = (0..STEPS).collect();
        let order = |a: &usize, b: &usize| (sign * of[*b]).total_cmp(&(sign * of[*a])).then(a.cmp(b));
        steps.select_nth_unstable_by(KEEP, order);
        chosen.extend_from_slice(&steps[..KEEP]);
    }
    chosen.sort_unstable();
    chosen.dedup();
    chosen
}

/// The power on the phases a connection has: one without all three carries its homes' power on
/// those it has.
fn wired(phases: &[usize], power: [f64; 3]) -> [f64; 3] {
    if phases.len() == 3 {
        return power;
    }
    let each = power.iter().sum::<f64>() / phases.len().max(1) as f64;
    [0, 1, 2].map(|phase| if phases.contains(&phase) { each } else { 0.0 })
}

/// One part, active or reactive, in the order of the connection's phases.
fn on_phases(phases: &[usize], power: &[[f64; 2]], part: usize) -> Vec<f64> {
    phases.iter().map(|p| power[*p][part]).collect()
}

fn options(threads: Option<usize>) -> Options {
    Options { threads, symmetry: Symmetry::Asymmetric, ..Options::default() }
}

/// Solves the chosen moments of some futures on a grid and reads the findings.
pub(crate) fn judge(
    street: &Street,
    grid: &Grid,
    study: &Study,
    drawn: &[Drawn],
    threads: Option<usize>,
) -> Result<Vec<Finding>, Error> {
    let scenarios = drawn.iter().map(|d| d.moments.len()).sum();
    let mut batch = Batch::new(scenarios);
    let count = street.connections.len();
    for (c, connection) in street.connections.iter().enumerate() {
        let column = |part: usize| -> Vec<f64> {
            let rows = drawn.iter().flat_map(|d| d.power.chunks(count * 3));
            rows.flat_map(|row| on_phases(&connection.phases, &row[c * 3..c * 3 + 3], part)).collect()
        };
        batch = batch.load(Profile::new(connection.load).p_w(column(0)).q_var(column(1)));
    }
    let solved = grid.solve_batch(batch, &options(threads))?;
    let rows = Rows::of(street, &solved);
    let mut findings = Vec::new();
    let mut k = 0;
    for future in drawn {
        for (y, year) in study.years.iter().enumerate() {
            let devices = future.devices[y];
            let mut finding = Finding {
                future: future.future,
                year: *year,
                heat_pumps: devices[0],
                cars: devices[1],
                solar: devices[2],
                lowest: None,
                highest: None,
                loading: None,
                broken: Vec::new(),
                feeders: BTreeSet::new(),
            };
            for (_, step) in future.moments.iter().filter(|(of, _)| *of == y) {
                if solved.ok(k) {
                    rows.read(street, study, &solved, k, Moment::at(*step), &mut finding);
                } else {
                    finding.broken = vec![Limit::NoSolution];
                }
                k += 1;
            }
            let mut broken = |is: bool, limit| {
                if is {
                    finding.broken.push(limit);
                }
            };
            broken(finding.lowest.is_some_and(|r| r.value < study.voltage.min - SLACK), Limit::LowVoltage);
            broken(finding.highest.is_some_and(|r| r.value > study.voltage.max + SLACK), Limit::HighVoltage);
            broken(finding.loading.is_some_and(|r| r.value > 1.0 + SLACK), Limit::Overload);
            findings.push(finding);
        }
    }
    Ok(findings)
}

/// Which result rows are judged.
struct Rows {
    /// (row of the phase, row of the neutral, base voltage, node, phase).
    voltages: Vec<(usize, Option<usize>, f64, Id, Terminal)>,
    voltage: Vec<gridflow::Complex64>,
    width: usize,
}

impl Rows {
    fn of(street: &Street, solved: &BatchSolution) -> Rows {
        let nodes = solved.nodes();
        let neutral = |node: Id| {
            (0..nodes.rows()).find(|r| nodes.node[*r] == node && nodes.terminal[*r] == Terminal::N)
        };
        let voltages = (0..nodes.rows())
            .filter(|r| nodes.terminal[*r] != Terminal::N && street.judged.contains(&nodes.node[*r]))
            .map(|r| (r, neutral(nodes.node[r]), nodes.base[r], nodes.node[r], nodes.terminal[r]))
            .collect();
        Rows { voltages, width: nodes.rows(), voltage: nodes.voltage }
    }

    /// Every voltage of one scenario that is judged: node, phase, value.
    fn values<'a>(
        &'a self,
        voltage: &'a [gridflow::Complex64],
    ) -> impl Iterator<Item = (Id, Terminal, f64)> + 'a {
        self.voltages.iter().filter_map(|(row, neutral, base, node, phase)| {
            let reference = neutral.map_or_else(Default::default, |n| voltage[n]);
            let value = (voltage[*row] - reference).norm() / base;
            // A node without supply has no voltage to judge; homes there were refused before.
            (!value.is_nan() && value != 0.0).then_some((*node, *phase, value))
        })
    }

    fn read(
        &self,
        street: &Street,
        study: &Study,
        solved: &BatchSolution,
        k: usize,
        at: Moment,
        finding: &mut Finding,
    ) {
        let voltage = &self.voltage[k * self.width..(k + 1) * self.width];
        for (node, phase, value) in self.values(voltage) {
            let reading = Reading { value, element: node, phase: Some(phase), at };
            if finding.lowest.is_none_or(|r| value < r.value) {
                finding.lowest = Some(reading);
            }
            if finding.highest.is_none_or(|r| value > r.value) {
                finding.highest = Some(reading);
            }
            if value < study.voltage.min - SLACK || value > study.voltage.max + SLACK {
                finding.feeders.extend(street.feeder.get(&node));
            }
        }
        let flows = solved.flows();
        let branches = flows.branch_id.len();
        for (branch, value) in flows.branch_id.iter().zip(&flows.loading[k * branches..(k + 1) * branches]) {
            // A second cable carries the same current as the one beside it.
            let known = !street.twins.contains(branch);
            if known && value.is_finite() && finding.loading.is_none_or(|r| *value > r.value) {
                finding.loading = Some(Reading { value: *value, element: *branch, phase: None, at });
            }
            if known && value.is_finite() && *value > 1.0 + SLACK {
                finding.feeders.extend(street.lines.get(branch));
            }
        }
    }
}

/// The grid with the loads of one moment, for checking with any other program.
pub(crate) fn snapshot(
    street: &Street,
    study: &Study,
    future: u32,
    year: u16,
    at: Moment,
) -> Option<gridflow::Model> {
    let y = study.years.iter().position(|of| *of == year)?;
    let drawn = draw(street, study, future, true);
    let width = street.connections.len() * 3;
    let row = drawn.moments.iter().position(|m| *m == (y, at.step()))?;
    let power = drawn.power.get(row * width..(row + 1) * width)?;
    let mut model = street.model.clone();
    for (c, connection) in street.connections.iter().enumerate() {
        let own = &power[c * 3..c * 3 + 3];
        if connection.roof.is_some() {
            if let Some(generator) = model.generators.iter_mut().find(|g| g.id == connection.load) {
                let fed: Vec<f64> = on_phases(&connection.phases, own, 0).iter().map(|p| -p).collect();
                *generator = with_power(generator, fed, vec![0.0; connection.phases.len()]);
            }
        } else if let Some(load) = model.loads.iter_mut().find(|l| l.id == connection.load) {
            *load = with_power(
                load,
                on_phases(&connection.phases, own, 0),
                on_phases(&connection.phases, own, 1),
            );
        }
    }
    Some(model)
}

/// Every judged voltage of a street at one moment of one future: node, phase, value.
/// `None` without such a year or without a solution.
pub(crate) fn voltages(
    street: &Street,
    study: &Study,
    future: u32,
    year: u16,
    at: Moment,
) -> Option<Vec<(Id, Terminal, f64)>> {
    let grid = Grid::new(snapshot(street, study, future, year, at)?).ok()?;
    let solved = grid.solve_batch(Batch::new(1), &options(Some(1))).ok().filter(|s| s.ok(0))?;
    let rows = Rows::of(street, &solved);
    Some(rows.values(&rows.voltage).collect())
}
