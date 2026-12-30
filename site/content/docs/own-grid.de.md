+++
title = "Dein eigenes Netz"
description = "Ein Netz aus pandapower oder SimBench exportieren, gridplan die Studie schreiben lassen und prüfen, ob es so gelesen wurde, wie du es meinst."
weight = 2
[extra]
search = "Netz aus pandapower oder SimBench einlesen"
group = "Use"
+++

## 1. Das Netz exportieren {#1-export-the-grid}

gridplan liest drei Formate so, wie sie sind:

- eine Datei, die pandapower mit `pandapower.to_json` schreibt,
- einen Ordner mit den Tabellen von [SimBench](https://simbench.de/en/) (`Node.csv`, `Line.csv` und die anderen) und
- [das JSON-Format von gridflow](https://hupe1980.github.io/gridflow/).

pandapower konvertiert aus PowerFactory, CIM (CGMES), MATPOWER und anderen, also erreichen die meisten Netze
eines davon. Was ein Format sagen kann, gridplan aber nicht abbilden kann, etwa ein Schalter mit Impedanz oder
ein zweiter Stufensteller, wird mit Tabelle, Zeile und Feld abgelehnt. Nichts fällt stillschweigend weg.

Nimm das Niederspannungsnetz hinter einer Ortsnetzstation, mit dem Transformator, und gib jedem Anschluss eine
Last. Für einen Haushalt ist ihre Leistung egal: gridplan lost aus, was ein Haushalt verbraucht.

Die Längen der Leitungen kommen mit. Mit ihnen zeichnet ein Bericht die Spannung über die Meter und sagt, wie
lang ein zweites Kabel ist. Ebenso die Namen: die Spalte `name` von pandapower und die `id` von SimBench. Eine
Antwort, der Bericht, die Übersicht und der Desk nennen ein Element mit seiner Nummer und diesem Namen
(`node 7 "LV1 Bus 6"`), damit du es in deinem GIS oder in PowerFactory wiederfindest. Ein Bericht, der mit
`--result-only` geschrieben wurde, enthält keine Namen, denn sie können Adressen sein.

## 2. gridplan die Studie schreiben lassen {#2-let-gridplan-write-the-study}

```console
$ gridplan new street.json
Fill in street.toml, then run:
  gridplan check street.toml
```

Für einen Ordner mit SimBench-Tabellen schreibt `gridplan new street` die Datei `street.toml` neben den Ordner.

Wo ein Export einen Wert offen lässt, füllt der Import ihn aus, und jede Antwort sagt es, ein Hinweis je Art:
die Schaltgruppe eines Transformators (Dyn5, wie deutsche Ortsnetztransformatoren gewickelt sind; bei
pandapower nach seiner Phasendrehung), die Kurzschlussleistung des vorgelagerten Netzes, Werte des Nullsystems
und eine leere Stufenstellung (die Mittelstellung). Unsymmetrische Spannungen hängen davon ab; wenn du es besser
weißt, trag den Wert im Export ein.

`street.toml` enthält, was das Netz verrät. Was nur du wissen kannst, ist leer, und die Studie wird abgelehnt,
bis es ausgefüllt ist: der Anteil der Zukünfte, den du zulässt, und für jedes Gerät sein Zuwachs mit Quelle und
Datum.

## 3. Sagen, was die Netzdatei nicht sagt {#3-say-what-the-grid-file-does-not}

**Werte des Nullsystems.** Die meisten Exporte haben keine. Einphasige Lasten brauchen sie, weil ihr Strom
über den Neutralleiter zurückfließt, also wird eine Studie ohne sie abgelehnt. Gib an, wie stark der
Neutralleiter ist; `gridplan new` schreibt diesen Abschnitt, wenn sie dem Netz fehlen:

```toml
[cable]
neutral = 1.0   # Querschnitt im Verhältnis zum Außenleiter: 1.0 bei NAYY 4x150, 0.5 beim halben
source = "cable register"
date = "2026-12"
```

Werte aus der Netzdatei bleiben. [Was aus dem Neutralleiter folgt](@/docs/background.de.md#phases-and-the-neutral)

**Die Erdung.** Wenn du weißt, wie die Häuser geerdet sind, wird die Straße vieradrig gerechnet, mit einem
Neutralleiter, der sich unter einphasigen Lasten hebt. Dafür braucht es auch `[cable]`:

```toml
[earthing]
customer_ohm = 10   # Erdungswiderstand an jedem Haus
source = "foundation earth electrodes, measured 2025"
date = "2026-12"
```

[Vieradrig](@/docs/study.de.md#four-wire)

**Lasten, die kein einzelner Haushalt sind.** Jede Last ist ein Haushalt, solange du nichts anderes sagst:

```toml
[homes]
count = { 2124 = 6 }   # sechs Wohnungen hinter Last 2124
fixed = [2130]         # ein Laden: behält immer die Leistung aus der Netzdatei
```

**Was heute schon da ist.** Erzeuger in der Niederspannung werden als Solaranlagen gelesen. Trag die
Wärmepumpen, Wallboxen und weiteren Solaranlagen, die du aus Anmeldungen kennst, mit der Id ihrer Last ein.
Sie sind in jeder Zukunft und zählen zu dem Anteil, den du angibst:

```toml
[homes.known]
heat_pump = [2101, 2117]
car = [2104]
solar = []
```

## 4. Prüfen {#4-check-it}

```console
$ gridplan check street.toml
```

Das sagt, wie viele Haushalte, Lasten, Abgänge, Transformatoren und Niederspannungsknoten gelesen wurden,
wie viele Leitungen keine Bemessung haben, welche Geräte heute da sind, und nennt Werte, die möglich, aber
seltsam sind:

| Genannt | Häufige Ursache |
|---|---|
| Ein Kabel mit mehr als 0,5 Ohm | Milliohm oder Ohm je km |
| Mehr als doppelt so viel Reaktanz wie Widerstand | r und x vertauscht |
| Nullwiderstand kaum über dem Mitwiderstand | eine Vorgabe des Exports |
| Eine Bemessung unter 30 A oder über 1.000 A | kA als A gelesen |
| Ein Transformator unter 30 oder über 2.500 kVA oder eine Kurzschlussspannung außerhalb 3 bis 8 % | Prozent als Anteil gelesen |
| Unter 95 % oder über 107 % ganz ohne Last | Einspeisespannung, Übersetzung oder Stufe |
| Eine Last mit mehr als dem Dreifachen der üblichen Leistung, als ein Haushalt gezählt | ein Mehrfamilienhaus, ein Hof, ein Laden |
| Mehr als 70 % der einphasigen Haushalte an einer Phase | eine Vorgabe des Exports |
| Mehr bekannte Geräte, als die Studie angibt | Zuwachs zu niedrig |

Nichts wird für dich korrigiert, und eine Antwort aus einem solchen Netz wiederholt den Hinweis.

## 5. Den Bericht schreiben {#5-write-the-report}

```console
$ gridplan report street.toml
```

Weiter: [Die Straßen nach der ersten](@/docs/area.de.md) brauchen einen Befehl.

## Grenzen {#limits}

Höchstens 1.000 Haushalte, 5.000 Netzelemente, 12 Jahre, 8 Maßnahmen und 64 MiB je Datei.
