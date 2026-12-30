//! Studies, grids and answers as files.

use crate::report;
use gridplan_core::area::{self, Area, AreaStreet, Refused};
use gridplan_core::import::{self, Format, Imported};
use gridplan_core::{MAX_FILE_BYTES, Outcome, Problem, RunOptions, Street, Study, Text};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::fs;
use std::io::{Error, ErrorKind, Read, Write as _};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::LazyLock;

/// The page of an area, in its folder.
pub const AREA_PAGE: &str = "area.html";
/// The table of an area, in its folder.
pub const AREA_TABLE: &str = "area.csv";

/// Where answers are kept, in the folder of their studies. It can be deleted at any time.
pub const KEPT: &str = ".gridplan";

/// What calculates: the programs that read the grid and the module, which is large and the same for
/// every street. An answer of another program is no answer: it may read the same grid differently.
static PROGRAM: LazyLock<String> = LazyLock::new(|| {
    let versions = [env!("CARGO_PKG_VERSION"), gridplan_core::GRIDFLOW];
    fingerprint(&[versions[0].as_bytes(), versions[1].as_bytes(), report::MODULE])
});
/// What a report is made of besides its data.
static PAGE: LazyLock<String> = LazyLock::new(|| fingerprint(&[report::blank().as_bytes()]));

/// Why there is no answer.
#[derive(Debug)]
pub enum Failure {
    /// The input is refused; every problem is listed.
    Input(Vec<Problem>),
    /// Something else, such as a file that cannot be read.
    Other(Text),
}

impl Failure {
    /// A failure in words only the command line says.
    pub fn said(message: impl Into<String>) -> Failure {
        Failure::Other(Text::same(message))
    }

    /// What is wrong, as problems.
    pub fn into_problems(self) -> Vec<Problem> {
        match self {
            Failure::Input(problems) => problems,
            Failure::Other(message) => vec![Problem::new(Text::new("file", "Datei"), message)],
        }
    }

    /// A failure with a file, in words.
    pub fn at(path: &Path, error: &Error) -> Failure {
        let path = path.display();
        let [en, de] = match error.kind() {
            ErrorKind::AlreadyExists => {
                ["exists already; nothing is overwritten", "gibt es schon; nichts wird überschrieben"]
                    .map(str::to_owned)
            }
            ErrorKind::NotFound => ["not found", "nicht gefunden"].map(str::to_owned),
            _ => {
                [error.to_string(), format!("lässt sich nicht öffnen oder schreiben. Die Meldung: „{error}“")]
            }
        };
        Failure::Other(Text::new(format!("{path}: {en}"), format!("{path}: {de}")))
    }
}

impl Failure {
    /// The problems of one file, each with the file's name before its place.
    #[must_use]
    pub fn in_file(self, file: &str) -> Failure {
        let within = |problem: Problem| {
            let Problem { place, message } = problem;
            Problem::new(Text::new(format!("{file}, {}", place.en), format!("{file}, {}", place.de)), message)
        };
        match self {
            Failure::Input(problems) => Failure::Input(problems.into_iter().map(within).collect()),
            other @ Failure::Other(_) => other,
        }
    }
}

impl From<Vec<Problem>> for Failure {
    fn from(problems: Vec<Problem>) -> Failure {
        Failure::Input(problems)
    }
}

impl From<Problem> for Failure {
    fn from(problem: Problem) -> Failure {
        Failure::Input(vec![problem])
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Failure {
        Failure::Other(wrong(&error))
    }
}

/// What another program says, which has no German text.
fn wrong(error: &impl std::fmt::Display) -> Text {
    Text::new(error.to_string(), format!("Das ging schief. Die Meldung: „{error}“"))
}

fn unreadable() -> Text {
    Text::new("the answer cannot be read back", "Die Antwort lässt sich nicht zurücklesen.")
}

/// Reads a text file up to [`MAX_FILE_BYTES`].
///
/// # Errors
/// A file that cannot be read, is too large or no text.
pub fn read(path: &Path) -> Result<String, Failure> {
    let mut bytes = Vec::new();
    let file = fs::File::open(path).map_err(|e| Failure::at(path, &e))?;
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| Failure::at(path, &e))?;
    let problem = |en: String, de: String| Problem::new(path.display().to_string(), Text::new(en, de));
    if bytes.len() as u64 > MAX_FILE_BYTES {
        let most = MAX_FILE_BYTES >> 20;
        let [en, de] = [format!("is larger than {most} MiB"), format!("Ist größer als {most} MiB.")];
        return Err(problem(en, de).into());
    }
    let no_text = |_| problem("is no UTF-8 text".into(), "Ist kein Text in UTF-8.".into());
    String::from_utf8(bytes).map_err(|e| no_text(e).into())
}

/// A grid as its files hold it: one file, or the tables of a SimBench folder.
pub enum GridFile {
    /// A file in gridflow's or pandapower's format.
    File(String),
    /// SimBench's tables by name, those the folder has.
    Tables(Vec<(&'static str, String)>),
}

impl GridFile {
    /// Its format.
    pub fn format(&self) -> Format {
        match self {
            GridFile::File(text) => Format::of(text),
            GridFile::Tables(_) => Format::Simbench,
        }
    }

    /// What the files hold, as parts of a fingerprint.
    fn parts(&self) -> Vec<&[u8]> {
        match self {
            GridFile::File(text) => vec![text.as_bytes()],
            GridFile::Tables(tables) => {
                tables.iter().flat_map(|(name, text)| [name.as_bytes(), text.as_bytes()]).collect()
            }
        }
    }

    /// The grid in gridflow's JSON, with what its import filled in.
    ///
    /// # Errors
    /// Everything an import cannot represent.
    pub fn import(&self) -> Result<Imported, Vec<Problem>> {
        match self {
            GridFile::File(text) => import::grid(text),
            GridFile::Tables(tables) => {
                import::simbench(tables.iter().map(|(name, text)| (*name, text.as_str())))
            }
        }
    }

    /// The grid in gridflow's JSON.
    ///
    /// # Errors
    /// Everything an import cannot represent.
    pub fn json(&self) -> Result<String, Vec<Problem>> {
        self.import().map(|imported| imported.json)
    }
}

/// The street of a study on an imported grid, with what the import filled in among its hints.
///
/// # Errors
/// Everything wrong with the grid or the study's statements about it.
pub fn street(grid: &Imported, study: &Study) -> Result<Street, Vec<Problem>> {
    let mut street = Street::new(&grid.json, study)?;
    street.hints.extend(grid.assumed.iter().cloned());
    street.names.clone_from(&grid.names);
    Ok(street)
}

/// Reads the grid a study or a command names: a file, or a folder of SimBench's CSV tables. Each file
/// and the tables together are bounded by [`MAX_FILE_BYTES`].
///
/// # Errors
/// A file or table that cannot be read or is too large, a folder without SimBench's nodes.
pub fn grid(path: &Path) -> Result<GridFile, Failure> {
    if !path.is_dir() {
        return Ok(GridFile::File(read(path)?));
    }
    let problem =
        |en: String, de: String| Failure::from(Problem::new(path.display().to_string(), Text::new(en, de)));
    let too_large = || {
        let most = MAX_FILE_BYTES >> 20;
        problem(
            format!("its tables are larger than {most} MiB together"),
            format!("Seine Tabellen sind zusammen größer als {most} MiB."),
        )
    };
    let mut tables = Vec::new();
    let mut size = 0;
    for name in import::simbench_tables() {
        let file = path.join(format!("{name}.csv"));
        if file.is_file() {
            // Counted before reading, so a folder of large tables is refused without being read. A
            // table too large by itself is refused by `read`, with its name.
            let len = fs::metadata(&file).map_or(0, |m| m.len());
            if len <= MAX_FILE_BYTES {
                size += len;
                if size > MAX_FILE_BYTES {
                    return Err(too_large());
                }
            }
            tables.push((name, read(&file)?));
        }
    }
    if !tables.iter().any(|(name, _)| *name == "Node") {
        return Err(problem(
            "is no grid: a folder needs SimBench's tables, Node.csv at least".into(),
            "Ist kein Netz: Ein Ordner braucht die Tabellen von SimBench, mindestens Node.csv.".into(),
        ));
    }
    if tables.iter().map(|(_, text)| text.len() as u64).sum::<u64>() > MAX_FILE_BYTES {
        return Err(too_large());
    }
    Ok(GridFile::Tables(tables))
}

/// Where the study of a grid goes: beside the file with the ending `.toml`, beside a folder with its
/// name and `.toml`.
pub fn study_of(grid: &Path) -> PathBuf {
    if grid.is_dir() {
        // `.` and `..` have a name only as the folder they stand for.
        let folder = grid.canonicalize().unwrap_or_else(|_| grid.to_path_buf());
        folder.with_file_name(format!("{}.toml", name(&folder)))
    } else {
        grid.with_extension("toml")
    }
}

/// A study file with the street it is about and the grid in gridflow's JSON.
///
/// # Errors
/// Everything wrong with the study or its grid.
pub fn open(path: &Path) -> Result<(Street, Study, String, Format), Failure> {
    let file = path.display();
    if path.is_dir() {
        let message = Text::new(
            format!(
                "is a folder, not a study; for SimBench's tables write its study with `gridplan new {file}`"
            ),
            format!(
                "Ist ein Ordner, keine Studie. Für Tabellen von SimBench schreibt `gridplan new {file}` die Studie."
            ),
        );
        return Err(Problem::new(file.to_string(), message).into());
    }
    let text = read(path)?;
    if text.trim_start().starts_with('{') {
        let message = Text::new(
            format!("is no study but looks like a grid; write its study with `gridplan new {file}`"),
            format!("Ist keine Studie, sondern wohl ein Netz. Seine Studie schreibt `gridplan new {file}`."),
        );
        return Err(Problem::new(file.to_string(), message).into());
    }
    let folder = path.parent().unwrap_or(Path::new(""));
    let (study, _) = study(folder, &text).map_err(|failure| failure.in_file(&name(path)))?;
    let read = grid(&folder.join(&study.grid))?;
    let imported = read.import()?;
    Ok((street(&imported, &study)?, study, imported.json, read.format()))
}

/// The study a text states, with the text of the study in `folder` it is like, or an empty one.
///
/// # Errors
/// Everything wrong with the study or the one it is like.
pub fn study(folder: &Path, text: &str) -> Result<(Study, String), Failure> {
    let Some(other) = Study::likeness(text) else { return Ok((Study::from_toml(text)?, String::new())) };
    let problem = |en: &str, de: &str| Failure::from(Problem::new("like", Text::new(en, de)));
    if !is_plain(&other) {
        return Err(problem(
            "name a study in the same folder, without a path",
            "Nenn eine Studie im selben Ordner, ohne Pfad.",
        ));
    }
    let path = folder.join(&other);
    if !path.is_file() {
        return Err(problem(
            &format!("the folder has no study {other:?}"),
            &format!("Im Ordner liegt keine Studie {other:?}."),
        ));
    }
    let other = read(&path)?;
    Ok((Study::from_toml_like(text, &other)?, other))
}

/// Writes a study for each grid that follows the study `like`, or the one that one follows. Each
/// grid has its own result: one that cannot be written stops no other, and no file is replaced.
///
/// # Errors
/// The study to follow cannot be read.
pub fn follow(grids: &[PathBuf], like: &Path) -> Result<Vec<Result<PathBuf, Failure>>, Failure> {
    let folder = like.parent().unwrap_or(Path::new(""));
    let text = read(like)?;
    let of = Study::likeness(&text).unwrap_or_else(|| name(like));
    let (like, _) = study(folder, &text)?;
    let home = |path: &Path| path.parent().unwrap_or(Path::new("")).join(".").canonicalize().ok();
    let one = |grid: &PathBuf| {
        let canonical = grid.canonicalize();
        let grid = match &canonical {
            Ok(folder) if grid.is_dir() => folder,
            _ => grid,
        };
        if home(grid) != home(&folder.join(&of)) {
            return Err(Failure::said(format!("put the grid beside {of}, which its study follows")));
        }
        let to = study_of(grid);
        create(&to, &gridplan_core::like(&self::grid(grid)?.json()?, &name(grid), &like, &of)?)?;
        Ok(to)
    };
    Ok(grids.iter().map(one).collect())
}

/// Writes a new file; an existing one is left alone.
///
/// # Errors
/// The file exists or cannot be written.
pub fn create(path: &Path, content: &str) -> Result<(), Failure> {
    let file = fs::OpenOptions::new().write(true).create_new(true).open(path);
    file.and_then(|mut file| file.write_all(content.as_bytes())).map_err(|e| Failure::at(path, &e))
}

/// Whether a name is that of a file beside another one, and leads nowhere else.
pub fn is_plain(name: &str) -> bool {
    Path::new(name).file_name().is_some_and(|file| file == name) && !name.contains('\\')
}

/// The studies in a folder, by name.
///
/// # Errors
/// A folder that cannot be read.
pub fn studies(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    files(folder, "toml")
}

/// The grids in a folder, by name: JSON files, and folders with SimBench's `Node.csv`.
///
/// # Errors
/// A folder that cannot be read.
pub fn grids(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    let mut grids = files(folder, "json")?;
    for entry in fs::read_dir(folder).map_err(|e| Failure::at(folder, &e))? {
        let path = entry?.path();
        if path.join("Node.csv").is_file() {
            grids.push(path);
        }
    }
    grids.sort();
    Ok(grids)
}

/// The files in a folder with this ending, by name.
///
/// # Errors
/// A folder that cannot be read.
pub fn files(folder: &Path, ending: &str) -> Result<Vec<PathBuf>, Failure> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|e| Failure::at(folder, &e))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == ending) && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// An answer of an area.
#[derive(Clone, Debug)]
pub struct Answer {
    /// What the area says about the street.
    pub row: AreaStreet,
    /// The [`Outcome`] as JSON without its futures, which are in the report.
    pub outcome: Value,
    /// Whether it was calculated now and not before.
    pub new: bool,
}

/// What an answer is for.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Mark {
    /// What the calculation depends on: its part of the study, the grid, the calculation itself.
    question: String,
    /// The whole study, with names, sources, costs and decision.
    stated: String,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    of: Mark,
    /// What the report beside the study was written for, if there is one.
    report: Option<Mark>,
    outcome: Value,
}

/// Answers a study of an area and, if asked, writes its report beside it. The answer is kept in the
/// folder and taken from there as long as the question, the grid and gridplan are the same. Other
/// names, sources, costs or decisions are put into the kept answer and its report.
///
/// # Errors
/// The study as refused, with what is wrong.
pub fn answer(path: &Path, report: bool, options: &RunOptions) -> Result<Answer, Refused> {
    let file = name(path);
    let folder = path.parent().unwrap_or(Path::new(""));
    let one = || -> Result<Answer, Failure> {
        let to = path.with_extension("html");
        if report && name(&to).eq_ignore_ascii_case(AREA_PAGE) {
            return Err(Failure::Other(Text::new(
                "its report would be the page of the area; rename it",
                "Ihr Bericht hieße wie die Übersicht. Gib ihr einen anderen Namen.",
            )));
        }
        let text = read(path)?;
        let (study, _) = study(folder, &text)?;
        let grid = grid(&folder.join(&study.grid))?;
        let question = study.question();
        let mut parts = vec![question.as_bytes()];
        parts.extend(grid.parts());
        parts.push(PROGRAM.as_bytes());
        let of = Mark {
            question: fingerprint(&parts),
            stated: fingerprint(&[json(&study)?.as_bytes(), PAGE.as_bytes()]),
        };
        let known =
            kept(folder, &file).and_then(|kept| restated(kept, &of, &study, &grid, report.then_some(&*to)));
        let new = known.is_none();
        let kept = match known {
            Some((kept, false)) => kept,
            Some((kept, true)) => keep(folder, &file, &kept)?,
            None => {
                let imported = grid.import()?;
                let json = &imported.json;
                let mut outcome = gridplan_core::run(&street(&imported, &study)?, &study, options)?;
                if report {
                    let page = report::page(&outcome, Some(json))?;
                    report::write(&to, &page).map_err(|e| Failure::at(&to, &e))?;
                }
                let report = report.then(|| of.clone());
                keep(folder, &file, &Kept { of, report, outcome: without_futures(&mut outcome) })?
            }
        };
        let row = AreaStreet::of(&file, &kept.outcome).ok_or_else(|| Failure::Other(unreadable()))?;
        Ok(Answer { row, outcome: kept.outcome, new })
    };
    one().map_err(|failure| {
        // What an area says is handed on, so it does not tell where the folder lies.
        let folder = format!("{}{MAIN_SEPARATOR}", folder.display());
        let mut problems = failure.into_problems();
        for problem in &mut problems {
            *problem = Problem::new(problem.place.without(&folder), problem.message.without(&folder));
        }
        Refused { file: name(path), problems }
    })
}

/// The answer kept for a study. A damaged one counts as none.
fn kept(folder: &Path, file: &str) -> Option<Kept> {
    let text = read(&folder.join(KEPT).join(format!("{file}.json"))).ok()?;
    serde_json::from_str(&text).ok()
}

/// Keeps an answer, read back so that it is the same to the last digit whether new or kept.
fn keep(folder: &Path, file: &str, kept: &Kept) -> Result<Kept, Failure> {
    let text = json(kept)?;
    fs::create_dir_all(folder.join(KEPT))?;
    write(&folder.join(KEPT).join(format!("{file}.json")), &text)?;
    serde_json::from_str(&text).map_err(|e| Failure::Other(wrong(&e)))
}

fn json(value: &impl Serialize) -> Result<String, Failure> {
    serde_json::to_string(value).map_err(|e| Failure::Other(wrong(&e)))
}

/// A kept answer as the study states it now, with its report if one is asked for, and whether
/// anything changed. `None` if it has to be calculated.
fn restated(
    mut kept: Kept,
    of: &Mark,
    study: &Study,
    grid: &GridFile,
    page: Option<&Path>,
) -> Option<(Kept, bool)> {
    if kept.of.question != of.question {
        return None;
    }
    let mut changed = false;
    if kept.of.stated != of.stated {
        gridplan_core::restate(&mut kept.outcome, study)?;
        kept.of = of.clone();
        changed = true;
    }
    if let Some(page) = page {
        // A report of another question has other futures.
        let before = kept.report.as_ref().filter(|before| before.question == of.question)?;
        if before != of || !page.is_file() {
            let new = report::restated(&read(page).ok()?, study, &grid.json().ok()?, &kept.outcome)?;
            report::write(page, &new).ok()?;
            kept.report = Some(of.clone());
            changed = true;
        }
    }
    AreaStreet::of("", &kept.outcome)?;
    Some((kept, changed))
}

/// The outcome last kept for a study, whatever it was for.
pub fn last(folder: &Path, file: &str) -> Option<Value> {
    kept(folder, file).map(|kept| kept.outcome)
}

fn without_futures(outcome: &mut Outcome) -> Value {
    outcome.findings = Vec::new();
    outcome.fixes.iter_mut().for_each(|fixed| fixed.findings = Vec::new());
    let mut value = serde_json::to_value(outcome).unwrap_or_default();
    let fixes = value["fixes"].as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut);
    fixes.for_each(|fixed| drop(fixed.remove("findings")));
    if let Some(fields) = value.as_object_mut() {
        fields.remove("findings");
    }
    value
}

/// One short text for these, another one if any of them differs.
pub fn fingerprint(parts: &[&[u8]]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    hash.finalize().iter().take(16).fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The area of a folder, named after it.
pub fn area(folder: &Path, streets: Vec<AreaStreet>, refused: Vec<Refused>) -> Area {
    let whole = folder.canonicalize();
    Area::new(&name(whole.as_deref().unwrap_or(folder)), streets, refused)
}

/// Writes the page and the table of an area into its folder. `reports` tells that every street
/// has its report beside them.
///
/// # Errors
/// A file that cannot be written or is none of gridplan's.
pub fn write_area(folder: &Path, area: &Area, reports: bool) -> Result<[PathBuf; 2], Failure> {
    let (page, table) = (folder.join(AREA_PAGE), folder.join(AREA_TABLE));
    report::write(&page, &report::area_page(area, reports)?).map_err(|e| Failure::at(&page, &e))?;
    report::write_table(&table, &area::table(area)).map_err(|e| Failure::at(&table, &e))?;
    Ok([page, table])
}

/// Writes a file in one step: whoever reads it sees the old content or the new one.
///
/// # Errors
/// What the file system says.
pub fn write(path: &Path, content: &str) -> Result<(), Error> {
    replace(path, content, false)
}

/// Writes what exists nowhere else, such as a study: as [`write()`], and it is on the disk when this
/// returns. A link leads on to its file, which keeps who may read and write it.
///
/// # Errors
/// What the file system says.
pub fn save(path: &Path, content: &str) -> Result<(), Error> {
    replace(&path.canonicalize()?, content, true)
}

fn replace(path: &Path, content: &str, lasting: bool) -> Result<(), Error> {
    let half = path.with_file_name(format!(".{}.{}.half", name(path), std::process::id()));
    let put = || {
        let mut file = fs::File::create(&half)?;
        file.write_all(content.as_bytes())?;
        if let Ok(before) = fs::metadata(path) {
            file.set_permissions(before.permissions())?;
        }
        if lasting {
            file.sync_all()?;
        }
        fs::rename(&half, path)
    };
    let written = put();
    if written.is_err() {
        let _ = fs::remove_file(&half);
    }
    written
}

/// The last part of a path.
pub fn name(path: &Path) -> String {
    let canonical = || path.canonicalize().ok().and_then(|p| p.file_name().map(ToOwned::to_owned));
    path.file_name()
        .map(ToOwned::to_owned)
        .or_else(canonical)
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
