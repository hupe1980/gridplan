//! Judging futures: which moments load the street most, and what the power flow says there.

use crate::connect::{Connection, with_power};
use crate::home::{COLD_DAYS, DAY, Home, STEP_MINUTES, STEPS, TAN_PHI, most_sun, sunny};
use crate::street::Street;
use crate::study::{Curve, Device, FeedIn, Study};
use crate::watch::{Kind, Watch};
use gridflow::{Batch, BatchSolution, Error, Grid, Id, Options, Profile, SourceProfile, Symmetry, Terminal};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
#[derive(Default)]
pub(crate) struct Drawn {
    future: u32,
    /// Homes with each device, per year.
    devices: Vec<[u32; 3]>,
    /// Connections that stand turned onto other phases, per year.
    pub(crate) turned: Vec<u32>,
    /// (index of the year, step).
    moments: Vec<(usize, usize)>,
    /// Active and reactive power in W and var: moment by moment, connection by connection, phase a to c.
    power: Vec<[f64; 2]>,
    /// What new solar systems that follow Q(U) make, in W, laid out as `power`; they are not in
    /// it. Empty unless they follow Q(U).
    solar: Vec<f64>,
    /// Their rated power in kVA: moment by moment, connection by connection. Empty unless they
    /// follow Q(U).
    rated: Vec<f64>,
}

/// Which time steps of a future are calculated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Steps<'a> {
    /// Those predicted to load the street most, in every year.
    Chosen,
    /// All of them, in every year.
    Every,
    /// All of them in one year, by its place in the study; none in the others.
    Year(usize),
    /// Those predicted to load the street most in one year, by its place; none in the others.
    Worst(usize),
    /// These of one year, by its place.
    These(usize, &'a [usize]),
    /// None: only the devices and the turns of each year.
    None,
}

/// Draws one future and chooses its moments in every year.
pub(crate) fn draw(street: &Street, study: &Study, future: u32, steps: Steps<'_>) -> Drawn {
    let count = street.connections.len();
    let homes: Vec<Vec<Home>> = (street.connections.iter())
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
    // New solar systems that set their reactive power by Q(U) are calculated apart from the rest.
    let q_u = study.reactive.as_ref().is_some_and(|r| r.curve == Curve::QU);
    let mut fresh = vec![vec![[0.0; 3]; if q_u { STEPS } else { 0 }]; count];
    for (p, connection) in total.iter_mut().zip(&street.connections) {
        if let Some(roof) = connection.roof {
            sunny(p, most_sun(study), |p, sun| p.iter_mut().zip(roof).for_each(|(p, kw)| *p -= kw * sun));
        }
    }
    let mut sun = vec![0.0; STEPS];
    sunny_steps(&mut sun, most_sun(study));
    let mut drawn = Drawn { future, ..Drawn::default() };
    let mut before = [f64::NEG_INFINITY; 3];
    let mut turn = vec![0; count];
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
                    if q_u && home.new_solar_kw(shares[Device::Solar as usize]) > 0.0 {
                        home.add_solar(&mut fresh[c]);
                    }
                }
            }
        }
        let share = shares[Device::Solar as usize];
        let rated: Vec<f64> = homes.iter().map(|h| h.iter().map(|h| h.new_solar_kw(share)).sum()).collect();
        // A cap on new solar systems, at each connection: what they may send into the street.
        let most = study.feed_in.as_ref().map(|cap| most_fed(street, study, &homes, &rated, cap, *year));
        // What new solar systems draw by cos φ(P), from what they make once the cap has taken its part.
        let cos_phi_p = study.reactive.as_ref().filter(|r| r.curve == Curve::CosPhiP);
        let absorbed =
            cos_phi_p.map(|r| absorbed(&homes, &total, &sun, &rated, most.as_deref(), share, r.solar));
        let made_new = |c: usize, step: usize| -> [f64; 3] {
            if q_u {
                kept(&fresh[c][step], &total[c][step], most.as_ref().map(|most| most[c]))
            } else {
                [0.0; 3]
            }
        };
        let fed: Option<Vec<Vec<[f64; 3]>>> =
            most.as_ref().map(|most| (0..count).map(|c| capped(&total[c], most[c])).collect());
        let total = fed.as_ref().unwrap_or(&total);
        let reactive = |c: usize, step: usize| {
            let mut q = inductive[c][step].map(|q| q * TAN_PHI);
            if let Some(absorbed) = &absorbed {
                q.iter_mut().zip(absorbed[c][step]).for_each(|(q, a)| *q += a);
            }
            q
        };
        before = shares;
        let have = |d: Device| homes.iter().flatten().filter(|h| h.has(d, shares[d as usize])).count() as u32;
        let mut devices = Device::ALL.map(have);
        devices[Device::Solar as usize] += street.roofs();
        drawn.devices.push(devices);
        // Turned once, by what is there then; what arrives later finds the phases as they are.
        if street.rules.turn == Some(*year) {
            turn = turns(street, total);
        }
        drawn.turned.push(turn.iter().filter(|t| **t != 0).count() as u32);
        let chosen = match steps {
            Steps::Chosen => moments(street, study, total, &turn, reactive),
            Steps::Every => (0..STEPS).collect(),
            Steps::Year(only) if only == y => (0..STEPS).collect(),
            Steps::Worst(only) if only == y => moments(street, study, total, &turn, reactive),
            Steps::These(only, these) if only == y => these.to_vec(),
            Steps::Year(_) | Steps::Worst(_) | Steps::These(..) | Steps::None => Vec::new(),
        };
        for step in chosen {
            drawn.moments.push((y, step));
            for (c, connection) in street.connections.iter().enumerate() {
                let solar = turned(wired(&connection.phases, made_new(c, step)), turn[c]);
                let active = turned(wired(&connection.phases, total[c][step]), turn[c]);
                let reactive = turned(wired(&connection.phases, reactive(c, step)), turn[c]);
                let both = active.iter().zip(solar).zip(reactive);
                drawn.power.extend(both.map(|((p, s), q)| [(p + s) * 1e3, q * 1e3]));
                if q_u {
                    drawn.solar.extend(solar.map(|s| s * 1e3));
                    drawn.rated.push(rated[c]);
                }
            }
        }
    }
    drawn
}

/// kW each connection may feed in under a cap on new solar systems. Those that arrived longer ago
/// than the cap lasts feed in all they make, as the roofs of today do; no system is older than the
/// first year examined.
fn most_fed(
    street: &Street,
    study: &Study,
    homes: &[Vec<Home>],
    rated: &[f64],
    cap: &FeedIn,
    year: u16,
) -> Vec<f64> {
    let share = street.share(study, Device::Solar, year);
    let first = study.years.first().copied().unwrap_or(year);
    let then = cap.years.map(|years| year.saturating_sub(years)).filter(|then| *then >= first);
    let then = then.map(|then| street.share(study, Device::Solar, then).min(share));
    let roof = |c: &Connection| c.roof.map_or(0.0, |roof| roof.iter().sum());
    let free = |c: usize| then.map_or(0.0, |then| homes[c].iter().map(|h| h.new_solar_kw(then)).sum());
    let fed = |(c, connection)| cap.solar * (rated[c] - free(c)) + free(c) + roof(connection);
    street.connections.iter().enumerate().map(fed).collect()
}

/// kvar per connection, step and phase that new solar systems draw by cos φ(P), from what they
/// make once a cap of `most` kW per connection has taken its part.
fn absorbed(
    homes: &[Vec<Home>],
    total: &[Vec<[f64; 3]>],
    sun: &[f64],
    rated: &[f64],
    most: Option<&[f64]>,
    share: f64,
    cos_phi: f64,
) -> Vec<Vec<[f64; 3]>> {
    let made = |c: usize, step: usize| {
        let excess = most.map_or(0.0, |most| -total[c][step].iter().sum::<f64>() - most[c]);
        (rated[c] * sun[step] - excess.max(0.0)).max(0.0)
    };
    (0..homes.len())
        .map(|c| {
            let mut q = vec![[0.0; 3]; STEPS];
            if rated[c] > 0.0 {
                let per_kw: Vec<f64> =
                    (0..STEPS).map(|step| drawn_by(made(c, step) / rated[c], cos_phi)).collect();
                homes[c].iter().for_each(|h| h.add_solar_reactive(&mut q, share, &per_kw));
            }
            q
        })
        .collect()
}

/// What new solar systems making `fresh` kW per phase (negative) keep once a cap of `most` kW at
/// their connection, whose power is `total`, has taken its part: positive kW per phase.
fn kept(fresh: &[f64; 3], total: &[f64; 3], most: Option<f64>) -> [f64; 3] {
    let full = -fresh.iter().sum::<f64>();
    let excess = most.map_or(0.0, |most| -total.iter().sum::<f64>() - most);
    let kept = if full > 0.0 { ((full - excess.max(0.0)) / full).clamp(0.0, 1.0) } else { 0.0 };
    fresh.map(|p| -p * kept)
}

/// The sun's share of a solar system's rated power, step by step.
fn sunny_steps(sun: &mut [f64], most: f64) {
    let mut each = vec![[0.0; 3]; sun.len()];
    sunny(&mut each, most, |p, sun| p[0] = sun);
    sun.iter_mut().zip(each).for_each(|(sun, p)| *sun = p[0]);
}

/// kvar a solar system draws per kW of rated power when it makes `made` of it, by the cos φ(P)
/// characteristic of VDE-AR-N 4105: cos φ 1 up to half the rated power, then a straight line to
/// `cos_phi` at rated power, under-excited.
fn drawn_by(made: f64, cos_phi: f64) -> f64 {
    let made = made.clamp(0.0, 1.0);
    let cos = 1.0 - ((made - 0.5) / 0.5).max(0.0) * (1.0 - cos_phi);
    made * (1.0 - cos * cos).sqrt() / cos
}

/// A connection's power with what it feeds in at most `most_kw`, per step: the excess comes off the
/// feeding phases in proportion, as an inverter that holds the limit at the connection does.
fn capped(power: &[[f64; 3]], most_kw: f64) -> Vec<[f64; 3]> {
    let cap = |p: [f64; 3]| {
        let excess = -p.iter().sum::<f64>() - most_kw;
        if excess <= 0.0 {
            return p;
        }
        let fed: f64 = p.iter().filter(|x| **x < 0.0).map(|x| -x).sum();
        p.map(|x| if x < 0.0 { x - excess * x / fed } else { x })
    };
    power.iter().copied().map(cap).collect()
}

/// One home of a connection, with the devices it has today.
pub(crate) fn home(
    street: &Street,
    study: &Study,
    future: u32,
    connection: &Connection,
    number: u32,
) -> Home {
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
fn moments(
    street: &Street,
    study: &Study,
    total: &[Vec<[f64; 3]>],
    turn: &[usize],
    reactive: impl Fn(usize, usize) -> [f64; 3],
) -> Vec<usize> {
    // Every connection's power on each phase, active then reactive, as six rows of steps. Single
    // precision is plenty for a ranking, and these sums are most of the work of a study.
    let mut power = vec![[0.0_f32; STEPS]; total.len() * 6];
    for (c, rows) in power.chunks_mut(6).enumerate() {
        let phases = &street.connections[c].phases;
        for step in 0..STEPS {
            let active = turned(wired(phases, total[c][step]), turn[c]);
            let reactive = turned(wired(phases, reactive(c, step)), turn[c]);
            for phase in 0..3 {
                rows[phase][step] = (active[phase] * 1e3) as f32;
                rows[phase + 3][step] = (reactive[phase] * 1e3) as f32;
            }
        }
    }
    let predict = |watch: &Watch| {
        let mut value = [watch.base as f32; STEPS];
        let weights = |row: usize| {
            let of = if row % 6 < 3 { &watch.p } else { &watch.q };
            of[row / 6 * 3 + row % 3] as f32
        };
        // Four rows at a time: each step is then read and written once for four products.
        let of_weight: Vec<(f32, &[f32; STEPS])> =
            power.iter().enumerate().map(|(row, p)| (weights(row), p)).filter(|(w, _)| *w != 0.0).collect();
        let (fours, rest) = of_weight.as_chunks::<4>();
        for [(a, p), (b, q), (c, r), (d, s)] in fours {
            for (step, value) in value.iter_mut().enumerate() {
                *value += a * p[step] + b * q[step] + c * r[step] + d * s[step];
            }
        }
        for (weight, power) in rest {
            for (value, power) in value.iter_mut().zip(power.iter()) {
                *value += weight * power;
            }
        }
        value
    };
    // What medium voltage by season, then a regulated transformer, do to every voltage.
    let mut scale: [f32; STEPS] = std::array::from_fn(|step| medium(street, study, step) as f32);
    if let Some(busbar) = &street.busbar {
        let phases = busbar.phases.each_ref().map(predict);
        for (step, scale) in scale.iter_mut().enumerate() {
            *scale *= busbar.scale(*scale * phases.iter().map(|p| p[step]).sum::<f32>() / 3.0);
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

/// Power per phase after the connection is turned by `turn` positions of the phase sequence:
/// what fed L1 feeds L2 after one turn, L3 after two. The sequence stays, as at a house connection
/// that is turned rather than swapped.
fn turned(power: [f64; 3], turn: usize) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (k, p) in power.into_iter().enumerate() {
        out[(k + turn) % 3] = p;
    }
    out
}

/// A turn that takes away less than this share of a feeder's unevenness is not made.
const TURN_PAYS: f64 = 0.05;

/// How far each connection is turned so that, feeder by feeder, the phases carry the cold days'
/// mean demand and the clear day's mean feed-in more equally. The turn that evens its feeder most
/// comes first, then the next, until none takes away [`TURN_PAYS`] of what the feeder had; so the
/// few connections that matter are turned and the others stay. Only three-phase connections are
/// turned: the phase of a one-phase one is the grid file's.
fn turns(street: &Street, total: &[Vec<[f64; 3]>]) -> Vec<usize> {
    type Weight = [[f64; 3]; 2];
    let split = COLD_DAYS * DAY;
    let mean = |steps: &[[f64; 3]], sign: f64| {
        let mut sum = [0.0; 3];
        for step in steps {
            sum.iter_mut().zip(step).for_each(|(s, p)| *s += (sign * p).max(0.0));
        }
        sum.map(|s| s / steps.len().max(1) as f64)
    };
    let weights: Vec<Weight> = total
        .iter()
        .zip(&street.connections)
        .map(|(p, c)| [mean(&p[..split], 1.0), mean(&p[split..], -1.0)].map(|w| wired(&c.phases, w)))
        .collect();
    let uneven = |sum: &Weight| {
        let of = |s: &[f64; 3]| {
            let m = s.iter().sum::<f64>() / 3.0;
            s.iter().map(|x| (x - m) * (x - m)).sum::<f64>()
        };
        sum.iter().map(of).sum::<f64>()
    };
    let mut feeders: BTreeMap<Id, (Weight, Vec<usize>)> = BTreeMap::new();
    for (c, connection) in street.connections.iter().enumerate() {
        let Some(feeder) = street.feeder.get(&connection.node) else { continue };
        let (sum, members) = feeders.entry(*feeder).or_default();
        for (s, w) in sum.iter_mut().zip(&weights[c]) {
            s.iter_mut().zip(w).for_each(|(s, w)| *s += w);
        }
        if connection.phases.len() == 3 {
            members.push(c);
        }
    }
    let mut turn = vec![0; total.len()];
    for (sum, members) in feeders.values_mut() {
        let pays = TURN_PAYS * uneven(sum);
        loop {
            let with = |c: usize, by: usize| {
                let mut next = *sum;
                for (n, w) in next.iter_mut().zip(&weights[c]) {
                    let moved = turned(*w, by).into_iter().zip(w);
                    n.iter_mut().zip(moved).for_each(|(n, (to, from))| *n += to - from);
                }
                next
            };
            let open = members.iter().filter(|c| turn[**c] == 0);
            let each = open.flat_map(|c| [1, 2].map(|by| (uneven(&with(*c, by)), *c, by)));
            // The first among equals.
            let best = each.min_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            let Some((left, c, by)) = best else { break };
            let gain = uneven(sum) - left;
            if gain <= 0.0 || gain < pays {
                break;
            }
            *sum = with(c, by);
            turn[c] = by;
        }
    }
    turn
}

/// One part, active or reactive, in the order of the connection's phases.
fn on_phases(phases: &[usize], power: &[[f64; 2]], part: usize) -> Vec<f64> {
    phases.iter().map(|p| power[*p][part]).collect()
}

fn options(threads: Option<usize>) -> Options {
    Options { threads, symmetry: Symmetry::Asymmetric, ..Options::default() }
}

/// Solves the drawn moments of some futures on a grid, in their order.
fn solve(
    street: &Street,
    grid: &Grid,
    study: &Study,
    drawn: &[Drawn],
    threads: Option<usize>,
) -> Result<BatchSolution, Error> {
    let scenarios = drawn.iter().map(|d| d.moments.len()).sum();
    let mut batch = Batch::new(scenarios);
    let count = street.connections.len();
    for (c, connection) in street.connections.iter().enumerate() {
        let column = |part: usize| -> Vec<f64> {
            let rows = drawn.iter().flat_map(|d| d.power.chunks(count * 3));
            rows.flat_map(|row| on_phases(&connection.phases, &row[c * 3..c * 3 + 3], part)).collect()
        };
        batch = batch.load(Profile::new(connection.load).p_w(column(0)).q_var(column(1)));
        if let Some(id) = street.inverters[c] {
            let rated = drawn.iter().flat_map(|d| d.rated.iter().skip(c).step_by(count));
            let made =
                || drawn.iter().flat_map(|d| d.solar.chunks(count * 3)).map(|row| &row[c * 3..c * 3 + 3]);
            let p = made().flat_map(|own| connection.phases.iter().map(move |p| own[*p])).collect();
            // An inverter that makes nothing, at night or without a new system, is off.
            let on: Vec<bool> = made().map(|own| own.iter().sum::<f64>() > 0.0).collect();
            let sn = rated.zip(&on).map(|(kva, on)| if *on { kva * 1e3 } else { f64::NAN }).collect();
            batch = batch.generator(Profile::new(id).status(on).p_w(p).sn_va(sn));
        }
    }
    if study.medium_voltage.is_some() {
        let steps = || drawn.iter().flat_map(|d| d.moments.iter().map(|(_, step)| *step));
        for source in street.model.sources.iter().filter(|s| s.status) {
            let u: Vec<f64> = steps().map(|step| source.u_ref_pu * medium(street, study, step)).collect();
            batch = batch.source(SourceProfile::new(source.id).u_ref_pu(u));
        }
    }
    grid.solve_batch(batch, &options(threads))
}

/// Solves the chosen moments of some futures on a grid and reads the findings.
pub(crate) fn judge(
    street: &Street,
    grid: &Grid,
    study: &Study,
    drawn: &[Drawn],
    threads: Option<usize>,
) -> Result<Vec<Finding>, Error> {
    let solved = solve(street, grid, study, drawn, threads)?;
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
                    rows.read(street, study, k, Moment::at(*step), &mut finding);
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
            let over = |r: Reading| r.value > allowed(&street.model, study, r.element) + SLACK;
            broken(finding.loading.is_some_and(over), Limit::Overload);
            findings.push(finding);
        }
    }
    Ok(findings)
}

/// How far every element goes beyond a limit in each season of one drawn future, at the moments
/// calculated. A season without a solution stands there with element 0 and no end.
pub(crate) type Beyond = BTreeMap<(Season, Limit, Id), f64>;

/// What each of these futures breaks, and how far.
pub(crate) fn beyond(street: &Street, study: &Study, drawn: &[Drawn]) -> Result<Vec<Beyond>, Error> {
    let solved = solve(street, &street.grid, study, drawn, Some(1))?;
    let rows = Rows::of(street, &solved);
    let mut k = 0;
    let mut all = Vec::with_capacity(drawn.len());
    for future in drawn {
        let mut found = Beyond::new();
        for (_, step) in &future.moments {
            let season = Moment::at(*step).season;
            let mut note = |limit: Limit, element: Id, by: f64| {
                if by > SLACK {
                    let most = found.entry((season, limit, element)).or_insert(by);
                    *most = most.max(by);
                }
            };
            if solved.ok(k) {
                for (node, _, value) in rows.values(k) {
                    note(Limit::LowVoltage, node, study.voltage.min - value);
                    note(Limit::HighVoltage, node, value - study.voltage.max);
                }
                for (branch, value) in rows.loadings(street, k) {
                    note(Limit::Overload, branch, value - allowed(&street.model, study, branch));
                }
            } else {
                note(Limit::NoSolution, 0, f64::INFINITY);
            }
            k += 1;
        }
        all.push(found);
    }
    Ok(all)
}

impl Drawn {
    /// The steps to be calculated, of all years.
    pub(crate) fn steps(&self) -> impl Iterator<Item = usize> + '_ {
        self.moments.iter().map(|(_, step)| *step)
    }
}

/// Which result rows are judged, and the batch's voltages and loadings, read once.
struct Rows {
    /// (row of the phase, node, phase).
    voltages: Vec<(usize, Id, Terminal)>,
    /// Phase to neutral in per unit, as EN 50160:2010 §4.2 judges four-wire grids, scenario-major.
    voltage: Vec<f64>,
    /// Whether a row has supply, scenario-major.
    energized: Vec<bool>,
    /// Every row's node and terminal.
    layout: Vec<(Id, Terminal)>,
    width: usize,
    loadings: gridflow::BatchLoadings,
}

impl Rows {
    fn of(street: &Street, solved: &BatchSolution) -> Rows {
        let found = solved.voltages();
        let layout: Vec<_> = found.node.iter().copied().zip(found.terminal.iter().copied()).collect();
        let voltages = (layout.iter().enumerate())
            .filter(|(_, (node, terminal))| *terminal != Terminal::N && street.judged.contains(node))
            .map(|(r, (node, terminal))| (r, *node, *terminal))
            .collect();
        Rows {
            voltages,
            width: layout.len(),
            layout,
            voltage: found.u_neutral_pu,
            energized: found.energized,
            loadings: solved.loadings(),
        }
    }

    /// Every voltage of scenario `k` that is judged: node, phase, value.
    fn values(&self, k: usize) -> impl Iterator<Item = (Id, Terminal, f64)> + '_ {
        let at = k * self.width;
        // A node without supply has no voltage to judge; homes there were refused before.
        (self.voltages.iter().filter(move |(row, _, _)| self.energized[at + row]))
            .map(move |(row, node, phase)| (*node, *phase, self.voltage[at + row]))
    }

    /// Every branch loading of scenario `k` that is judged: a second cable carries the same
    /// current as the one beside it, and a link or an unrated line has none.
    fn loadings<'a>(&'a self, street: &'a Street, k: usize) -> impl Iterator<Item = (Id, f64)> + 'a {
        let branches = self.loadings.rows();
        let loading = &self.loadings.loading[k * branches..(k + 1) * branches];
        (self.loadings.id.iter().copied().zip(loading.iter().copied()))
            .filter(move |(branch, value)| !street.twins.contains(branch) && value.is_finite())
    }

    fn read(&self, street: &Street, study: &Study, k: usize, at: Moment, finding: &mut Finding) {
        for (node, phase, value) in self.values(k) {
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
        for (branch, value) in self.loadings(street, k) {
            let limit = allowed(&street.model, study, branch);
            // The loading nearest its limit, or furthest beyond it, is the one to report.
            let nearer = |r: Reading| value / limit > r.value / allowed(&street.model, study, r.element);
            if finding.loading.is_none_or(nearer) {
                finding.loading = Some(Reading { value, element: branch, phase: None, at });
            }
            if value > limit + SLACK {
                finding.feeders.extend(street.lines.get(&branch));
            }
        }
    }
}

/// The factor medium voltage by season puts on the grid file's source voltage at a step: the
/// study's value over the file's, 1 without a `[medium_voltage]` section.
fn medium(street: &Street, study: &Study, step: usize) -> f64 {
    let Some(mv) = &study.medium_voltage else { return 1.0 };
    let file = street.model.sources.iter().find(|s| s.status).map_or(1.0, |s| s.u_ref_pu);
    (if step < COLD_DAYS * DAY { mv.winter } else { mv.summer }) / file
}

/// The highest loading a branch may carry, relative to its rating: the study's for transformers
/// and for cables, 100 % without a `[loading]` section.
pub(crate) fn allowed(model: &gridflow::Model, study: &Study, branch: Id) -> f64 {
    let transformer = model.transformers.iter().any(|t| t.id == branch);
    study.loading.as_ref().map_or(1.0, |limits| if transformer { limits.transformer } else { limits.cable })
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
    let drawn = draw(street, study, future, Steps::Year(y));
    let width = street.connections.len() * 3;
    let row = drawn.moments.iter().position(|m| *m == (y, at.step()))?;
    let power = drawn.power.get(row * width..(row + 1) * width)?;
    let mut model = street.model.clone();
    for source in &mut model.sources {
        source.u_ref_pu *= medium(street, study, at.step());
    }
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
        let made = drawn.solar.get(row * width + c * 3..row * width + c * 3 + 3).unwrap_or(&[0.0; 3]);
        if let Some(id) = street.inverters[c].filter(|_| made.iter().sum::<f64>() > 0.0) {
            let kva = drawn.rated[row * street.connections.len() + c];
            let p = connection.phases.iter().map(|p| made[*p]).collect();
            let inverter = crate::street::inverter(connection, id, study, kva);
            model
                .generators
                .push(gridflow::model::Load { p: gridflow::model::PowerSpec::PerPhase(p), ..inverter });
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
    Some(rows.values(0).collect())
}

/// EN 50160:2010 §4.2.2.2: 95 % of a week's 10-minute means within ±10 % of the rated voltage, all
/// of them within −15 % and +10 %.
const EN_50160: [f64; 3] = [0.85, 0.90, 1.10];

/// How long one limit stays broken in one future and year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spell {
    /// The limit.
    pub limit: Limit,
    /// Minutes in which it is broken, over all examined days.
    pub minutes: u32,
    /// The longest time it stays broken without a break, in minutes.
    pub longest: u32,
}

/// One future in one year, calculated at every step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measured {
    /// The future's number.
    pub future: u32,
    /// The year.
    pub year: u16,
    /// Every limit broken at some step; empty if none is.
    pub spells: Vec<Spell>,
    /// Minutes in which any limit is broken.
    #[serde(default)]
    pub minutes: u32,
    /// The smallest share of one season's 10-minute values within 0.90 to 1.10 of the rated
    /// voltage, at any judged node and phase.
    pub within: f64,
    /// Whether the voltage passes EN 50160's weekly test in both seasons, each standing for its week:
    /// `within` at least 95 %, and no value below 0.85 or above 1.10, nor a step without a solution.
    pub en50160: bool,
    /// The highest voltage of the neutral against earth in volts, at any home or cabinet and
    /// step; `None` for a street without a neutral, whose phases are referred to earth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neutral_v: Option<f64>,
}

/// Calculates one future in one year, by the year's place in the study, at every step.
pub(crate) fn measure(
    street: &Street,
    study: &Study,
    future: u32,
    y: usize,
    threads: Option<usize>,
) -> Result<Measured, Error> {
    let drawn = draw(street, study, future, Steps::Year(y));
    let solved = solve(street, &street.grid, study, std::slice::from_ref(&drawn), threads)?;
    let rows = Rows::of(street, &solved);
    let neutrals: Vec<usize> = (rows.layout.iter().enumerate())
        .filter(|(_, (node, terminal))| *terminal == Terminal::N && street.judged.contains(node))
        .map(|(r, _)| r)
        .collect();
    // The neutral's voltage against earth needs the phasors, which only a four-wire street has.
    let nodes = (!neutrals.is_empty()).then(|| solved.nodes());
    let mut neutral_v: f64 = 0.0;
    let all = [Limit::LowVoltage, Limit::HighVoltage, Limit::Overload, Limit::NoSolution];
    let mut broken = vec![[false; 4]; STEPS];
    // Values within the norm's band, per judged row and season.
    let mut within = vec![[0_u32; 2]; rows.voltages.len()];
    let mut outside = false;
    for (k, (_, step)) in drawn.moments.iter().enumerate() {
        let season = usize::from(*step >= COLD_DAYS * DAY);
        if !solved.ok(k) {
            broken[*step][3] = true;
            outside = true;
            continue;
        }
        let at = k * rows.width;
        for (nodes, row) in nodes.iter().flat_map(|nodes| neutrals.iter().map(move |row| (nodes, row))) {
            // norm_sqr().sqrt(): the same bits on every platform.
            neutral_v = neutral_v.max(nodes.voltage[at + row].norm_sqr().sqrt());
        }
        for (count, (row, _, _)) in within.iter_mut().zip(&rows.voltages) {
            let value = rows.voltage[at + row];
            // A node without supply has no voltage to judge, as in a finding.
            if !rows.energized[at + row] {
                count[season] += 1;
                continue;
            }
            broken[*step][0] |= value < study.voltage.min - SLACK;
            broken[*step][1] |= value > study.voltage.max + SLACK;
            count[season] += u32::from((EN_50160[1] - SLACK..=EN_50160[2] + SLACK).contains(&value));
            outside |= !(EN_50160[0] - SLACK..=EN_50160[2] + SLACK).contains(&value);
        }
        broken[*step][2] = rows
            .loadings(street, k)
            .any(|(branch, value)| value > allowed(&street.model, study, branch) + SLACK);
    }
    let seasons = [COLD_DAYS * DAY, DAY].map(|steps| steps as f64);
    let share = within.iter().flat_map(|c| [f64::from(c[0]) / seasons[0], f64::from(c[1]) / seasons[1]]);
    let within = share.fold(1.0, f64::min);
    let spells = all
        .iter()
        .enumerate()
        .filter_map(|(l, limit)| {
            let (mut steps, mut run, mut longest) = (0, 0, 0);
            for (step, flags) in broken.iter().enumerate() {
                // The clear day does not follow the cold ones.
                if step == COLD_DAYS * DAY {
                    run = 0;
                }
                run = if flags[l] { run + 1 } else { 0 };
                steps += u32::from(flags[l]);
                longest = longest.max(run);
            }
            let minutes = |steps: u32| steps * STEP_MINUTES as u32;
            (steps > 0).then(|| Spell { limit: *limit, minutes: minutes(steps), longest: minutes(longest) })
        })
        .collect();
    let year = study.years[y];
    let neutral_v = (!neutrals.is_empty()).then_some(neutral_v);
    let minutes = broken.iter().filter(|flags| flags.contains(&true)).count() as u32 * STEP_MINUTES as u32;
    Ok(Measured {
        future,
        year,
        spells,
        minutes,
        within,
        en50160: !outside && within >= 0.95 - SLACK,
        neutral_v,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_turn_keeps_the_phase_sequence() {
        let power = [1.0, 2.0, 3.0];
        assert_eq!(turned(power, 0), power);
        assert_eq!(turned(power, 1), [3.0, 1.0, 2.0]);
        assert_eq!(turned(power, 2), [2.0, 3.0, 1.0]);
        assert_eq!(turned(turned(power, 1), 2), power);
    }

    /// Three like homes that load L1 only, on one feeder: one goes to L2, one to L3, the last keeps
    /// its phases. A one-phase home counts and is not turned; an even feeder is left alone.
    #[test]
    fn three_homes_on_one_phase_are_spread_over_three() {
        let study = Study::from_toml(crate::demo::STUDY).unwrap();
        let mut street = Street::new(crate::demo::STREET, &study).unwrap();
        let node = *street.feeder.keys().next().unwrap();
        let like = street.connections[0].clone();
        let home = |phases: Vec<usize>| Connection { node, phases, ..like.clone() };
        street.connections = vec![home(vec![0, 1, 2]), home(vec![0, 1, 2]), home(vec![0, 1, 2])];
        let load = vec![[3.0, 0.0, 0.0]; STEPS];
        assert_eq!(turns(&street, &[load.clone(), load.clone(), load.clone()]), [1, 2, 0]);

        street.connections.insert(0, home(vec![0]));
        // 9 kW stay on L1, so all three leave it; the last ties L2 and L3 and takes the smaller turn.
        let one = vec![[0.0, 0.0, 9.0]; STEPS];
        assert_eq!(turns(&street, &[one, load.clone(), load.clone(), load]), [0, 1, 2, 1]);
        let even = vec![[1.0, 1.0, 1.0]; STEPS];
        assert_eq!(turns(&street, &[even.clone(), even.clone(), even.clone(), even]), [0; 4]);
    }
}
