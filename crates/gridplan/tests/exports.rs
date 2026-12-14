//! Grids as pandapower and SimBench export them. The invented street in `exports/` is written by
//! `tools/checks/exports.py`, by pandapower and simbench themselves.
#![allow(clippy::unwrap_used, clippy::panic)]

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const EXPORTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/exports");

fn gridplan(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gridplan")).current_dir(folder).args(args).output().unwrap()
}

/// A folder of its own with both exports of the street.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("street")).unwrap();
    let exports = Path::new(EXPORTS);
    std::fs::copy(exports.join("street.pandapower.json"), folder.join("street.pandapower.json")).unwrap();
    for table in std::fs::read_dir(exports.join("street")).unwrap() {
        let table = table.unwrap().path();
        std::fs::copy(&table, folder.join("street").join(table.file_name().unwrap())).unwrap();
    }
    folder
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Writes the study of a grid with `gridplan new` and fills in what only a planner knows.
fn study(at: &Path, grid: &str, study: &str) {
    let new = gridplan(at, &["new", grid]);
    assert_eq!(new.status.code(), Some(0), "{}", text(&new.stderr));
    let mut written = std::fs::read_to_string(at.join(study)).unwrap();
    written = written.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2026, 2035]");
    written = written.replace("accept = 0.0", "accept = 0.1");
    written = written
        .replace("source = \"\"", "source = \"invented\"")
        .replace("date = \"\"", "date = \"2026-12\"");
    for (device, share) in [("heat_pump", "2026 = 0.05, 2045 = 0.80"), ("car", "2026 = 0.05, 2045 = 0.90")] {
        written = written.replace(
            &format!("[growth.{device}]\nshare = {{ }}"),
            &format!("[growth.{device}]\nshare = {{ {share} }}"),
        );
    }
    written = written
        .replace("[growth.solar]\nshare = { }", "[growth.solar]\nshare = { 2026 = 0.10, 2045 = 0.40 }");
    std::fs::write(at.join(study), written).unwrap();
}

fn run(at: &Path, study: &str) -> Value {
    let run = gridplan(at, &["run", study, "--json"]);
    assert_eq!(run.status.code(), Some(0), "{}", text(&run.stderr));
    serde_json::from_slice(&run.stdout).unwrap()
}

#[test]
fn the_same_street_answers_the_same_from_pandapower_and_from_simbench() {
    let at = folder("exports-same");
    study(&at, "street.pandapower.json", "street.pandapower.toml");
    study(&at, "street", "street.toml");
    let check = gridplan(&at, &["check", "street.pandapower.toml"]);
    assert!(
        text(&check.stdout).starts_with("Read as a grid of pandapower.\n12 homes on 12 loads"),
        "{}",
        text(&check.stdout)
    );
    let check = gridplan(&at, &["check", "street.toml"]);
    assert!(text(&check.stdout).starts_with("Read as a grid of SimBench.\n"), "{}", text(&check.stdout));

    let (pandapower, simbench) = (run(&at, "street.pandapower.toml"), run(&at, "street.toml"));
    assert_eq!(pandapower["verdict"], simbench["verdict"]);
    assert_ne!(pandapower["verdict"]["first_break"], Value::Null, "the street breaks somewhere");
    // Only SimBench's tables leave the windings of the transformer open, and the answer says so.
    let hints = |answer: &Value| {
        answer["hints"].as_array().unwrap().iter().map(|h| h["text"]["en"].to_string()).collect::<Vec<_>>()
    };
    assert!(hints(&pandapower).iter().all(|h| !h.contains("vector group")));
    assert!(hints(&simbench).iter().any(|h| h.contains("Dyn5")), "{:?}", hints(&simbench));

    // Both name the element that breaks first as the export does, and the answer says so.
    let first = pandapower["verdict"]["first_break"]["element"].as_u64().unwrap().to_string();
    let named = |answer: &Value| answer["names"][&first].as_str().map(str::to_owned);
    assert!(named(&pandapower).is_some_and(|n| n.starts_with("LV1 ")), "{:?}", named(&pandapower));
    assert_eq!(named(&pandapower), named(&simbench));
    let said = text(&gridplan(&at, &["run", "street.pandapower.toml"]).stdout);
    assert!(said.contains(&format!("{first} \"{}\"", named(&pandapower).unwrap())), "{said}");
    let shown = text(&gridplan(&at, &["future", "street.pandapower.toml", "1"]).stdout);
    assert!(shown.contains(" \"LV1 "), "{shown}");

    // The report holds the grid in gridflow's format, which the page reads.
    let report = gridplan(&at, &["report", "street.pandapower.toml"]);
    assert_eq!(report.status.code(), Some(0), "{}", text(&report.stderr));
    let page = std::fs::read_to_string(at.join("street.pandapower.html")).unwrap();
    assert!(!page.contains("pandapowerNet"));
}

#[test]
fn what_an_import_cannot_represent_is_named_by_table_row_and_field() {
    let at = folder("exports-refused");
    study(&at, "street.pandapower.json", "street.pandapower.toml");
    let file = at.join("street.pandapower.json");
    let broken = std::fs::read_to_string(&file).unwrap().replacen(
        r#"[\"LV1 Line 1\",\"NAYY 4x50 SE\",1,2,0.1,0.642,0.083"#,
        r#"[\"LV1 Line 1\",\"NAYY 4x50 SE\",1,2,0.1,\"much\",\"little\""#,
        1,
    );
    std::fs::write(&file, broken).unwrap();
    let check = gridplan(&at, &["check", "street.pandapower.toml"]);
    assert_eq!(check.status.code(), Some(2), "{}", text(&check.stdout));
    let said = text(&check.stderr);
    // Each field of the row is named, and one row is not counted as more.
    assert!(said.contains("grid, line 0, r_ohm_per_km:"), "{said}");
    assert!(said.contains("grid, line 0, x_ohm_per_km:"), "{said}");
    assert!(!said.contains("more row"), "{said}");
    assert!(!said.contains("Netz"), "the command line speaks English: {said}");

    // A name with an escape sequence reaches the terminal without it.
    study(&at, "street", "street.toml");
    let lines = at.join("street/Line.csv");
    let broken =
        std::fs::read_to_string(&lines).unwrap().replacen(";LV1 Bus 1;", ";LV1 Bus \u{1b}[31m99;", 1);
    std::fs::write(&lines, broken).unwrap();
    let check = gridplan(&at, &["check", "street.toml"]);
    assert_eq!(check.status.code(), Some(2));
    let said = text(&check.stderr);
    assert!(said.contains("LV1 Bus"), "{said}");
    assert!(!said.contains('\u{1b}'), "{said:?}");
}

#[test]
fn a_grid_is_in_a_known_format_and_a_folder_of_bounded_size() {
    let at = folder("exports-folder");
    std::fs::write(at.join("other.json"), r#"{"buses": 3}"#).unwrap();
    let new = gridplan(&at, &["new", "other.json"]);
    assert_eq!(new.status.code(), Some(2));
    assert!(
        text(&new.stderr).contains("is neither a file of pandapower nor gridflow's JSON"),
        "{}",
        text(&new.stderr)
    );

    std::fs::create_dir(at.join("empty")).unwrap();
    let new = gridplan(&at, &["new", "empty"]);
    assert_eq!(new.status.code(), Some(2));
    assert!(
        text(&new.stderr).contains("a folder needs SimBench's tables, Node.csv at least"),
        "{}",
        text(&new.stderr)
    );

    let nodes = at.join("street/Node.csv");
    let file = std::fs::File::options().append(true).open(&nodes).unwrap();
    file.set_len(gridplan_core::MAX_FILE_BYTES + 1).unwrap();
    let new = gridplan(&at, &["new", "street"]);
    assert_eq!(new.status.code(), Some(2));
    assert!(text(&new.stderr).contains("Node.csv: is larger than 64 MiB"), "{}", text(&new.stderr));

    let check = gridplan(&at, &["check", "street"]);
    assert!(text(&check.stderr).contains("is a folder, not a study"), "{}", text(&check.stderr));

    // A table SimBench's reader cannot read is named as SimBench's, not as an unknown format.
    std::fs::write(&nodes, "id;vmR\n\"open;0.4\n").unwrap();
    let new = gridplan(&at, &["new", "street"]);
    assert_eq!(new.status.code(), Some(2));
    assert!(text(&new.stderr).contains("cannot be read as SimBench"), "{}", text(&new.stderr));
}

#[test]
fn the_study_of_the_folder_one_stands_in_is_named_after_it() {
    let at = folder("exports-here");
    let new = gridplan(&at.join("street"), &["new", "."]);
    assert_eq!(new.status.code(), Some(0), "{}", text(&new.stderr));
    let written = std::fs::read_to_string(at.join("street.toml")).unwrap();
    assert!(written.contains("grid = \"street\""), "{written}");
}

#[test]
fn a_changed_table_is_calculated_again() {
    let at = folder("exports-changed");
    study(&at, "street", "street.toml");
    let area = |at: &Path| text(&gridplan(at, &["area", "."]).stdout);
    area(&at);
    assert!(area(&at).contains("1 answered before and unchanged since, 0 calculated."));
    let loads = at.join("street/Load.csv");
    let changed = std::fs::read_to_string(&loads).unwrap().replacen("0.002", "0.003", 1);
    std::fs::write(&loads, changed).unwrap();
    assert!(!area(&at).contains("answered before"), "a changed table is a changed grid");
}

#[test]
fn a_name_from_an_export_is_printable_and_short() {
    let file = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/exports/street.pandapower.json"),
    )
    .unwrap();
    let odd = format!("\\\\u001b[31m{}", "x".repeat(300));
    let imported = gridplan_core::import::grid(&file.replace("LV1 Bus 6", &odd)).unwrap();
    let name = imported.names.values().find(|n| n.contains("xxx")).unwrap();
    assert!(!name.chars().any(char::is_control), "{name:?}");
    assert_eq!(name.chars().count(), 80);
}
