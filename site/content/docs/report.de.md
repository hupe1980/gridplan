+++
title = "Der Bericht"
description = "So liest du den Bericht, änderst eine Annahme darin und gibst ihn weiter, ohne das Netz aus der Hand zu geben."
weight = 5
[extra]
search = "Netzplanungsbericht lesen und weitergeben"
group = "Use"
+++

`gridplan report study.toml` schreibt `study.html` neben die Studie. Es ist eine Datei für jeden Browser ab
2024 und braucht weder Server noch Netzwerk. Ihr Text ist deutsch. Eine Leiste oben führt zu jedem Abschnitt,
*Antwort*, *Was wäre, wenn*, *Maßnahmen*, *Warum*, *Eine Zukunft* und *Grundlagen*, und bleibt beim Lesen in
Reichweite.

## Die Antwort {#the-answer}

{{ <shot lang="de" name="report" live="demo.html" loading="eager" alt="Die Antwort: Die Straße hält ohne Maßnahme bis 2030. Darunter Regler für den Anteil der Haushalte mit Wärmepumpe, E-Auto und Solaranlage, für das, was neue Solaranlagen einspeisen, und ihren cos φ, und für den zugelassenen Anteil der Zukünfte." caption="Der Satz und die Annahmen, von denen er am meisten abhängt." /> }}

Der Satz sagt, bis wann die Straße hält und welche Maßnahme die günstigste ist, die hält, oder, wenn keine hält,
welche am längsten hält. Darunter: bis wann sie hielte, wären 5, 10 oder 20 % der Zukünfte zugelassen, denn eine
amtliche Zahl gibt es nicht; und für das erste Jahr, das reißt: wie lange eine Grenze am Stück gerissen bleibt
und ob die Spannung die Wochenprüfung der EN 50160 besteht. Beides wird für bis zu 20 gerissene Zukünfte Schritt
für Schritt durchgerechnet und daraus für alle geschätzt.

Die Regler unter *Was wäre, wenn* ändern den Anteil der Haushalte mit jedem Gerät im letzten Jahr, den Anteil
der E-Autos, die auf ein günstiges Tarif-Zeitfenster warten, wenn die Studie eines nennt, wie viel neue
Solaranlagen höchstens einspeisen, die Kennlinie ihrer Blindleistung und deren cos φ, und den zugelassenen Anteil der Zukünfte. Bewegst du einen,
rechnet die Seite im Browser neu, in wenigen Sekunden; bis dahin bleibt die alte Antwort abgeblendet stehen.
*Andere Zukünfte ziehen* zieht andere Zukünfte mit dem nächsten Startwert. Die Seite zeigt, was von der Datei
abweicht, und die Zahl des entscheidenden Jahres neben der aus der Datei. *So steht es in der Studiendatei* gibt
die Zeilen zum Übernehmen in die Studie; *Wie in der Datei* führt zurück.

Enthält die Studie einen [Beschluss](@/docs/study.de.md#the-decision), steht er unter dem Satz, mit seinem
Grund, dem Monat, bis zu dem die Arbeit beginnen muss, wenn die Studie
[Vorlaufzeiten](@/docs/study.de.md#lead-times) nennt, und dem, was er nicht erreicht. Er wird an den Zukünften
gemessen, die du siehst, also zeigt ein Regler, ob er auch mit mehr E-Autos noch richtig wäre.

## Der Vergleich {#the-comparison}

{{ <shot lang="de" name="compare" live="demo.html#compare-title" alt="Eine Tabelle mit einer Zeile je Maßnahme und einer Spalte je Jahr. Jede Zelle hat 100 Punkte: gefüllte halten, Ringe reißen eine Grenze." caption="Eine Zeile je Maßnahme, eine Spalte je Jahr, ein Punkt je Zukunft." /> }}

Ein gefüllter Punkt hält, ein Ring reißt eine Grenze. Dieselbe Zukunft steht in jeder Zelle an derselben
Stelle, so siehst du, welche eine Maßnahme rettet. Die Seite zeigt die ersten 100; gezählt werden alle, die
gezogen wurden.

## Warum {#why}

{{ <shot lang="de" name="why" live="demo.html#why-title" alt="Drei Diagramme: die tiefste Spannung, die höchste Auslastung und die höchste Spannung jeder Zukunft im Vergleich zu ihren Grenzen." caption="Wie weit jede Zukunft von den Grenzen entfernt ist." /> }}

Für die gewählte Zelle: wie viele Zukünfte reißen, der Bereich, in dem der wahre Anteil liegt, und der
schlimmste Moment jeder Zukunft gegen jede Grenze.

## Eine Zukunft {#one-future}

{{ <shot lang="de" name="future" live="demo.html#future-title" alt="Eine Zukunft in Worten und die Spannung entlang der Straße in ihrem schlimmsten Moment, aufgetragen über dem Widerstand der Kabel." caption="Eine Zukunft und die Spannung entlang der Straße in ihrem schlimmsten Moment." /> }}

Wähl einen Punkt, gib eine Nummer ein oder nimm *Die schlechteste*; ein Klick zwischen die Punkte behält die
Zukunft und wechselt nur die Zelle. Die schlechteste Stelle ist eingekreist und benannt. Die waagrechte Achse
ist der Weg vom Trafo. Nennt das Netz nicht die Länge jeder Leitung, ist es stattdessen der Widerstand des
Kabels.

## Worauf er beruht {#what-it-rests-on}

Der letzte Teil nennt, was im Netz auffällig war, jede Zahl der Studie und jede Annahme des Rechenmodells mit
ihrer Quelle, den Startwert und die Versionen. Bei Kosten steht, wie sie zustande kommen: Meter mal Satz, und
der Trafo. *Zum Nachrechnen* nennt die [Spitzen und ihre Gleichzeitigkeit](@/docs/model.de.md#peaks-and-simultaneity)
und die festen Lasten, *Alle Zahlen* jede Zählung nach Maßnahme und Jahr.

## Weitergeben {#sending-it-on}

Ein Bericht enthält das Netz und sagt das oben. Beim Öffnen sendet er nichts irgendwohin: Seine Content
Security Policy verbietet jede Verbindung. `--result-only` lässt das Netz, die Namen seiner Elemente und die
Regler weg.

gridplan ersetzt einen älteren Bericht, nie eine andere Datei. Ein Bericht, den `gridplan area --reports`
geschrieben hat, verweist zurück auf das Gebiet.
