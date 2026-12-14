//! Grids as they are exported: gridflow's JSON, the JSON `pandapower.to_json` writes, or the CSV
//! tables SimBench publishes, turned into gridflow's JSON. A street and a report read only that.
//!
//! SimBench: Meinecke et al., Energies 13(12):3290 (2020).

use gridflow::{Grid, Limits};
use std::collections::BTreeMap;

use crate::Hint;
use crate::problem::{Problem, Text, more_rows, printable, refused};
use crate::street::MAX_ELEMENTS;
use crate::study::MAX_FILE_BYTES;

/// The format of a grid file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// gridflow's JSON.
    Gridflow,
    /// The JSON `pandapower.to_json` writes.
    Pandapower,
    /// A folder of SimBench's CSV tables.
    Simbench,
}

impl Format {
    /// The format of the text of a grid file: pandapower's if its object's `_class` is
    /// `pandapowerNet`, wherever the key stands; otherwise gridflow's, whose reader says what is wrong.
    #[must_use]
    pub fn of(text: &str) -> Format {
        #[derive(serde::Deserialize)]
        struct Head {
            #[serde(rename = "_class")]
            class: Option<String>,
        }
        match serde_json::from_str::<Head>(text) {
            Ok(Head { class: Some(class) }) if class == "pandapowerNet" => Format::Pandapower,
            _ => Format::Gridflow,
        }
    }

    /// Its name, as a planner knows it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Format::Gridflow => "gridflow",
            Format::Pandapower => "pandapower",
            Format::Simbench => "SimBench",
        }
    }
}

/// The names of the SimBench tables gridflow reads, each a file `NAME.csv` of a folder.
#[must_use]
pub fn simbench_tables() -> Vec<&'static str> {
    gridflow::simbench::tables().collect()
}

fn limits() -> Limits {
    Limits { bytes: MAX_FILE_BYTES as usize, elements: MAX_ELEMENTS, ..Limits::default() }
}

/// A grid in gridflow's JSON and what its import filled in where the export leaves a value open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    /// The grid, as `Street::new` reads it.
    pub json: String,
    /// One hint for each kind of value filled in, naming the rows.
    pub assumed: Vec<Hint>,
    /// The names the export gives its elements, by id: what a planner finds again in a GIS.
    pub names: BTreeMap<gridflow::Id, String>,
}

/// The longest name kept, in characters.
const NAME_CHARS: usize = 80;

impl Imported {
    fn of(grid: &Grid) -> Imported {
        // A name is text from the file: kept without control characters, and short.
        let name = |n: &gridflow::Name| (n.id, printable(&n.name).chars().take(NAME_CHARS).collect());
        Imported {
            json: grid.to_json(),
            assumed: hints(grid.assumptions()),
            names: grid.names().iter().map(name).collect(),
        }
    }
}

/// The grid of a file in gridflow's JSON: a gridflow file as it is, a pandapower file converted.
///
/// # Errors
/// Every element or value the file holds that gridflow cannot represent, by table, row and field.
pub fn grid(text: &str) -> Result<Imported, Vec<Problem>> {
    match Format::of(text) {
        Format::Pandapower => {
            let options = gridflow::pandapower::Options::default();
            Grid::from_pandapower_json_with(text, &options, &limits())
                .map(|g| Imported::of(&g))
                .map_err(|e| refused(&e))
        }
        _ => Ok(Imported { json: text.to_owned(), ..Imported::default() }),
    }
}

/// The grid of SimBench's tables, as pairs of a table's name and the text of its file, in gridflow's
/// JSON.
///
/// # Errors
/// Every unknown node or type and every value gridflow cannot represent, by table and row.
pub fn simbench<'a>(tables: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Imported, Vec<Problem>> {
    let options = gridflow::pandapower::Options::default();
    Grid::from_simbench_csv_with(tables, &options, &limits())
        .map(|g| Imported::of(&g))
        .map_err(|e| refused(&e))
}

/// One hint for each kind of assumption: what was taken, in which rows.
fn hints(assumptions: &[gridflow::Assumption]) -> Vec<Hint> {
    let mut kinds: Vec<Vec<&gridflow::Assumption>> = Vec::new();
    for a in assumptions {
        let same = |b: &&gridflow::Assumption| (b.table, b.rule, b.field) == (a.table, a.rule, a.field);
        match kinds.iter_mut().find(|all| same(&all[0])) {
            Some(all) => all.push(a),
            None => kinds.push(vec![a]),
        }
    }
    kinds
        .into_iter()
        .map(|all| {
            let first = all[0];
            let (table, rule) = (first.table, first.rule);
            let (en_more, de_more) = more_rows(all.iter().map(|a| a.index), table);
            let message = printable(&first.message);
            let value = printable(&first.value);
            let field = first.field.map_or(String::new(), |field| format!(" ({field})"));
            let de = match rule {
                "vector_group" => format!("Die Schaltgruppe fehlt; angenommen: {value}, wie bei Ortsnetztrafos üblich"),
                "short_circuit_power" => {
                    format!("Die Kurzschlussleistung des vorgelagerten Netzes fehlt; angenommen: {value}")
                }
                "zero_sequence" => format!(
                    "Ein Wert des Nullsystems{field} fehlt oder lässt sich nicht abbilden; angenommen: {value}"
                ),
                "tap_position" => format!("Die Stufenstellung fehlt; angenommen: {value}"),
                _ => format!("Beim Einlesen angenommen: „{message}“"),
            };
            let row = first.index.map_or(String::new(), |index| format!(" {index}"));
            Hint {
                elements: Vec::new(),
                text: Text::new(format!("{message}{en_more}."), format!("{table}{row}: {de}{de_more}.")),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_is_told_by_the_content() {
        assert_eq!(Format::of(crate::demo::STREET), Format::Gridflow);
        let pandapower = r#"{"_module": "pandapower.auxiliary", "_class": "pandapowerNet", "_object": {}}"#;
        assert_eq!(Format::of(pandapower), Format::Pandapower);
        // Wherever the class stands, and only as the class of the whole file.
        let sorted =
            format!(r#"{{"_object": {{"name": "{}"}}, "_class": "pandapowerNet"}}"#, "é".repeat(400));
        assert_eq!(Format::of(&sorted), Format::Pandapower);
        assert_eq!(Format::of(r#"{"name": "pandapowerNet", "nodes": []}"#), Format::Gridflow);
        assert_eq!(grid(crate::demo::STREET).unwrap().json, crate::demo::STREET);
    }

    #[test]
    fn what_an_import_fills_in_is_one_hint_for_each_kind() {
        let open = |rule, index| gridflow::Assumption {
            table: "trafo",
            index: Some(index),
            field: Some("vk0_percent"),
            rule,
            value: "6".into(),
            message: format!("trafo {index}: zero-sequence short-circuit\u{1b}voltage is blank"),
        };
        let said = hints(&[open("zero_sequence", 0), open("zero_sequence", 1), open("tap_position", 0)]);
        assert_eq!(said.len(), 2);
        assert_eq!(
            said[0].text.en,
            "trafo 0: zero-sequence short-circuit voltage is blank (and 1 more row of trafo)."
        );
        assert!(said[0].text.de.starts_with("trafo 0: Ein Wert des Nullsystems (vk0_percent)"));
    }

    #[test]
    fn simbench_needs_its_nodes() {
        assert!(simbench_tables().contains(&"Node"));
        assert!(!simbench([("Line", "id;nodeA;nodeB;type;length\n")]).unwrap_err().is_empty());
    }
}
