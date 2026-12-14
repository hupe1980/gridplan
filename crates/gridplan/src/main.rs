//! The command line of gridplan.
#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use gridplan::files::{self, Failure, create};
use gridplan_core::area;
use gridplan_core::{Outcome, Problem, RunOptions, Street, Study, Text, text};
use std::fs;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Until which year does a street hold as heat pumps, cars and solar arrive, and what breaks first?
#[derive(Parser)]
#[command(
    version,
    after_help = "Start with `gridplan demo`: an invented street, its answer and its report.\nWith a grid of your own: `gridplan new grid.json`."
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write an invented street to a new folder and answer it
    Demo {
        /// The folder
        #[arg(default_value = "musterstrasse")]
        folder: PathBuf,
    },
    /// Write a study beside a grid, filled with what the grid tells and open where you decide
    New {
        /// The grid: a file of gridflow or pandapower, or a folder of SimBench's tables; with --like also several
        #[arg(required = true)]
        grids: Vec<PathBuf>,
        /// Follow this study beside the grids: a change of its years, limits, growth, prices or fixes then reaches all
        #[arg(long, value_name = "STUDY")]
        like: Option<PathBuf>,
    },
    /// Read a study and its grid and say what was understood
    Check {
        /// The study file (TOML)
        study: PathBuf,
    },
    /// Answer a study
    Run {
        /// The study file (TOML)
        study: PathBuf,
        /// Print the whole outcome as JSON: inputs, sources, counts, every future
        #[arg(long)]
        json: bool,
        /// Worker threads; no effect on the answer [default: all cores]
        #[arg(long)]
        threads: Option<usize>,
    },
    /// Answer a study and write it as a page that calculates again when an assumption changes
    Report {
        /// The study file (TOML)
        study: PathBuf,
        /// The page [default: beside the study, as .html]
        page: Option<PathBuf>,
        /// Leave the grid out; the page then shows the answer and cannot calculate
        #[arg(long)]
        result_only: bool,
        /// Worker threads; no effect on the answer [default: all cores]
        #[arg(long)]
        threads: Option<usize>,
    },
    /// Answer every study in a folder: which street first, and what it costs by when
    Area {
        /// The folder; area.html and area.csv are written into it
        folder: PathBuf,
        /// Also write the report of every street, which the page then links to
        #[arg(long)]
        reports: bool,
        /// Worker threads; no effect on the answer [default: all cores]
        #[arg(long)]
        threads: Option<usize>,
    },
    /// Open one future: its devices, its worst moments
    Future {
        /// The study file (TOML)
        study: PathBuf,
        /// The future's number
        #[arg(value_parser = clap::value_parser!(u32).range(1..))]
        number: u32,
        /// Only this year
        #[arg(long)]
        year: Option<u16>,
        /// With this fix of the study, by its name
        #[arg(long)]
        fix: Option<String>,
        /// Write the grid with the loads of the lowest voltage, for any other program (needs --year)
        #[arg(long, requires = "year")]
        export: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    match command(Args::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Input(problems)) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            ExitCode::from(2)
        }
        Err(Failure::Other(message)) => {
            eprintln!("gridplan: {}", message.en);
            ExitCode::FAILURE
        }
    }
}

fn command(command: Command) -> Result<(), Failure> {
    match command {
        Command::Demo { folder } => {
            fs::create_dir_all(&folder).map_err(|e| Failure::at(&folder, &e))?;
            let study = folder.join("study.toml");
            create(&folder.join("street.json"), gridplan_core::demo::STREET)?;
            create(&study, gridplan_core::demo::STUDY)?;
            report(&study, None, false, &RunOptions::default())?;
            print(&format!("\nChange {} and ask again:\n  gridplan report {0}", study.display()))
        }
        Command::New { grids, like: None } => {
            let [grid] = grids.as_slice() else {
                return Err(Failure::said("several grids need `--like` and a filled study"));
            };
            let study = files::study_of(grid);
            let text =
                gridplan_core::starter(&files::grid(grid)?.json()?, &files::name(grid), &next_years())?;
            create(&study, &text)?;
            print(&format!("Fill in {0}, then run:\n  gridplan check {0}", study.display()))
        }
        Command::New { grids, like: Some(like) } => new_like(&grids, &like),
        Command::Check { study } => {
            let (street, study, _, format) = files::open(&study)?;
            print(&format!("Read as a grid of {}.", format.name()))?;
            print(&text::street(&street))?;
            print(&format!(
                "{} years, {} % accepted, seed {}.",
                study.years.len(),
                study.accept * 100.0,
                study.seed
            ))
        }
        Command::Run { study, json, threads } => {
            let outcome = answer(&study, &RunOptions { threads, ..RunOptions::default() })?;
            if json {
                print(&serde_json::to_string_pretty(&outcome).map_err(|e| Failure::said(e.to_string()))?)
            } else {
                print(&text::answer(&outcome))
            }
        }
        Command::Report { study, page, result_only, threads } => {
            report(&study, page, result_only, &RunOptions { threads, ..RunOptions::default() })
        }
        Command::Area { folder, reports, threads } => {
            answer_area(&folder, reports, &RunOptions { threads, ..RunOptions::default() })
        }
        Command::Future { study, number, year, fix, export } => {
            let (street, study) = open(&study)?;
            let wrong = |message: String| Failure::Input(vec![Problem::new("--fix", Text::same(message))]);
            let street = match &fix {
                None => street,
                Some(name) => {
                    let index = study.fix.iter().position(|f| f.name == *name).ok_or_else(|| {
                        let names: Vec<_> = study.fix.iter().map(|f| f.name.as_str()).collect();
                        wrong(format!("the study has no fix of that name; it has {names:?}"))
                    })?;
                    let laid = gridplan_core::lay(&street, &study, index, &RunOptions::default())?;
                    laid.street.map_err(|why| wrong(format!("it does nothing here: {}", why.en)))?
                }
            };
            let street = &street;
            if let Some(year) = year.filter(|y| !study.years.contains(y)) {
                let message = format!("{year} is not in the study; it has {:?}", study.years);
                return Err(Problem::new("--year", Text::same(message)).into());
            }
            let mut findings =
                gridplan_core::futures(street, &study, number..=number, &RunOptions::default())?;
            findings.retain(|f| year.is_none_or(|y| f.year == y));
            let mut measured = Vec::new();
            for f in &findings {
                measured.extend(gridplan_core::measure(
                    street,
                    &study,
                    number,
                    f.year,
                    &RunOptions::default(),
                )?);
            }
            print(text::future(&findings, &measured, &street.names).trim_end())?;
            let Some((file, finding)) = export.zip(findings.first()) else { return Ok(()) };
            let model = finding.lowest.and_then(|r| gridplan_core::snapshot(street, &study, finding, r.at));
            let model = model.ok_or_else(|| Failure::said("this future has no solution to export"))?;
            create(&file, &serde_json::to_string_pretty(&model).map_err(|e| Failure::said(e.to_string()))?)?;
            print(&format!("\n{} holds the moment of the lowest voltage.", file.display()))
        }
    }
}

/// Writes a study that follows another one beside each grid. One that cannot be written stops no other.
fn new_like(grids: &[PathBuf], like: &Path) -> Result<(), Failure> {
    let mut written = 0;
    for (grid, result) in grids.iter().zip(files::follow(grids, like)?) {
        match result {
            Ok(_) => written += 1,
            Err(failure) => eprintln!(
                "{}: no study written\n  {}",
                grid.display(),
                failure.into_problems().iter().map(ToString::to_string).collect::<Vec<_>>().join("\n  ")
            ),
        }
    }
    let many = if grids.len() == 1 { "study" } else { "studies" };
    let summary = format!("{written} of {} {many} written.", grids.len());
    if written < grids.len() {
        return Err(Failure::said(summary));
    }
    print(&format!("{summary} Answer a folder of them with `gridplan area`."))
}

/// Answers every study in a folder, one after another, and writes the page and the table.
fn answer_area(folder: &Path, reports: bool, options: &RunOptions) -> Result<(), Failure> {
    let studies = files::studies(folder)?;
    if studies.is_empty() {
        return Err(Failure::said(format!("{}: holds no study (*.toml)", folder.display())));
    }
    let (mut streets, mut refused, mut new) = (Vec::new(), Vec::new(), 0);
    for (index, path) in studies.iter().enumerate() {
        let file = files::name(path);
        if std::io::stderr().is_terminal() {
            eprintln!("{} of {}  {file}", index + 1, studies.len());
        }
        match files::answer(path, reports, options) {
            Ok(answer) => {
                new += usize::from(answer.new);
                streets.push(answer.row);
            }
            Err(one) => refused.push(one),
        }
    }
    let area = files::area(folder, streets, refused);
    let [page, table] = files::write_area(folder, &area, reports)?;
    print(&area::text(&area))?;
    let known = area.streets.len() - new;
    if known > 0 {
        print(&format!("\n{known} answered before and unchanged since, {new} calculated."))?;
    }
    print(&format!("\n{} and {} hold this; neither holds a grid.", page.display(), table.display()))?;
    if area.streets.is_empty() {
        return Err(Failure::said("no study was answered"));
    }
    Ok(())
}

/// Answers a study on the terminal and as a page.
fn report(
    path: &Path,
    page: Option<PathBuf>,
    result_only: bool,
    options: &RunOptions,
) -> Result<(), Failure> {
    let page = page.unwrap_or_else(|| path.with_extension("html"));
    let (street, study, grid, _) = files::open(path)?;
    let outcome = gridplan_core::run(&street, &study, options)?;
    let html = gridplan::report::page(&outcome, (!result_only).then_some(grid.as_str()))?;
    gridplan::report::write(&page, &html).map_err(|e| Failure::at(&page, &e))?;
    print(&text::answer(&outcome))?;
    let holds =
        if result_only { "the answer, without the grid" } else { "the answer and the grid it is for" };
    print(&format!("\n{} holds {holds}. Open it in a browser.", page.display()))
}

fn answer(study: &Path, options: &RunOptions) -> Result<Outcome, Failure> {
    let (street, study) = open(study)?;
    Ok(gridplan_core::run(&street, &study, options)?)
}

fn open(path: &Path) -> Result<(Street, Study), Failure> {
    files::open(path).map(|(street, study, ..)| (street, study))
}

/// This year, then every fifth up to 2045.
fn next_years() -> Vec<u16> {
    const SECONDS_OF_A_YEAR: u64 = 31_556_952;
    let since_1970 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let now = 1970 + (since_1970.map_or(0, |d| d.as_secs()) / SECONDS_OF_A_YEAR) as u16;
    std::iter::once(now).chain((2030..=2045).step_by(5).filter(|year| *year > now)).collect()
}

/// Prints to standard output; a reader that has gone away is no error.
fn print(text: &str) -> Result<(), Failure> {
    match writeln!(std::io::stdout().lock(), "{text}") {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.into()),
        _ => Ok(()),
    }
}
