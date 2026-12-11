//! The first study of a grid: what the grid tells, and what the planner has to say.

use crate::connect::large_loads;
use crate::problem::{Problem, Text, printable};
use crate::study::Device;
use crate::{Homes, Street, Study, Voltage};
use gridflow::Id;
use std::fmt::Write;

/// What to write when a grid has no zero-sequence impedances.
pub(crate) const CABLE: [&str; 2] = [
    r#"[cable]
neutral = 1.0   # its cross-section relative to a phase: 1.0 for NAYY 4x150, 0.5 for half of it
source = "say how you know, such as: cable register, all NAYY 4x"
date = "2026-12""#,
    r#"[cable]
neutral = 1.0   # Querschnitt im Verhältnis zum Außenleiter: 1.0 bei NAYY 4x150, 0.5 beim halben
source = "woher du das weißt, etwa: Kabelregister, alles NAYY 4x"
date = "2026-12""#,
];

/// What could be done and what it costs, to fill in.
const MEASURES: &str = "# Your rates, laid and fitted. The cost of a fix follows from them.\n\
     # [prices]\n\
     # cable_m = 0                  # euros per metre of second cable\n\
     # transformer = { 400 = 0, 630 = 0 }   # euros by size in kVA: all sizes you use\n\
     # regulated = 0                # what a regulated transformer costs more\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # What could be done, up to eight fixes, each with one measure or several. These rules fit any\n\
     # street; a fix may name a node or a size instead: second_cable_to = 0, transformer_kva = 400.\n\
     # [[fix]]\n\
     # name = \"Second cable\"\n\
     # second_cable = 0.65          # beside every feeder that breaks, over this share of the way\n\
     #\n\
     # [[fix]]\n\
     # name = \"Larger transformer\"\n\
     # transformer_steps = 1        # sizes up in your price list\n\
     #\n\
     # [[fix]]\n\
     # name = \"Cable and transformer\"\n\
     # second_cable = 0.65\n\
     # transformer_steps = 1\n\
     #\n\
     # [[fix]]\n\
     # name = \"Regulated transformer\"\n\
     # regulated_voltage = 1.02\n\
     #\n\
     # [[fix]]\n\
     # name = \"Limits under section 14a\"\n\
     # limit_14a = true             # a bridge only: the duty to reinforce stays\n";

/// A study file for a grid that is refused until growth has figures and a source: none is
/// invented. `name` is the grid file, `years` the years to examine.
///
/// # Errors
/// What is wrong with the grid itself.
pub fn starter(grid_json: &str, name: &str, years: &[u16]) -> Result<String, Vec<Problem>> {
    let mut study = blank(name, years);
    let mut cable = String::new();
    let street = match Street::new(grid_json, &study) {
        Ok(street) => street,
        Err(first) => {
            // The grid may lack nothing but what the planner can state.
            study.cable = Some(crate::Cable { neutral: 1.0, source: "-".into(), date: "2026-01".into() });
            let street = Street::new(grid_json, &study).map_err(|_| first)?;
            let _ = write!(
                cable,
                "\n# {} cables have no zero-sequence impedance, which one-phase loads need. It follows from the\n\
                 # size of the neutral.\n[cable]\nneutral = 1.0   # relative to a phase: 1.0 for NAYY 4x150, 0.5 for half of it\n\
                 source = \"\"     # how you know\ndate = \"\"       # when you looked, such as \"2026-12\"\n",
                street.filled.len()
            );
            street
        }
    };
    let large = large_loads(&street.model, &street.connections, &study);
    let mut text = format!(
        "# A study of {grid}. Fill in what is empty, then run `gridplan check` on this file.\n\
         name = \"\"\n\
         grid = {grid}\n\
         years = {years:?}\n\
         \n\
         # The share of possible futures that may break a limit. Your decision: there is no official\n\
         # figure. 0 is refused.\n\
         accept = 0.0\n\
         seed = 1\n\
         \n\
         # Relative to the rated voltage, at every home and cabinet. EN 50160 gives 0.90 to 1.10;\n\
         # leave room for what medium voltage uses up.\n\
         [voltage]\n\
         min = 0.90\n\
         max = 1.10\n\
         {cable}\n\
         # {homes} loads, and every load is one home unless it is listed here.\n\
         [homes]\n\
         # Homes behind a load, by its id:\n\
         count = {{ }}\n\
         # Loads that are no homes, such as a shop or a farm. They keep the power of the grid file:\n\
         fixed = []\n",
        grid = quoted(name),
        homes = street.homes(),
    );
    if !large.is_empty() {
        let _ = writeln!(text, "# Far larger than the others, look at these: {}", list(&large));
    }
    let roofs: Vec<Id> = street.connections.iter().filter(|c| c.homes == 0).map(|c| c.load).collect();
    if !roofs.is_empty() {
        let _ = writeln!(
            text,
            "# Generators are read as solar systems: {}.\n# List one under `fixed` if it is none.",
            list(&roofs)
        );
    }
    let _ = write!(
        text,
        "\n# Homes that have a device today, by the id of their load. They count towards the shares below.\n\
         [homes.known]\nheat_pump = []\ncar = []\n{}solar = []\n",
        if roofs.is_empty() { "" } else { "# Besides the solar systems of the grid file:\n" }
    );
    text.push_str(
        "\n# The share of all homes with a device, linear between the years you give. The regional scenario\n\
         # of the network expansion plan under § 14d EnWG is a place to look.\n",
    );
    for device in Device::ALL {
        let _ = write!(
            text,
            "[growth.{}]\nshare = {{ }}   # such as {{ {} = 0.05, {} = 0.60 }}\nsource = \"\"\ndate = \"\"\n\n",
            device.key(),
            years.first().unwrap_or(&2030),
            years.last().unwrap_or(&2045)
        );
    }
    text.push_str(MEASURES);
    Ok(text)
}

/// A study of another grid that is like `study`, whose file is `of`: years, limits, growth, prices
/// and the fixes that fit any street stay there, the neutral of cables is copied. Nothing is known
/// about the homes of the new grid. `name` is the grid file.
///
/// # Errors
/// What is wrong with the grid, or what the study does not say about it.
pub fn like(grid_json: &str, name: &str, study: &Study, of: &str) -> Result<String, Vec<Problem>> {
    let stem = name.strip_suffix(".json").unwrap_or(name);
    let mut new = Study {
        name: printable(stem).chars().take(60).collect(),
        grid: name.into(),
        like: Some(of.into()),
        homes: Homes::default(),
        fix: study.fix.iter().filter(|fix| !fix.is_own()).cloned().collect(),
        decision: None,
        ..study.clone()
    };
    let street = Street::new(grid_json, &new)?;
    if street.filled.is_empty() {
        new.cable = None;
    }
    let text = |e: &dyn std::fmt::Display| {
        let message = crate::problem::unread(&e.to_string());
        vec![Problem::new(Text::new("study", "Studie"), message)]
    };
    let mut file = toml::Table::try_from(&new).map_err(|e| text(&e))?;
    // What the other study says stands there only.
    for key in ["years", "accept", "seed", "voltage", "growth", "homes", "prices", "fix"] {
        file.remove(key);
    }
    let file = toml::to_string(&file).map_err(|e| text(&e))?;
    let mut text = format!(
        "# Years, limits, growth, prices and fixes are those of {}.\n# What you state here counts instead, for this street only.\n",
        quoted(of)
    );
    let own: Vec<String> = study.fix.iter().filter(|f| f.is_own()).map(|f| quoted(&f.name)).collect();
    if !own.is_empty() {
        let names = own.join(", ");
        let _ = writeln!(text, "# Not followed, because they name a node, a size or a cost there: {names}");
    }
    let large = large_loads(&street.model, &street.connections, &new);
    if !large.is_empty() {
        let _ = writeln!(
            text,
            "# Loads far larger than the others, perhaps no single home (see homes.count and homes.fixed): {}",
            list(&large)
        );
    }
    Ok(text + "\n" + &file)
}

/// A study that says nothing yet, to read the grid with.
fn blank(grid: &str, years: &[u16]) -> Study {
    let growth = || crate::Growth {
        share: std::iter::once(("2026".to_owned(), 0.0)).collect(),
        source: "-".into(),
        date: "2026-01".into(),
        kw: None,
    };
    Study {
        name: String::new(),
        like: None,
        grid: grid.into(),
        years: years.into(),
        accept: 0.1,
        seed: 1,
        voltage: Voltage { min: 0.9, max: 1.1 },
        cable: None,
        homes: Homes::default(),
        growth: crate::Growths { heat_pump: growth(), car: growth(), solar: growth() },
        prices: None,
        fix: Vec::new(),
        decision: None,
    }
}

/// A TOML string of a file name. What could end it or the line is escaped or replaced.
fn quoted(name: &str) -> String {
    format!("\"{}\"", printable(name).replace('\\', "\\\\").replace('"', "\\\""))
}

fn list(ids: &[Id]) -> String {
    let some: Vec<String> = ids.iter().take(20).map(ToString::to_string).collect();
    format!("{}{}", some.join(", "), if ids.len() > 20 { ", …" } else { "" })
}
