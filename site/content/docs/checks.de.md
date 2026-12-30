+++
title = "Wie es geprüft wurde"
description = "Womit gridplan verglichen wurde: gemessene Häuser, eine Ladestudie, SimBench-Netze, Handrechnungen, wiederholte Seeds; und womit noch nicht."
weight = 10
[extra]
search = "Geprüft an gemessenen Häusern und SimBench"
group = "Understand"
+++

## Stand {#status}

**Experimentell.** gridplan antwortet, und jede Prüfung unten nennt den Befehl, der sie wiederholt; die mit
einem Stern laufen bei jeder Änderung. Worauf es beruht, wurde mit Messungen, einer veröffentlichten Studie,
öffentlichen Netzen und Handrechnungen verglichen. Keine Antwort wurde mit einer gemessenen Straße verglichen,
und noch niemand hat damit eine Planung entschieden: [Nicht geprüft](#not-checked) nennt jede Lücke.

## Haushalte {#homes}

Was eine Grenze reißt, ist die Spitze einer Gruppe von Haushalten, insgesamt und auf ihrer schlechtesten
Phase. Die Tabelle vergleicht den höchsten 30-Minuten-Mittelwert innerhalb von fünf Werktagen, je Haushalt,
als Median über viele zufällige Gruppen. Gemessen wurden 34 Häuser in Niedersachsen, 2018 bis 2020 (WPuQ:
Schlemminger et al., [Scientific Data 9:56](https://doi.org/10.1038/s41597-022-01156-1), 2022, CC BY 4.0).

| Haushalte | Spitze | Gemessen, kW | gridplan, kW | Verhältnis |
|---|---|---|---|---|
| 1 | Haushalte, gesamt | 2,25 | 2,52 | 1,12 |
| 1 | schlechteste Phase | 1,73 | 1,63 | 0,94 |
| 3 | Haushalte, gesamt | 1,33 | 1,49 | 1,12 |
| 3 | schlechteste Phase | 0,89 | 1,00 | 1,12 |
| 10 | Haushalte, gesamt | 0,89 | 0,99 | 1,11 |
| 10 | schlechteste Phase | 0,47 | 0,55 | 1,18 |
| 20 | Haushalte, gesamt | 0,76 | 0,86 | 1,13 |
| 20 | schlechteste Phase | 0,36 | 0,42 | 1,17 |
| 30 | Haushalte, gesamt | 0,74 | 0,80 | 1,09 |
| 30 | schlechteste Phase | 0,32 | 0,37 | 1,16 |
| 3 | Wärmepumpen, gesamt | 4,10 | 4,87 | 1,19 |
| 10 | Wärmepumpen, gesamt | 3,29 | 3,78 | 1,15 |
| 20 | Wärmepumpen, gesamt | 3,07 | 3,38 | 1,10 |
| 28 | Wärmepumpen, gesamt | 3,03 | 3,25 | 1,07 |

`just homes` lädt die Daten herunter und gibt die gemessenen Spalten aus. Die Tests* in
`crates/gridplan-core/src/home.rs` halten das Modell daran: Haushalte von 10 % darunter bis 20 % darüber,
Wärmepumpen von 5 % darunter bis 20 % darüber. Die gemessenen Wärmepumpen werden an den 20 Werktagen genommen,
an denen sie am meisten brauchten.

Eine einzelne Wärmepumpe wird mit einer höheren Spitze gezogen als die typische gemessene (5,79 kW), denn jede
gezogene hat einen Heizstab, der läuft. Alle gemessenen Wärmepumpen hängen an drei Phasen; gridplan hängt jede
zweite kleine an eine Phase, daher liegt seine schlechteste Phase höher als die gemessene.

## E-Autos {#cars}

Die Spitze, die 20, 50 und 150 Wallboxen mit 11 kW einmal im Jahr überschreiten, liegt innerhalb von 15 % der
77, 143 und 286 kW aus der Studie von VDE FNN und BDEW zur Gleichzeitigkeit an privaten Ladepunkten.*

## Netze {#grids}

`just grids` exportiert die sechs Niederspannungsnetze von [SimBench](https://simbench.de/en/) (Meinecke et
al., Energies 13(12):3290, 2020) als SimBench-Tabellen und als pandapower-Datei, schreibt ihre Studien mit
`gridplan new` und beantwortet sie mit erfundenem Zubau. Beide Exporte geben jedem Netz dasselbe Urteil:

| Netz | Haushalte | Solaranlagen | Ergänzte Kabel |
|---|---|---|---|
| rural1 | 13 | 4 | 13 |
| rural2 | 99 | 8 | 95 |
| rural3 | 118 | 17 | 127 |
| semiurb4 | 41 | 1 | 42 |
| semiurb5 | 104 | 9 | 109 |
| urban6 | 111 | 5 | 57 |

„Ergänzte Kabel“ zählt die Kabel, deren Nullimpedanz gridplan aus dem angegebenen Neutralleiter ableitet, weil
der Export keine nennt.

Jedes Netz wird auch mit denselben drei Regeln beantwortet: ein zweites Kabel, ein Trafo eine Größe größer,
und beides. In rural2 und rural3, wo eine Grenze reißt, legt die Regel ein Kabel; in den vier, die halten,
sagt sie, dass keines nötig ist.

Jedes wird noch einmal vieradrig beantwortet, mit einem Neutralleiter so stark wie eine Phase und jedem Haus
über 10 Ω geerdet. Alle sechs lassen sich so aufbauen, und jedes hält bis zum selben Jahr wie dreiadrig. In
rural2 und rural3, wo zuerst eine Überlast reißt, verschiebt sich der Anteil gerissener Zukünfte in diesem Jahr
um einen Prozentpunkt. Diese Netze sind durch die Auslastung begrenzt, nicht durch die Spannung, und prüfen den
Neutralleiter daher kaum; die [Vorführung](@/docs/model.de.md#a-neutral-that-rises), durch die Spannung
begrenzt, verschiebt sich mehr.

Das zeigt, dass exportierte Netze gelesen und gerechnet werden. Ob die Antworten stimmen, sagt es nicht.

## Die Rechnung {#the-calculation}

- Spannung und Auslastung einer Straße mit einem Kabel und einer Last stimmen auf 0,1 % mit der Formel
  überein.*
- Nur die schlechtesten Momente zu bewerten ergibt dieselben gerissenen Grenzen, wie alle 864 zu rechnen: für
  die Vorführung mit jeder Maßnahme, einen Ring mit einphasigen Haushalten, eine Straße mit Solaranlagen und
  festen Lasten sowie mit Mittelspannung nach Jahreszeit, angegebenen Grenzen der Auslastung, einer Grenze für
  die Einspeisung, Blindleistung und einer vieradrigen Straße.*
- Zwanzig Seeds geben der Vorführung dasselbe Jahr oder sagen „knapp“.*
- Die Befunde der Vorführung sind bis aufs letzte Bit festgeschrieben.*
- Das Modul im Bericht bewertet jede Zukunft der Vorführung mit jeder Maßnahme so wie das Programm, Bit für Bit
  (`just parity`).*

## Nicht geprüft {#not-checked}

- Keine Antwort wurde mit gemessener Spannung oder Auslastung einer echten Straße verglichen.
- Der Neutralleiter. Ohne `[earthing]` ist ein Netz dreiadrig, die Spannung des Neutralleiters ist schon
  durch den Aufbau null, und ein Neutralleiter, der sich unter unsymmetrischer Last hebt, ist nicht sichtbar.
  Mit ihm beruht die vieradrige Straße auf einem Erdungswiderstand, den du angibst, auf Erde von 100 Ω·m, wenn
  nichts anderes angegeben ist, und auf Kabelverteilern ohne Erdung; keine Spannung des Neutralleiters wurde
  mit einer gemessenen verglichen.
- Noch niemand hat mit gridplan eine Planung entschieden.
- Die Leistung der Solaranlagen und die Phasen der Wärmepumpen sind eigene Annahmen von gridplan.
