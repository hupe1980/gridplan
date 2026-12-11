//! The command line as a planner uses it.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn gridplan(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gridplan")).current_dir(folder).args(args).output().unwrap()
}

/// A folder of its own for every test.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn the_demonstration_answers_and_can_be_run_again() {
    let at = folder("demo");
    let demo = gridplan(&at, &["demo"]);
    assert_eq!(demo.status.code(), Some(0), "{}", text(&demo.stderr));
    let answer = text(&demo.stdout);
    assert!(answer.starts_with("Holds until 2030.\nIn 2035 a limit breaks in "), "{answer}");
    assert!(answer.contains("musterstrasse/study.html holds the answer and the grid"), "{answer}");
    let again = gridplan(&at, &["run", "musterstrasse/study.toml", "--threads", "2"]);
    assert!(answer.starts_with(&text(&again.stdout)), "{}", text(&again.stdout));
}

#[test]
fn nothing_is_overwritten() {
    let at = folder("overwrite");
    std::fs::create_dir(at.join("mine")).unwrap();
    std::fs::write(at.join("mine/study.toml"), "mine").unwrap();
    let demo = gridplan(&at, &["demo", "mine"]);
    assert_eq!(demo.status.code(), Some(1));
    assert!(text(&demo.stderr).contains("nothing is overwritten"));
    assert_eq!(std::fs::read_to_string(at.join("mine/study.toml")).unwrap(), "mine");
}

#[test]
fn only_a_report_is_replaced_by_a_report() {
    let at = folder("report");
    // A short study: what it says is tested elsewhere.
    let study = gridplan_core::demo::STUDY.split("[[fix]]").next().unwrap();
    let study = study.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2026]");
    std::fs::write(at.join("study.toml"), study).unwrap();
    std::fs::write(at.join("street.json"), gridplan_core::demo::STREET).unwrap();
    let report = |args: &[&str]| gridplan(&at, &[&["report", "study.toml"], args].concat());

    std::fs::write(at.join("mine.html"), "<!doctype html>\n<p>mine").unwrap();
    let refused = report(&["mine.html"]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(text(&refused.stderr).contains("is not from gridplan"), "{}", text(&refused.stderr));
    assert_eq!(std::fs::read_to_string(at.join("mine.html")).unwrap(), "<!doctype html>\n<p>mine");

    assert!(text(&report(&[]).stdout).contains("the answer and the grid"));
    let whole = std::fs::read(at.join("study.html")).unwrap();
    // The same study gives the same file, and the smaller one replaces it.
    assert!(report(&["--threads", "1"]).status.success());
    assert_eq!(std::fs::read(at.join("study.html")).unwrap(), whole);
    assert!(text(&report(&["--result-only"]).stdout).contains("without the grid"));
    assert!(std::fs::read(at.join("study.html")).unwrap().len() < whole.len() / 4);
}

#[test]
fn bad_input_ends_with_2_and_every_problem() {
    let at = folder("refused");
    let study =
        gridplan_core::demo::STUDY.replace("accept = 0.10", "accept = 2").replace("max = 1.10", "max = 1");
    std::fs::write(at.join("study.toml"), study).unwrap();
    let run = gridplan(&at, &["run", "study.toml"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(run.stdout.is_empty());
    let problems = text(&run.stderr);
    assert!(problems.contains("accept: ") && problems.contains("voltage.max: "), "{problems}");
}

#[test]
fn an_exported_moment_gives_the_same_voltage_again() {
    let at = folder("export");
    assert!(gridplan(&at, &["demo", "."]).status.success());
    let args = ["future", "study.toml", "7", "--year", "2035", "--export", "evening.json"];
    let future = gridplan(&at, &args);
    assert_eq!(future.status.code(), Some(0), "{}", text(&future.stderr));
    let shown = text(&future.stdout);
    let line = shown.lines().find(|l| l.contains("lowest voltage")).unwrap();
    let lowest: f64 = line.split_whitespace().nth(2).unwrap().parse().unwrap();

    let grid = gridflow::Grid::from_json(&std::fs::read_to_string(at.join("evening.json")).unwrap()).unwrap();
    let options = gridflow::Options { symmetry: gridflow::Symmetry::Asymmetric, ..Default::default() };
    let solved = grid.solve(&options).unwrap();
    let nodes = solved.nodes();
    let again = (0..nodes.len()).map(|r| nodes.u_pu()[r]).fold(f64::MAX, f64::min);
    assert!((again - lowest).abs() < 0.0006, "{again} {lowest}");
}

#[test]
fn a_future_is_opened_with_a_fix() {
    let at = folder("fix");
    assert!(gridplan(&at, &["demo", "."]).status.success());
    let open = |fix: &[&str]| {
        let args = [&["future", "study.toml", "7", "--year", "2035"], fix].concat();
        let out = gridplan(&at, &args);
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let (_, without, _) = open(&[]);
    let (code, with, _) = open(&["--fix", "Zweites Kabel", "--export", "fixed.json"]);
    assert_eq!(code, Some(0));
    let devices = |shown: &str| shown.lines().next().unwrap().split_once(": ").unwrap().1.to_owned();
    assert_eq!(devices(&with), devices(&without));
    assert_ne!(with, without);
    let grid = std::fs::read_to_string(at.join("fixed.json")).unwrap();
    assert_eq!(gridflow::Grid::from_json(&grid).unwrap().model().lines.len(), 50 + 16);
    let (code, _, problem) = open(&["--fix", "another"]);
    assert_eq!(code, Some(2));
    assert!(problem.contains("Zweites Kabel"), "{problem}");
}

#[test]
fn the_documentation_shows_the_study_of_the_demonstration() {
    let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/content/docs/study.md");
    let page = std::fs::read_to_string(page).unwrap();
    let shown = page.split("```toml\n").nth(1).unwrap().split("```").next().unwrap();
    assert_eq!(shown, gridplan_core::demo::STUDY);
}

#[test]
fn a_new_study_is_filled_in_and_answered() {
    let at = folder("new");
    std::fs::write(at.join("street.json"), gridplan_core::demo::STREET).unwrap();
    let early = gridplan(&at, &["check", "street.json"]);
    assert!(text(&early.stderr).contains("gridplan new street.json"), "{}", text(&early.stderr));
    let new = gridplan(&at, &["new", "street.json"]);
    assert_eq!(new.status.code(), Some(0), "{}", text(&new.stderr));
    assert!(text(&new.stdout).contains("gridplan check street.toml"));
    let check = gridplan(&at, &["check", "street.toml"]);
    assert_eq!(check.status.code(), Some(2), "open figures are refused");
    let open = text(&check.stderr);
    for place in ["accept", "growth.heat_pump.share", "growth.car.source", "growth.solar.date"] {
        assert!(open.contains(place), "{open}");
    }
    let study = std::fs::read_to_string(at.join("street.toml")).unwrap();
    let filled = study
        .replace("accept = 0.0", "accept = 0.1")
        .replace("share = { }", "share = { 2030 = 0.1 }")
        .replace("source = \"\"", "source = \"mine\"")
        .replace("date = \"\"", "date = \"2026-12\"");
    std::fs::write(at.join("street.toml"), &filled).unwrap();
    assert_eq!(gridplan(&at, &["check", "street.toml"]).status.code(), Some(0));
    assert_eq!(gridplan(&at, &["new", "street.json"]).status.code(), Some(1), "nothing is replaced");
    assert_eq!(std::fs::read_to_string(at.join("street.toml")).unwrap(), filled);
}

#[test]
fn an_area_is_answered_in_order_and_names_what_is_missing() {
    let at = folder("area");
    std::fs::create_dir(at.join("streets")).unwrap();
    let study = gridplan_core::demo::STUDY.split("[[fix]]").next().unwrap();
    let study = study.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2026, 2045]");
    let write = |name: &str, text: &str| std::fs::write(at.join(name), text).unwrap();
    write("streets/late.toml", &study.replace("accept = 0.10", "accept = 0.5"));
    write("streets/street.json", gridplan_core::demo::STREET);
    write("streets/gone.toml", &study.replace("street.json", "gone.json"));
    write("streets/notes.txt", "not a study");
    let whole = at.join("streets");
    let area = gridplan(&at, &["area", whole.to_str().unwrap(), "--reports"]);
    assert_eq!(area.status.code(), Some(0), "{}", text(&area.stderr));
    let answer = text(&area.stdout);
    assert!(answer.starts_with("1 street answered. 1 could not be, see below."), "{answer}");
    let (page, table) = (whole.join("area.html"), whole.join("area.csv"));
    assert!(whole.join("late.html").is_file() && page.is_file());
    let table = std::fs::read_to_string(table).unwrap();
    assert!(table.contains("\"gone.toml\"") && table.contains("gone.json: not found"), "{table}");
    assert!(!table.contains(whole.to_str().unwrap()), "{table}");

    // Its own files are replaced, others are not.
    assert!(gridplan(&at, &["area", "streets"]).status.success());
    write("streets/area.csv", "mine");
    let refused = gridplan(&at, &["area", "streets"]);
    assert!(text(&refused.stderr).contains("nothing is overwritten"), "{}", text(&refused.stderr));
    assert_eq!(gridplan(&at, &["area", "."]).status.code(), Some(1));
}

/// What a street is asked stays in the folder, what it costs is put in anew.
#[test]
fn another_rate_changes_answer_and_report_to_those_of_a_calculation() {
    let at = folder("rates");
    let study =
        gridplan_core::demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2035]");
    let changed = study.replace("cable_m = 150", "cable_m = 99").replace("Musterstraße", "Nebenweg");
    for name in ["kept", "new"] {
        std::fs::create_dir(at.join(name)).unwrap();
        std::fs::write(at.join(name).join("street.json"), gridplan_core::demo::STREET).unwrap();
    }
    let put = |name: &str, text: &str| std::fs::write(at.join(name).join("a.toml"), text).unwrap();
    let file = |name: &str, file: &str| std::fs::read(at.join(name).join(file)).unwrap();
    let area = |name: &str, args: &[&str]| {
        let out = gridplan(&at, &[&["area", name], args].concat());
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        text(&out.stdout)
    };
    put("kept", &study);
    put("new", &changed);
    area("kept", &["--reports"]);
    area("new", &["--reports"]);
    put("kept", &changed);
    assert!(area("kept", &[]).contains("1 answered before and unchanged since, 0 calculated"));
    // The report was not asked for then; it is not forgotten.
    assert!(area("kept", &["--reports"]).contains("0 calculated"));
    for name in ["a.html", "area.csv", ".gridplan/a.toml.json"] {
        assert!(file("kept", name) == file("new", name), "{name}");
    }

    // A report that is cut, or of another street, is written from a calculation.
    let whole = file("kept", "a.html");
    let other = changed.replace("seed = 1", "seed = 2");
    put("new", &other);
    area("new", &["--reports"]);
    let data = whole.windows(10).position(|at| at == b"id=\"data\">").unwrap();
    for wrong in [&whole[..data + 1000], &file("new", "a.html")] {
        put("kept", &study);
        std::fs::write(at.join("kept/a.html"), wrong).unwrap();
        let said = area("kept", &["--reports"]);
        assert!(!said.contains("answered before"), "{} bytes: {said}", wrong.len());
        put("kept", &changed);
        area("kept", &["--reports"]);
        assert!(file("kept", "a.html") == whole);
    }
}

#[test]
fn many_grids_take_over_the_assumptions_of_one_study() {
    let at = folder("like");
    std::fs::write(at.join("first.toml"), gridplan_core::demo::STUDY).unwrap();
    for name in ["a.json", "b.json"] {
        std::fs::write(at.join(name), gridplan_core::demo::STREET).unwrap();
    }
    std::fs::write(at.join("broken.json"), "{").unwrap();
    assert_eq!(gridplan(&at, &["new", "a.json", "b.json"]).status.code(), Some(1));
    let new = gridplan(&at, &["new", "a.json", "broken.json", "b.json", "--like", "first.toml"]);
    assert_eq!(new.status.code(), Some(1));
    let problems = text(&new.stderr);
    assert!(problems.contains("broken.json") && problems.contains("2 of 3 studies written"), "{problems}");
    assert!(gridplan(&at, &["check", "a.toml"]).status.success());
    assert!(gridplan(&at, &["check", "b.toml"]).status.success());
    std::fs::create_dir_all(at.join("elsewhere")).unwrap();
    std::fs::write(at.join("elsewhere/c.json"), gridplan_core::demo::STREET).unwrap();
    let apart = gridplan(&at, &["new", "elsewhere/c.json", "--like", "first.toml"]);
    assert!(text(&apart.stderr).contains("put the grid beside first.toml"), "{}", text(&apart.stderr));
}
