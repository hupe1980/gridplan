+++
title = "Viele Straßen"
description = "Eine Studie für jedes Netz im Ordner: welche Straße zuerst reißt, was bis wann gebaut werden muss, was es kostet und in welchem Jahr die Arbeit beginnen muss."
weight = 4
[extra]
search = "Netzausbauplanung für viele Straßen"
group = "Use"
+++

{{ <shot lang="de" name="area" live="area/area.html" loading="eager" alt="Die Übersicht eines Gebiets mit zwölf erfundenen Straßen. Die Überschrift sagt, wie viele 2026 und 2045 noch halten. Darunter die Jahre mit einem Punkt für jede Straße und eine Tabelle der Straßen in der Reihenfolge, in der sie reißen." caption="Zwölf erfundene Straßen, die dringendste zuerst." /> }}

## Eine Studie für jedes Netz {#one-study-every-grid}

Leg die Netze in einen Ordner und füll die Studie einer Straße aus. Dann lass die anderen ihr folgen:

```console
$ gridplan new grids/*.json --like grids/kirchweg.toml
```

Jedes Netz bekommt eine kurze Studie, die nennt, wem sie folgt:

```toml
name = "Ahornweg"
grid = "ahornweg.json"
like = "kirchweg.toml"
```

Jahre, zugelassener Anteil, Startwert, Grenzen, Wachstum, Mittelspannung, Tarif, Einspeisung, Blindleistung,
[Preise](@/docs/study.de.md#prices), [Vorlaufzeiten](@/docs/study.de.md#lead-times) und Maßnahmen stehen jetzt
an einer Stelle. Ändere sie in `kirchweg.toml`, und jede Straße folgt. Ist eine Straße anders, schreib die Zahl
in ihre eigene Studie, etwa keine Wärmepumpen, wo Fernwärme kommt: Sie gilt dort und nur dort. Einer Straße, die
einer anderen folgt, kann selbst keine folgen. Bekannte Geräte und Mehrfamilienhäuser trägst du selbst ein.

### Maßnahmen, die zu jeder Straße passen {#fixes-that-fit-every-street}

Schreib Maßnahmen als [Regeln](@/docs/study.de.md#fixes), und jede Straße wird mit ihnen verglichen, jede mit
ihrem eigenen Kabel und ihrer eigenen Größe:

```toml
[[fix]]
name = "Cable and transformer"
second_cable = 0.65      # neben jedem Abgang, der reißt, über 65 % des Wegs
transformer_steps = 1    # eine Größe größer in deiner Preisliste
```

Eine Maßnahme, die einen Knoten, eine Größe oder Kosten nennt, gehört zu ihrer Straße und wird nicht übernommen.
Eine Maßnahme in der eigenen Studie einer Straße gilt anstelle einer übernommenen gleichen Namens. Bewirkt eine
Regel in einer Straße nichts, etwa ein Kabel, wo kein Abgang reißt, sagt ihre Zeile, warum.

Ein Beschluss nennt seine Maßnahme. Benennst du eine Maßnahme um oder entfernst sie, obwohl Straßen für sie
beschlossen haben, wird jede dieser Straßen mit diesem Grund abgelehnt, bis du neu beschließt.

## Den Ordner beantworten {#answer-the-folder}

```console
$ gridplan area grids --reports
```

Das schreibt `area.html`, `area.csv` und mit `--reports` den Bericht jeder Straße. Hundert Straßen mit je zwei
Maßnahmen brauchen auf 14 Kernen gut eine Minute.

Antworten werden im Ordner `.gridplan` aufbewahrt. Eine Straße wird nur neu gerechnet, wenn sich ihr Netz, die
Rechnung oder eine Zahl geändert hat, von der die Rechnung abhängt. Ein anderer Name, eine andere Quelle, ein
anderer Preis, eine andere Vorlaufzeit oder ein anderer Beschluss geht sofort in Antworten und Berichte ein; nur
eine Straße mit Anschlussanfragen wird nach einem Beschluss neu gerechnet. Zehntausend bekannte Antworten sind
in etwa zwei Sekunden geordnet. Du kannst `.gridplan` jederzeit löschen.

## So liest du sie {#how-to-read-it}

- **Die Reihenfolge** ist das Jahr, in dem eine Straße zuerst reißt, dann der Anteil der Zukünfte, die in
  diesem Jahr reißen.
- **Die Kosten eines Jahres** sind die Summe der Maßnahmen für die Straßen, die in diesem Jahr zum ersten Mal
  reißen: die beschlossene, sonst die günstigste, die hält, sonst die, die am längsten hält, mit dem Jahr, bis
  zu dem sie hält. Maßnahmen ohne bekannte Kosten und Straßen, in denen keine Maßnahme mit Kosten länger hält,
  stehen neben der Summe und fallen nie stillschweigend heraus.
- **Straßen mit anderen Annahmen** werden genannt: anderes Wachstum, andere Jahre, ein anderer zugelassener
  Anteil, ein anderes Spannungsband, andere Auslastungsgrenzen, eine andere Mittelspannung, ein anderer Tarif,
  eine andere Einspeisung oder Blindleistung, oder vieradrig neben dreiadrig. Eine Straße, die mit 30 %
  Wärmepumpen beurteilt wurde, mit einer mit 60 % zu vergleichen, sagt wenig.
- **Eine abgelehnte Studie** steht unter *Ohne Antwort* mit ihrem Grund. Sie hält die anderen nicht auf.
- **Mehr als 100 Straßen:** Ein Punkt steht für mehrere, die Tabelle zeigt die ersten 100, und die Suche findet
  jede Straße.

## Was gebaut werden muss {#what-has-to-be-built}

Die Tabelle *Was muss gebaut werden?* zählt dieselben Maßnahmen nach Zeiträumen zusammen: Trafos nach Größe,
Meter zweites Kabel und was beides kostet. Ein Zeitraum endet mit einem Jahr, das du untersuchst. Eine
beschlossene Maßnahme zählt im Zeitraum ihres `year`, jede andere in dem, in dem ihre Straße zuerst reißt. Mit
`years = [2030, 2035, 2045]` bekommst du die Zeiträume, die viele veröffentlichte Netzausbaupläne verwenden: bis
2030, 2031 bis 2035, 2036 bis 2045. Eine Maßnahme, die für die Zeit nach dem letzten Jahr beschlossen ist, bekommt
einen eigenen Zeitraum.

Trafos und Leitungen stehen getrennt, wie in den Tabellen solcher Pläne: Netzebene 6, die Umspannung von Mittel-
auf Niederspannung, und Netzebene 7, das Niederspannungsnetz. Das ist kein Netzausbauplan nach § 14d EnWG, aber
seine Mengen für die Niederspannung können in einen eingehen. Was in den Summen fehlt, steht daneben: Kabel
unbekannter Länge, Maßnahmen ohne bekannte Kosten und Straßen, in denen keine Maßnahme mit Kosten länger hält
als die Straße selbst.

## Wann es losgehen muss {#when-work-has-to-begin}

*Wann muss es losgehen?* ordnet dieselben Maßnahmen dem Jahr zu, in dem Planung und Bestellung beginnen müssen,
nach den [Vorlaufzeiten](@/docs/study.de.md#lead-times) deiner Studie. Eine Maßnahme ohne Beschluss zählt ab dem
untersuchten Jahr, in dem ihre Straße zuerst reißt. Der Beginn kann deshalb in der Vergangenheit liegen: Dann
reißt die Straße, bevor die Arbeit fertig sein kann.

## Was fehlt {#what-is-missing}

*Welche Angaben fehlen?* nennt jede Zahl, die Kosten, Beginn oder ein Urteil offen lässt, einmal und mit der
Anzahl der Straßen, denen sie fehlt: einen Satz, eine Vorlaufzeit, Länge oder Bemessung von Kabeln,
Auffälligkeiten im Netz. Vor einem Beschluss nennt sie auch, was Maßnahmen fehlt, die helfen würden, aber keine
Kosten haben, denn eine davon könnte die günstigste sein. Folgen alle diese Straßen einer Studie, steht sie
dabei: Ein Eintrag dort gilt für alle, außer für Straßen mit einem eigenen Abschnitt.

## Die Tabelle {#the-table}

`area.csv` hat eine Zeile je Straße und eine je abgelehnter Studie, mit Semikolons zwischen den Spalten, wie es
eine deutsche Tabellenkalkulation erwartet. `start by` ist der Monat, in dem die Arbeit beginnen muss, `missing`
nennt, was einer Straße fehlt. Die letzten Spalten, `broken % 2030` und so weiter, nennen den Anteil gerissener
Zukünfte in jedem Jahr: Vergleich zwei Tabellen, um zu sehen, was eine andere Annahme ändert.

Die Übersicht enthält kein Netz, nur Antworten. Die Berichte, auf die sie verweist, enthalten ihres, außer sie
wurden mit `gridplan report --result-only` geschrieben.

## Was sie auslässt {#what-it-leaves-out}

Jede Straße wird für sich beurteilt, mit der Spannung an der Ortsnetzstation, die ihre Studie nennt. Was die
Straßen zusammen in der Mittelspannung bewirken, wird nicht gerechnet. Die Kosten folgen deinen Studien;
nichts kommt hinzu für Planung, Preissteigerung, Hausanschlüsse, den Ersatz alter Anlagen oder Arbeiten, die
zur selben Zeit anfallen.
