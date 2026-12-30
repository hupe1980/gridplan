//! What the drawn homes add up to: the peak of each group of loads and its simultaneity, the
//! figures a planner checks a result against.

use crate::home::{COLD_DAYS, DAY, Home, STEPS};
use crate::judge::home;
use crate::{Device, RunOptions, Street, Study, in_parallel, threads};
use serde::Serialize;

/// Futures behind the figures: the first look of a study.
const FUTURES: u32 = 100;

/// Which loads add up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// Homes without the devices below.
    Household,
    /// Heat pumps with their heating elements.
    HeatPump,
    /// Charging cars.
    Car,
    /// All of these together.
    All,
}

/// The highest ten minutes of a group on the cold days, on the street as it is and without limits
/// under § 14a: the middle one of 100 futures.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Peak {
    /// The year.
    pub year: u16,
    /// The loads.
    pub group: Group,
    /// How many homes or devices there are in the middle future.
    pub count: u32,
    /// Their highest sum in kW.
    pub kw: f64,
    /// That sum over the sum of their rated powers. Households have none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simultaneity: Option<f64>,
}

/// What one group comes to in one future.
type Found = (u32, f64, f64);

/// The peaks of every group in every year.
pub(crate) fn peaks(street: &Street, study: &Study, options: &RunOptions) -> Vec<Peak> {
    let futures: Vec<u32> = (1..=FUTURES).collect();
    let found = in_parallel(&futures, threads(options), |future| of_future(street, study, *future));
    let mut peaks = Vec::new();
    for (y, year) in study.years.iter().enumerate() {
        for (g, group) in [Group::Household, Group::HeatPump, Group::Car, Group::All].into_iter().enumerate()
        {
            let of = |pick: &dyn Fn(&Found) -> f64| {
                let mut all: Vec<f64> = found.iter().filter_map(|f| f.get(y)?.get(g)).map(pick).collect();
                all.sort_by(f64::total_cmp);
                all.get(all.len().saturating_sub(1) / 2).copied().unwrap_or(0.0)
            };
            let count = of(&|(count, ..)| f64::from(*count)) as u32;
            let rated = matches!(group, Group::HeatPump | Group::Car) && count > 0;
            let share = |(_, kw, rated): &Found| if *rated > 0.0 { kw / rated } else { 0.0 };
            peaks.push(Peak {
                year: *year,
                group,
                count,
                kw: of(&|(_, kw, _)| *kw),
                simultaneity: rated.then(|| of(&share)),
            });
        }
    }
    peaks
}

fn of_future(street: &Street, study: &Study, future: u32) -> Vec<[Found; 4]> {
    let homes: Vec<Home> = (street.connections.iter())
        .flat_map(|c| (0..c.homes).map(move |n| home(street, study, future, c, n)))
        .collect();
    let mut power = [vec![[0.0; 3]; STEPS], vec![[0.0; 3]; STEPS], vec![[0.0; 3]; STEPS]];
    for home in &homes {
        home.add_household(&mut power[0]);
    }
    let mut before = [f64::NEG_INFINITY; 3];
    let mut each = Vec::with_capacity(study.years.len());
    for year in &study.years {
        let shares = Device::ALL.map(|d| street.share(study, d, *year));
        let new = |h: &Home, d: Device| h.has(d, shares[d as usize]) && !h.has(d, before[d as usize]);
        for home in &homes {
            if new(home, Device::HeatPump) {
                home.add_heat_pump(&mut power[1]);
            }
            if new(home, Device::Car) {
                home.add_car(&mut power[2]);
            }
        }
        before = shares;
        let cold = COLD_DAYS * DAY;
        let sum = |g: usize, step: usize| power[g][step].iter().sum::<f64>();
        let peak = |of: &dyn Fn(usize) -> f64| (0..cold).map(of).fold(0.0, f64::max);
        let group = |g: usize, d: Device| {
            let have = || homes.iter().filter(|h| h.has(d, shares[d as usize]));
            (have().count() as u32, peak(&|s| sum(g, s)), have().map(|h| h.rated_kw(d)).sum())
        };
        let count = homes.len() as u32;
        each.push([
            (count, peak(&|s| sum(0, s)), 0.0),
            group(1, Device::HeatPump),
            group(2, Device::Car),
            (count, peak(&|s| (0..3).map(|g| sum(g, s)).sum()), 0.0),
        ]);
    }
    each
}
