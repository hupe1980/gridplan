//! What is wrong with an input, in both languages gridplan speaks: English for programs and the
//! command line, German for the pages.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A text in both languages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    /// English.
    pub en: String,
    /// German.
    pub de: String,
}

/// Both languages of a text, each formatted with what it names.
macro_rules! text {
    ($en:literal, $de:literal $(,)?) => {
        $crate::Text { en: format!($en), de: format!($de) }
    };
}
pub(crate) use text;

impl Text {
    /// A text in English and in German.
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Text {
        Text { en: en.into(), de: de.into() }
    }

    /// What reads the same in both languages: the name of a field or a file.
    pub fn same(text: impl Into<String>) -> Text {
        let en = text.into();
        Text { de: en.clone(), en }
    }

    /// The text with a part of it taken out of both languages.
    #[must_use]
    pub fn without(&self, part: &str) -> Text {
        Text { en: self.en.replace(part, ""), de: self.de.replace(part, "") }
    }
}

/// The name of a field.
impl From<&str> for Text {
    fn from(field: &str) -> Text {
        Text::same(field)
    }
}

impl From<String> for Text {
    fn from(field: String) -> Text {
        Text::same(field)
    }
}

/// One thing wrong with an input: where, what, and how to put it right.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    /// The field or element.
    pub place: Text,
    /// What is wrong and what would be right.
    pub message: Text,
}

impl Problem {
    /// A problem at a field, whose name is the same in both languages, or at another place.
    pub fn new(place: impl Into<Text>, message: Text) -> Problem {
        Problem { place: place.into(), message }
    }

    /// Place and message as one text.
    pub fn whole(&self) -> Text {
        Text {
            en: format!("{}: {}", self.place.en, self.message.en),
            de: format!("{}: {}", self.place.de, self.message.de),
        }
    }
}

/// In English, as the command line says it.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.place.en, self.message.en)
    }
}

/// Text from a file, safe to print in a terminal.
pub(crate) fn printable(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(300).collect()
}

/// The grid file as a place.
pub(crate) fn grid() -> Text {
    Text::new("grid", "Netz")
}

/// What the reader of TOML or JSON says. The two things a planner meets are told in German.
pub(crate) fn unread(message: &str) -> Text {
    let en = printable(message);
    let named = |start: &str| en.strip_prefix(start)?.split('`').next().map(str::to_owned);
    let de = if let Some(field) = named("unknown field `") {
        format!(
            "Das Feld „{field}“ gibt es hier nicht. Ist es verschrieben oder steht es im falschen Abschnitt?"
        )
    } else if let Some(field) = named("missing field `") {
        format!("Das Feld „{field}“ fehlt.")
    } else if let Some((found, wanted)) =
        en.strip_prefix("invalid type: ").and_then(|m| m.split_once(", expected "))
    {
        let ([found_en, found_de], [wanted_en, wanted_de]) = (kind_found(found), kind_wanted(wanted));
        return Text {
            en: format!("give {wanted_en}, not {found_en}"),
            de: format!("Gib {wanted_de} an, nicht {found_de}."),
        };
    } else {
        format!("Das lässt sich nicht lesen. Die Meldung: „{en}“")
    };
    Text { en, de }
}

/// What a reader found instead, in words: `string "x"` is text "x".
fn kind_found(found: &str) -> [String; 2] {
    let found = found.replace('`', "");
    for (kind, en, de) in [
        ("string ", "text ", "Text "),
        ("integer ", "", ""),
        ("floating point ", "", ""),
        ("boolean ", "", ""),
        ("sequence", "a list", "eine Liste"),
        ("map", "a table", "eine Tabelle"),
    ] {
        if let Some(rest) = found.strip_prefix(kind) {
            return [format!("{en}{rest}"), format!("{de}{rest}")];
        }
    }
    [found.clone(), found]
}

/// What a reader wanted, in words: `f64` is a number.
fn kind_wanted(wanted: &str) -> [String; 2] {
    let [en, de] = match wanted {
        "f64" | "f32" | "a float" => ["a number", "eine Zahl"],
        "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "an integer" => {
            ["a whole number", "eine ganze Zahl"]
        }
        "a string" => ["text in quotes", "Text in Anführungszeichen"],
        "a boolean" => ["true or false", "true oder false"],
        w if w.starts_with("a sequence") => ["a list in [ ]", "eine Liste in [ ]"],
        w if w.starts_with("struct") || w.starts_with("a map") => ["a table", "eine Tabelle"],
        w => return [w.to_owned(), w.to_owned()],
    };
    [en.to_owned(), de.to_owned()]
}

/// What gridflow refuses about a grid.
pub(crate) fn refused(error: &gridflow::Error) -> Vec<Problem> {
    let whole = |de: String| vec![Problem::new(grid(), Text::new(printable(&error.to_string()), de))];
    match error {
        gridflow::Error::Invalid(problems) => problems.iter().map(of_gridflow).collect(),
        gridflow::Error::Import { problems, .. } => of_import(problems),
        gridflow::Error::Limit { what, limit, actual } => {
            let what = if *what == "elements" { "Elemente" } else { "Bytes" };
            whole(format!("Das Netz hat {actual} {what}, höchstens {limit} sind möglich."))
        }
        // A file is read as gridflow's unless it says it is pandapower's, so what gridflow cannot
        // read may be in no known format.
        gridflow::Error::Parse { format: "gridflow", message } => vec![Problem::new(
            grid(),
            Text::new(
                format!("is neither a file of pandapower nor gridflow's JSON: {}", printable(message)),
                format!(
                    "Das ist weder eine Datei von pandapower noch JSON von gridflow. {}",
                    unread(message).de
                ),
            ),
        )],
        gridflow::Error::Parse { format, message } => vec![Problem::new(
            grid(),
            Text::new(
                format!("cannot be read as {format}: {}", printable(message)),
                format!("Lässt sich als {format} nicht lesen. {}", unread(message).de),
            ),
        )],
        gridflow::Error::NotConverged(_) => {
            whole("Der Lastfluss hat keine Lösung. Sieh dir Einheiten, Leitungen und Einspeisung an.".into())
        }
        other => {
            whole(format!("gridflow lehnt das Netz ab. Die Meldung: „{}“", printable(&other.to_string())))
        }
    }
}

fn of_gridflow(problem: &gridflow::Problem) -> Problem {
    let id = problem.id.map_or(String::new(), |id| format!(" {id}"));
    let field = problem.field.map_or(String::new(), |field| format!(", {field}"));
    let en = format!("{}; {}", printable(&problem.message), printable(&problem.fix));
    let place = match problem.element {
        gridflow::model::ElementKind::Grid => grid(),
        kind => Text::new(
            format!("grid, {kind}{id}{field}"),
            format!("Netz, {}{id}{field}", element(&kind.to_string())),
        ),
    };
    let de = rule(problem.rule).map_or_else(
        || format!("Verletzt eine Regel von gridflow. Die Meldung: „{en}“"),
        |text| match problem.rule {
            // Only the message knows the range.
            "out_of_range" => format!("{text} Die Meldung: „{}“", printable(&problem.message)),
            _ => text.into(),
        },
    );
    Problem { place, message: Text { en, de } }
}

/// What an import cannot represent, one problem per table, rule and field, named by its first row.
fn of_import(problems: &[gridflow::ImportProblem]) -> Vec<Problem> {
    let mut groups: Vec<Vec<&gridflow::ImportProblem>> = Vec::new();
    for p in problems {
        let same = |q: &&gridflow::ImportProblem| (q.table, q.rule, q.field) == (p.table, p.rule, p.field);
        match groups.iter_mut().find(|all| same(&all[0])) {
            Some(all) => all.push(p),
            None => groups.push(vec![p]),
        }
    }
    groups.into_iter().map(|all| of_imported(&all)).collect()
}

fn of_imported(all: &[&gridflow::ImportProblem]) -> Problem {
    let problem = all[0];
    let table = printable(problem.table);
    let row = problem.index.map_or(String::new(), |row| format!(" {row}"));
    let field = problem.field.map_or(String::new(), |field| format!(", {}", printable(field)));
    let place = Text::new(format!("grid, {table}{row}{field}"), format!("Netz, {table}{row}{field}"));
    let en = format!("{}; {}", printable(&problem.message), printable(&problem.fix));
    let de = imported(problem.rule).map_or_else(
        || format!("gridflow kann das nicht übernehmen. Die Meldung: „{en}“"),
        |text| format!("{text} Die Meldung: „{}“", printable(&problem.message)),
    );
    let (en_more, de_more) = more_rows(all.iter().map(|p| p.index), &table);
    Problem { place, message: Text { en: en + &en_more, de: de + &de_more } }
}

/// " (and 2 more rows of line)" for the rows besides the first, in English and German; empty without.
pub(crate) fn more_rows(rows: impl Iterator<Item = Option<i64>>, table: &str) -> (String, String) {
    let rows: std::collections::BTreeSet<Option<i64>> = rows.collect();
    match rows.len().saturating_sub(1) {
        0 => (String::new(), String::new()),
        1 => (format!(" (and 1 more row of {table})"), format!(" (und 1 weitere Zeile von {table})")),
        more => (
            format!(" (and {more} more rows of {table})"),
            format!(" (und {more} weitere Zeilen von {table})"),
        ),
    }
}

/// What a rule of gridflow's import of pandapower and SimBench says, by its stable name.
fn imported(rule: &str) -> Option<&'static str> {
    Some(match rule {
        "unsupported_element" => {
            "gridflow bildet diese Art Element nicht ab. Nimm es heraus oder setz es außer Betrieb."
        }
        "unknown_bus" | "unknown_node" => "Verweist auf einen Knoten, den es nicht gibt.",
        "unknown_type" => "Verweist auf einen Typ, den es nicht gibt.",
        "not_a_number" => "Hier steht Text, wo eine Zahl stehen muss.",
        "not_finite" => "Hier fehlt ein Wert.",
        "index_range" => "Die Nummer der Zeile ist keine ganze Zahl von 0 bis unter 10⁹.",
        "duplicate_id" => "Diese Nummer hat schon ein anderes Element.",
        "out_of_range" => "Liegt außerhalb des möglichen Bereichs.",
        "conflicting_set_points" => "Erzeuger an einem Knoten halten verschiedene Spannungen.",
        "conflicting_controllers" => "Zwei Regler wollen dasselbe Element regeln.",
        "no_tap_changer" => "Der Regler braucht einen Trafo mit Stufen.",
        "mixed_zip" => {
            "Mischt konstante Leistung, Strom und Impedanz auf eine Weise, die gridflow nicht abbildet."
        }
        "impedance" => {
            "Die Impedanz unterscheidet sich je Richtung oder verbindet verschiedene Nennspannungen."
        }
        "switch_impedance" => "Ein geschlossener Schalter zwischen zwei Knoten hat eine Impedanz.",
        "phase_shifter" | "tap_table" | "step_table" | "second_tap" => {
            "Diese Art Stufensteller bildet gridflow nicht ab."
        }
        "vector_group" => "Die Schaltgruppe passt nicht zu den Wicklungen oder zur Phasenverschiebung.",
        "derating" => "Eine Abminderung der Bemessung bildet gridflow nicht ab.",
        "negative_resistance" => {
            "Das Ersatzschaltbild des Dreiwicklungstrafos hat einen negativen Widerstand."
        }
        "conductance" => "Hat einen Leitwert ohne Kapazität.",
        _ => return None,
    })
}

/// A kind of element in German, by gridflow's name for it.
fn element(kind: &str) -> &str {
    match kind {
        "node" => "Knoten",
        "line" => "Leitung",
        "link" => "Verbindung",
        "transformer" => "Trafo",
        "source" => "Einspeisung",
        "load" => "Last",
        "generator" => "Erzeuger",
        "shunt" => "Querelement",
        "regulator" => "Regler",
        "measurement" => "Messung",
        other => other,
    }
}

/// What a rule of gridflow asks for, by its stable name.
fn rule(rule: &str) -> Option<&'static str> {
    Some(match rule {
        "not_finite" => "Ist keine endliche Zahl.",
        "not_positive" => "Muss größer als null sein.",
        "out_of_range" => "Liegt außerhalb des möglichen Bereichs.",
        "unknown_node" => "Verweist auf einen Knoten, den es nicht gibt.",
        "unknown_transformer" => "Verweist auf einen Trafo, den es nicht gibt.",
        "unknown_element" => "Verweist auf ein Element, das es nicht gibt.",
        "no_source" => {
            "Das Netz hat keine Einspeisung, also keinen Knoten mit fester Spannung. Gib eine source am vorgelagerten Netz oder an der Sammelschiene an."
        }
        "duplicate_id" => "Diese Nummer hat schon ein anderes Element. Jedes braucht seine eigene.",
        "no_phase" => "Der Knoten hat keinen Außenleiter. Gib mindestens einen von a, b, c an.",
        "duplicate_terminal" => "Ein Leiter ist zweimal genannt.",
        "unknown_terminal" => "Nennt einen Leiter, den der Knoten nicht hat.",
        "same_node" => "Beide Seiten hängen am selben Knoten.",
        "voltage_mismatch" => "Verbindet Knoten mit verschiedener Nennspannung. Dazwischen gehört ein Trafo.",
        "terminal_mismatch" => "Verbindet Knoten mit verschiedenen Leitern.",
        "missing_phase" => "Ein Knoten hat nicht alle drei Außenleiter.",
        "two_zigzags" => "Beide Wicklungen sind Zickzack. Eine Seite muss Stern oder Dreieck sein.",
        "clock_parity" => {
            "Die Stundenziffer passt nicht zu den Wicklungen: ungerade, wenn genau eine Seite Dreieck oder Zickzack ist (Dyn5), sonst gerade."
        }
        "already_regulated" => "Der Trafo hat schon einen Regler.",
        "no_tap" => "Der Regler braucht einen Trafo mit Stufen (tap).",
        "tap_angle" => "Geregelt werden nur Stufen ohne Winkel.",
        "too_many_taps" => "Der Trafo hat unglaubhaft viele Stufen.",
        "not_measurable" => "Diese Messung passt nicht zu diesem Element.",
        "missing_side" => "Gib die Seite an: from oder to.",
        "zero_impedance" => {
            "Hat keine Impedanz. Gib sie an oder nimm für eine Verbindung ohne Impedanz ein link."
        }
        "bad_conductors" => "Die Leiter müssen ein bis vier verschiedene sein.",
        "not_square" => "Die Matrix braucht eine Zeile und eine Spalte je Leiter.",
        "not_symmetric" => "Die Matrix ist nicht symmetrisch.",
        "bad_phases" => {
            "Die Phasen passen nicht. Nenn a, b und c je höchstens einmal, für Dreieck mindestens zwei."
        }
        "wrong_length" => "Hat nicht so viele Werte wie Phasen.",
        "storage_on_load" => "Nur Erzeuger haben einen Speicher.",
        "storage_needs_constant_power" => "Ein Speicher passt nicht zu einer spannungsabhängigen Leistung.",
        "conflicting_set_points" => "Erzeuger an einem Knoten halten verschiedene Spannungen.",
        "control_on_load" => "Nur Erzeuger haben eine Regelung.",
        "control_needs_constant_power" => "Eine Regelung passt nicht zu einer spannungsabhängigen Leistung.",
        "q_with_control" => "Die Regelung bestimmt die Blindleistung. Lass q_var weg.",
        "missing_rating" => "Für diese Regelung fehlt die Bemessungsleistung sn_va.",
        "bad_points" => "Die Kennlinie braucht mindestens zwei Punkte mit steigendem x.",
        "too_many_points" => "Die Kennlinie hat zu viele Punkte.",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every rule gridflow's own validation names is told in German. A new one is quoted until then.
    #[test]
    fn a_known_rule_is_german_and_an_unknown_one_is_quoted() {
        let grid = r#"{"nodes": [{"id": 1, "u_rated_v": 400}, {"id": 1, "u_rated_v": 0}],
            "lines": [{"id": 4, "from": 1, "to": 7, "sequence": {"r1_ohm": 0, "x1_ohm": 0}}]}"#;
        let problems = refused(&gridflow::Grid::from_json(grid).unwrap_err());
        let german: Vec<String> = problems.iter().map(|p| p.whole().de).collect();
        assert!(german.contains(&"Netz: Das Netz hat keine Einspeisung, also keinen Knoten mit fester Spannung. Gib eine source am vorgelagerten Netz oder an der Sammelschiene an.".into()), "{german:#?}");
        assert!(german.iter().all(|text| !text.contains("Die Meldung")), "{german:#?}");
        assert!(rule("from_another_version").is_none());
    }

    #[test]
    fn what_a_reader_says_is_german_where_a_planner_meets_it() {
        assert_eq!(unread("missing field `years`\n").de, "Das Feld „years“ fehlt.");
        assert!(
            unread("unknown field `acept`, expected one of `name`").de.contains("„acept“ gibt es hier nicht")
        );
        assert!(unread("invalid\u{1b}[2J basic string").de.ends_with("„invalid [2J basic string“"));
    }
}
