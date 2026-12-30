+++
title = "Kommandozeile"
description = "Jeder Befehl von gridplan, das JSON-Ergebnis, die Exit-Codes und wie du die Rechnung aus Rust nutzt."
weight = 7
[extra]
search = "Kommandozeile, JSON-Ergebnis und Rust-Bibliothek"
group = "Use"
+++

| Befehl | Was er tut |
|---|---|
| `gridplan demo [FOLDER]` | Schreibt eine erfundene Straße nach `musterstrasse` oder FOLDER, beantwortet sie und schreibt ihren Bericht |
| `gridplan new GRID` | Schreibt eine Studie neben ein Netz: eine Datei von pandapower oder gridflow oder einen Ordner mit SimBench-Tabellen. Was nur du weißt, bleibt offen |
| `gridplan new GRID… --like STUDY` | Schreibt für jedes Netz eine Studie, die STUDY folgt; die Netze liegen neben ihr |
| `gridplan check STUDY` | Sagt, was gelesen wurde und was seltsam aussieht |
| `gridplan run STUDY` | Antwortet im Terminal; `--json` gibt das ganze Ergebnis aus |
| `gridplan report STUDY [PAGE]` | Antwortet und schreibt den Bericht, ohne PAGE neben die Studie; `--result-only` ohne das Netz |
| `gridplan area FOLDER` | Beantwortet jede Studie in einem Ordner, neu nur die geänderten, und schreibt `area.html` und `area.csv`; `--reports` schreibt auch jeden Bericht |
| `gridplan future STUDY NUMBER` | Öffnet eine Zukunft: ihre Geräte, ihre schlimmsten Momente und jeden Zeitschritt gerechnet: wie lange jede Grenze gerissen bleibt und den Wochentest der EN 50160. `--year` für ein Jahr |

`--threads N` begrenzt die Kerne, die `run`, `report` und `area` nutzen; ohne die Option alle. Die Antwort ändert
sich dadurch nicht. `gridplan help COMMAND` listet jede Option.

## Eine Zukunft mit einem anderen Programm prüfen {#check-a-future-with-another-program}

```console
$ gridplan future study.toml 7 --year 2035 --export evening.json
```

Das schreibt das Netz mit den Lasten des Moments der niedrigsten Spannung in Zukunft 7, im Format von gridflow.
`--export` braucht `--year`. `--fix "NAME"` nimmt das Netz mit dieser Maßnahme der Studie.

## Das JSON-Ergebnis {#the-json-outcome}

`gridplan run study.toml --json` gibt ein Objekt aus:

| Feld | Enthält |
|---|---|
| `verdict` | `until`, `settled`, `first_break` und für jedes Jahr die gezogenen und gerissenen Zukünfte, den 95-%-Bereich des gerissenen Anteils und ob es hält; `said` sagt die Anteile in einem Satz |
| `fixes`, `cheapest`, `longest` | Dasselbe für jede Maßnahme, was sie baut und kostet, welche Zahl dafür fehlt (`missing`, mit ihrem `entry`), wie viele Monate (`months`) vor der Inbetriebnahme die Arbeit beginnen muss, oder warum sie hier nichts bewirkt (`left_out`); den Namen der günstigsten, die hält, und wo keine hält, den der Maßnahme mit Kosten, die am längsten hält |
| `offers` | Die Antwort auf jede [Anschlussanfrage](@/docs/study.de.md#connection-requests): ob sie passt, das Meiste, was passt, gerissene Zukünfte ohne und mit ihr, die Maßnahmen, mit denen sie passt, die Minuten, die ein flexibler Netzanschluss begrenzen würde, und die Antwort in Worten, `said` |
| `shares` | Bis wann die Straße bei 5, 10 und 20 % zugelassenen Zukünften hält, ohne den Anteil der Studie, und ob das feststeht |
| `lasting` | Für das erste Jahr, das nicht hält: das Jahr, die Zukünfte, die in jedem Zeitschritt gerechnet wurden (höchstens 20), die längste Zeit, die eine Grenze in der mittleren und höchstens gerissen bleibt, in Minuten, wie viele den Wochentest der EN 50160 bestehen, und den Anteil aller gerissenen Zukünfte, der ihn bestünde, zu 95 %. `null`, wenn jedes Jahr hält |
| `peaks`, `fixed` | Die [höchsten zehn Minuten](@/docs/model.de.md#peaks-and-simultaneity) von Haushalten, Wärmepumpen, E-Autos und allen zusammen je Jahr, mit Anzahl und Gleichzeitigkeit; Lasten und Erzeuger, die sich nie ändern, in kW |
| `findings` | Jede Zukunft in jedem Jahr: Geräte, niedrigste und höchste Spannung, höchste Auslastung, gerissene Grenzen |
| `study`, `assumptions`, `versions` | Worauf die Antwort beruht |
| `homes`, `roofs`, `transformers`, `names` | Haushalte der Straße, Solaranlagen des Netzes, die Ids der Transformatoren, die Namen aus dem Export nach Id |
| `hints`, `filled`, `not_judged` | Was seltsam aussah, Leitungen, deren Nullimpedanz ergänzt wurde, Leitungen ohne Bemessung |

## Exit-Codes {#exit-codes}

| Code | Bedeutung |
|---|---|
| 0 | Beantwortet, egal wie die Antwort lautet |
| 1 | Eine Datei konnte nicht gelesen oder geschrieben werden, oder der Befehl kam nicht zu Ende, etwa `area`, wenn keine Studie beantwortet wurde |
| 2 | Die Eingabe wird abgelehnt; jedes Problem steht mit Datei, Zeile und Feld da, etwa `study.toml, line 7, accept: give a number, not text "ten"` |

## Aus Rust {#from-rust}

Die Rechnung ist die Crate `gridplan-core`. Sie öffnet keine Datei, liest keine Uhr und baut für WebAssembly.
`Street::new` liest das JSON von gridflow; `import::grid` und `import::simbench` wandeln die Datei von pandapower
und die Tabellen von SimBench dorthin um.

```rust
let study = gridplan_core::Study::from_toml(&study_text)?;
let street = gridplan_core::Street::new(&grid_text, &study)?;
let outcome = gridplan_core::run(&street, &study, &Default::default())?;
println!("{}", gridplan_core::text::answer(&outcome));
```
