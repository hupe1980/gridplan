//! The report: one HTML file with the outcome and, unless left out, the grid and the module that
//! calculates again in the browser.

use base64::{Engine, engine::general_purpose::STANDARD};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use gridplan_core::{Outcome, Study, area::Area};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Error, Read, Write};
use std::path::Path;
use std::sync::LazyLock;

const PAGE: &str = include_str!("../report/page.html");
const STYLE: &str = include_str!("../report/page.css");
/// Helpers both pages begin with.
const COMMON: &str = include_str!("../report/common.js");
const AREA_PAGE: &str = include_str!("../report/area.html");
const AREA_SCRIPT: &str = include_str!("../report/area.js");
const SCRIPT: &str = include_str!("../report/page.js");
const WORKER: &str = include_str!("../report/worker.js");
pub(crate) const MODULE: &[u8] = include_bytes!("../report/gridplan.wasm");
/// Where the data of a report begin.
const DATA: &str = "id=\"data\">";
/// What every report begins with, and nothing else does.
const MARK: &str = "<!doctype html>\n<!-- gridplan report -->\n";

/// The report. Without a grid it shows the outcome and cannot calculate.
///
/// # Errors
/// The outcome cannot be packed.
pub fn page(outcome: &Outcome, grid: Option<&str>) -> Result<String, Error> {
    let mut outcome = serde_json::to_value(outcome)?;
    round(&mut outcome["findings"]);
    for fix in outcome["fixes"].as_array_mut().into_iter().flatten() {
        round(&mut fix["findings"]);
    }
    // The names of a grid may be addresses: a report without the grid holds none of them.
    if grid.is_none() {
        outcome["names"] = json!({});
    }
    written(&outcome, grid)
}

/// The report for data that are ready for it.
fn written(outcome: &Value, grid: Option<&str>) -> Result<String, Error> {
    let data = packed(json!({ "outcome": outcome, "grid": grid }).to_string().as_bytes())?;
    let module = if grid.is_some() { ready(&PACKED)? } else { "" };
    // What comes from the planner is base64 by now, so no text can end an element or look like
    // a placeholder.
    Ok(blank().replacen("{{data}}", &data, 1).replacen("{{module}}", module, 1))
}

/// The report without data and module.
pub(crate) fn blank() -> &'static str {
    &BLANK
}

static BLANK: LazyLock<String> = LazyLock::new(|| {
    let script = format!("{COMMON}{SCRIPT}");
    let (style, hash) = (allowed(STYLE), allowed(&script));
    let parts = [
        ("{{style-hash}}", style.as_str()),
        ("{{script-hash}}", &hash),
        ("{{style}}", STYLE),
        ("{{worker}}", WORKER),
        ("{{script}}", &script),
    ];
    parts.iter().fold(PAGE.to_owned(), |page, (place, text)| page.replacen(place, text, 1))
});

static PACKED: LazyLock<Result<String, Error>> = LazyLock::new(|| packed(MODULE));

fn ready(packed: &'static Result<String, Error>) -> Result<&'static str, Error> {
    packed.as_deref().map_err(|e| Error::other(e.to_string()))
}

/// Most bytes of the data inside a report that are read back.
const MOST: u64 = 256 << 20;

/// A report with another study of the same question in it, futures untouched. `None` if the old
/// report is not for this grid and question, or its verdicts are not those of `answer`.
pub(crate) fn restated(report: &str, study: &Study, grid: &str, answer: &Value) -> Option<String> {
    let data = report.split_once(DATA)?.1.split_once('<')?.0;
    let mut bytes = Vec::new();
    let packed = STANDARD.decode(data).ok()?;
    GzDecoder::new(packed.as_slice()).take(MOST + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MOST {
        return None;
    }
    let mut data: Value = serde_json::from_slice(&bytes).ok()?;
    let verdicts = |of: &Value| -> Option<Vec<Value>> {
        let fixes = of.get("fixes")?.as_array()?.iter().map(|fixed| fixed.get("verdict").cloned());
        std::iter::once(of.get("verdict").cloned()).chain(fixes).collect()
    };
    let outcome = data.get("outcome")?;
    let before: Study = serde_json::from_value(outcome.get("study")?.clone()).ok()?;
    if before.question() != study.question() {
        return None;
    }
    if data.get("grid")?.as_str() != Some(grid) || verdicts(outcome)? != verdicts(answer)? {
        return None;
    }
    let outcome = data.get_mut("outcome")?;
    gridplan_core::restate(outcome, study)?;
    written(outcome, Some(grid)).ok()
}

/// The page of an area. `reports` tells that every street has its report beside the page.
///
/// # Errors
/// The area cannot be packed.
pub fn area_page(area: &Area, reports: bool) -> Result<String, Error> {
    let data = packed(json!({ "area": area, "reports": reports }).to_string().as_bytes())?;
    let script = format!("{COMMON}{AREA_SCRIPT}");
    let (style, hash) = (allowed(STYLE), allowed(&script));
    let parts = [
        ("{{style-hash}}", style.as_str()),
        ("{{script-hash}}", &hash),
        ("{{style}}", STYLE),
        ("{{script}}", &script),
        ("{{data}}", &data),
    ];
    Ok(parts.iter().fold(AREA_PAGE.to_owned(), |page, (place, text)| page.replacen(place, text, 1)))
}

/// Writes the table of an area. An older table is replaced, any other file is left alone.
///
/// # Errors
/// What the file system says, or the file is none of gridplan's.
pub fn write_table(path: &Path, table: &str) -> Result<(), Error> {
    // With a byte order mark, spreadsheets read the umlauts.
    let mark = format!("\u{feff}{}", gridplan_core::area::TABLE_HEAD);
    replace(path, &format!("\u{feff}{table}"), &mark)
}

/// Writes a page. An older page is replaced, any other file is left alone.
///
/// # Errors
/// What the file system says, or the file is none of gridplan's.
pub fn write(path: &Path, page: &str) -> Result<(), Error> {
    replace(path, page, MARK)
}

/// Writes a file in one step, over an older one only if that begins with the mark.
fn replace(path: &Path, content: &str, mark: &str) -> Result<(), Error> {
    match std::fs::File::open(path) {
        Ok(file) => {
            let mut start = Vec::new();
            file.take(mark.len() as u64).read_to_end(&mut start)?;
            if start != mark.as_bytes() {
                return Err(Error::other("exists and is not from gridplan; nothing is overwritten"));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    crate::files::write(path, content)
}

/// Six decimals are plenty on a page, and a third of the size.
fn round(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(round),
        Value::Object(fields) => fields.values_mut().for_each(round),
        Value::Number(number) if number.is_f64() => {
            *value = json!(number.as_f64().map(|n| (n * 1e6).round() / 1e6));
        }
        _ => {}
    }
}

fn packed(bytes: &[u8]) -> Result<String, Error> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    Ok(STANDARD.encode(encoder.finish()?))
}

/// How a content security policy names the one text it lets run.
fn allowed(text: &str) -> String {
    format!("sha256-{}", STANDARD.encode(Sha256::digest(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridplan_core::{RunOptions, Street, Study, demo, run};

    /// The data a page holds.
    fn data(page: &str) -> Value {
        let packed = STANDARD.decode(page.split_once(DATA).unwrap().1.split_once('<').unwrap().0).unwrap();
        let mut bytes = Vec::new();
        GzDecoder::new(packed.as_slice()).read_to_end(&mut bytes).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[test]
    fn a_page_without_the_grid_holds_no_names_of_its_elements() {
        let study = Study::from_toml(
            &demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2045]"),
        )
        .unwrap();
        let study = Study { fix: Vec::new(), decision: None, ..study };
        let mut street = Street::new(demo::STREET, &study).unwrap();
        street.names.insert(124, "Hauptstraße 12".into());
        let outcome = run(&street, &study, &RunOptions::default()).unwrap();
        let with = data(&page(&outcome, Some(demo::STREET)).unwrap());
        assert_eq!(with["outcome"]["names"]["124"], "Hauptstraße 12");
        let without = page(&outcome, None).unwrap();
        assert_eq!(data(&without)["outcome"]["names"], json!({}));
    }

    #[test]
    fn the_page_begins_with_the_mark_and_its_parts_end_no_element() {
        assert!(super::PAGE.starts_with(super::MARK) && super::AREA_PAGE.starts_with(super::MARK));
        for part in [super::STYLE, super::COMMON, super::SCRIPT, super::WORKER, super::AREA_SCRIPT] {
            assert!(!part.contains("</") && !part.contains("{{") && !part.contains("<!--"));
        }
    }
}
