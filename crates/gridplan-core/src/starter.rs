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
const MEASURES: &str = "# Medium voltage where it feeds the street, relative to its rated voltage. Without it, the\n\
     # grid file's source voltage at every moment.\n\
     # [medium_voltage]\n\
     # winter = 1.00                # on the cold days\n\
     # summer = 1.03                # on the clear day, when solar systems feed medium voltage too\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # The highest loading for ten minutes, relative to the rating. Without it, 100 %; many operators\n\
     # allow a transformer more in winter (cyclic loading, IEC 60076-7).\n\
     # [loading]\n\
     # transformer = 1.2\n\
     # cable = 1.0\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # A cap on what new solar systems send into the street, relative to their rated power, such as\n\
     # § 9 EEG 2027's for new rooftop systems. Without it, they feed in all they make. Below 20 kW the\n\
     # EEG's ends when the smart meter is installed and tested: years says how long that takes.\n\
     # [feed_in]\n\
     # solar = 0.5\n\
     # years = 2\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # The reactive power new solar systems draw, by VDE-AR-N 4105:2026: q_u, from the voltage, as\n\
     # they leave the factory, or cos_phi_p, from what they make, where the operator asks for it.\n\
     # Either ends at this cos φ at rated power; 0.95 up to 4.6 kVA, 0.9 above. It lowers the\n\
     # voltage they raise. Without it, they draw none.\n\
     # [reactive]\n\
     # curve = \"q_u\"\n\
     # solar = 0.9\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # The street four-wire, TN-C-S: the neutral rises under one-phase loads and voltages are judged\n\
     # against it. Needs the size of the neutral, cable.neutral.\n\
     # [earthing]\n\
     # customer_ohm = 10            # earthing resistance at every home, such as a foundation earth electrode\n\
     # transformer_ohm = 2          # at the transformer's star point; without it, solid\n\
     # earth_ohm_m = 100            # resistivity of the earth; without it, 100 Ω·m\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # Cars that wait for a cheap window, as with a dynamic tariff. Without it, a car charges when\n\
     # it comes home.\n\
     # [tariff]\n\
     # share = 0.5                  # of cars, waiting for the window\n\
     # from = \"22:00\"               # when it opens; it closes at 06:00\n\
     # spread = 0                   # minutes over which their starts spread: 0 for one price for all\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # Your rates, laid and fitted. The cost of a fix follows from them.\n\
     # [prices]\n\
     # cable_m = 0                  # euros per metre of second cable\n\
     # transformer = { 400 = 0, 630 = 0 }   # euros by size in kVA: all sizes you use\n\
     # regulated = 0                # what a regulated transformer costs more\n\
     # phase_turn = 0               # euros for turning one house connection onto other phases\n\
     # source = \"\"\n\
     # date = \"\"\n\
     \n\
     # How many months before a part is in service the work on it has to begin: planning, permits,\n\
     # delivery and building. The month by which to start follows from them.\n\
     # [lead_time]\n\
     # cable = 0\n\
     # transformer = 0\n\
     # phase_turn = 0\n\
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
     # name = \"Turn phases\"\n\
     # balance_phases = true        # house connections onto other phases; rate: prices.phase_turn\n\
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

/// A study of another grid that is like `study`, whose file is `of`: years, limits, growth, prices,
/// lead times and the fixes that fit any street stay there, the neutral of cables is copied.
/// Nothing is known about the homes of the new grid. `name` is the grid file.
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
        request: Vec::new(),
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
    for key in ["years", "accept", "seed", "voltage", "growth", "homes", "prices", "lead_time", "fix"] {
        file.remove(key);
    }
    let file = toml::to_string(&file).map_err(|e| text(&e))?;
    let mut text = format!(
        "# Years, limits, growth, prices, lead times and fixes are those of {}.\n# What you state here counts instead, for this street only.\n",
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
        loading: None,
        feed_in: None,
        peak_shaving: None,
        reactive: None,
        medium_voltage: None,
        cable: None,
        earthing: None,
        homes: Homes::default(),
        growth: crate::Growths { heat_pump: growth(), car: growth(), solar: growth() },
        tariff: None,
        prices: None,
        lead_time: None,
        fix: Vec::new(),
        request: Vec::new(),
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
