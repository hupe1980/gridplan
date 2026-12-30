+++
title = "Loslegen"
description = "gridplan installieren, mit der Vorführung eine erfundene Straße beantworten und eine Wachstumszahl ändern. Das dauert wenige Minuten."
weight = 1
[extra]
search = "gridplan installieren und eine erste Straße rechnen"
group = "Use"
+++

## Installieren {#install}

Mit Homebrew, auf macOS mit Apple Silicon oder auf Linux:

```console
$ brew install hupe1980/tap/gridplan
```

Überall sonst, auch unter Windows, von [crates.io](https://crates.io/crates/gridplan) mit Rust 1.88 oder neuer:

```console
$ cargo install gridplan --locked
```

So oder so bekommst du ein einziges Programm, `gridplan`, das zur Laufzeit nichts weiter braucht. Fertige Programme
für jedes Release liegen auch auf [GitHub](https://github.com/hupe1980/gridplan/releases).

## Die Vorführung starten {#run-the-demonstration}

```console
$ gridplan demo
Holds until 2030.
In 2035 a limit breaks in 3 of 10 futures, in 2045 in 9 of 10 futures.
In 2035 a limit breaks in 151 of 500 futures; 10 % are accepted.
First: too low voltage at node 124, on a cold day around 18:20, in 145 futures.
…
Cheapest that holds until 2045: Kabel und Trafo. To be in service from 2035, start by 2033-01.
```

Die Vorführung schreibt eine erfundene Straße, die Musterstraße, in den Ordner `musterstrasse` und beantwortet sie:

| Datei | Was sie ist |
|---|---|
| `street.json` | Das Netz: 50 Hausanschlüsse, 55 Haushalte, ein Transformator mit 250 kVA |
| `study.toml` | Was angenommen wird, mit Quellen, und vier Maßnahmen |
| `study.html` | Der Bericht. Öffne ihn im Browser; er braucht keine Verbindung |

Die Antwort lautet: Die Straße hält bis 2030. 2035 reißen mehr als die zugelassenen 10 % der Zukünfte eine Grenze,
zuerst die Spannung am Ende eines Abgangs an einem Winterabend. Von den vier Maßnahmen ist ein zweites Kabel zusammen
mit einem Transformator mit 400 kVA die günstigste, die bis 2045 hält. [Die Studiendatei](@/docs/study.de.md) erklärt
jede Zeile von `study.toml`.

## Eine Zahl ändern {#change-a-figure}

Öffne `study.toml`. Unter `[growth.car]` steht `share = { 2026 = 0.10, 2030 = 0.35, 2045 = 0.90 }`: der Anteil der
Haushalte mit E-Auto in jedem Jahr. Senk die Zahl für 2045 und schreib den Bericht neu:

```console
$ gridplan report musterstrasse/study.toml
```

Die Schieberegler im Bericht tun dasselbe, ohne die Datei anzufassen.

Weiter: [Eigenes Netz einlesen](@/docs/own-grid.de.md).
