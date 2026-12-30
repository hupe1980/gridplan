+++
title = "gridplan"
template = "index.html"

[[extra.faq]]
ask = "Für wen ist gridplan?"
answer = "Für Planerinnen und Planer bei Verteilnetzbetreibern, Stadtwerken und Ingenieurbüros, die sagen müssen, welche Straßen ein stärkeres Kabel oder einen größeren Transformator brauchen, und wann. Die Berichte und die Oberfläche des Dienstes sind auf Deutsch, die Kommandozeile auf Englisch, und diese Dokumentation gibt es auf Englisch und Deutsch."

[[extra.faq]]
ask = "Warum antwortet gridplan mit einem Jahr?"
answer = "Weil du als Planer entscheidest, wann gebaut wird. Geräte kommen nach und nach; eine Wahrscheinlichkeit für einen festen Zustand der Straße lässt offen, was zu tun ist. gridplan prüft jedes Jahr deiner Studie und nennt das letzte, in dem nicht mehr Zukünfte eine Grenze reißen, als du zulässt."

[[extra.faq]]
ask = "Was ist anders als bei einer Worst-Case-Rechnung oder einem Gleichzeitigkeitsfaktor?"
answer = "Ein Worst Case nimmt an, dass alles gleichzeitig läuft, an der ungünstigsten Stelle und auf der ungünstigsten Phase, und baut zu viel. gridplan zieht, welches Haus welches Gerät bekommt, auf welcher Phase und wann es läuft, und rechnet das Netz für jede Ziehung. Das Ergebnis ist eine Zählung: In wie vielen möglichen Zukünften reißt eine Grenze. Das ist eine probabilistische Analyse der Aufnahmefähigkeit (Hosting Capacity, Monte Carlo)."

[[extra.faq]]
ask = "Welche Netzdaten braucht gridplan?"
answer = "Das Niederspannungsnetz hinter einer Ortsnetzstation: Knoten, Kabel mit Widerstand, Reaktanz und Bemessungsstrom, den Transformator und eine Last für jeden Hausanschluss. gridplan liest das JSON von pandapower, die CSV-Tabellen von SimBench und das JSON von gridflow, ohne Python, und damit jedes Netz, das pandapower importieren kann. Was ein Export offenlässt, etwa die Schaltgruppe, wird ergänzt und mit der Antwort genannt. Fehlen die Nullsystemwerte, wie in den meisten Exporten, gibst du stattdessen die Stärke des Neutralleiters an."

[[extra.faq]]
ask = "Verlässt mein Netz meinen Rechner?"
answer = "Nein. Die Kommandozeile baut keine Verbindung auf, und der Browser verbietet sie dem Bericht. Der optionale Dienst gridpland hört nur auf deinem Rechner, bis du es anders entscheidest, und ruft niemanden auf. Ein Bericht enthält das Netz, damit er neu rechnen kann; darf er nicht weitergegeben werden, schreib ihn mit gridplan report --result-only."

[[extra.faq]]
ask = "Kann ich mich auf das Ergebnis verlassen?"
answer = "Es ist eine Planungshilfe mit offengelegten Annahmen. Spannungen stimmen mit einer Handrechnung überein, Haushaltslasten mit Messungen an 34 Häusern und Ladespitzen mit der Studie von VDE FNN und BDEW. Keine Antwort wurde mit der gemessenen Spannung einer echten Straße verglichen. Jeder Bericht nennt, was er annimmt und woher das stammt."

[[extra.faq]]
ask = "Und die Steuerung nach § 14a EnWG?"
answer = "Du kannst sie als Maßnahme vergleichen. gridplan hält Wallboxen und Wärmepumpen dann auf der Leistung, die ihnen die Festlegung BK6-22-300 der Bundesnetzagentur garantiert, 4,2 kW, und zeigt, wie viele Jahre das bringt. Sie ist als Brücke markiert und wird nie als günstigste Maßnahme genannt, denn die Ausbaupflicht bleibt."

[[extra.faq]]
ask = "Kann gridplan alle Straßen eines Netzbetreibers planen?"
answer = "Ja, einen Ordner auf einmal. Du legst die Annahmen einmal fest, und jede Straße folgt ihnen. gridplan area sagt, welche Straße zuerst reißt, wie viele in jedem Jahr halten und was bis wann zu bauen ist: Transformatoren, Meter Kabel und Euro. Mit deinen Vorlaufzeiten sagt es auch, in welchem Jahr die Arbeit beginnen muss. Hundert Straßen dauern auf 14 Kernen gut eine Minute, und danach werden nur geänderte Straßen neu gerechnet."

[[extra.faq]]
ask = "Beantwortet gridplan eine Anschlussanfrage?"
answer = "Ja: eine Last oder Solaranlage mit ihren kW an einem Knoten ab einem Jahr. Sie passt, wenn die Straße mit ihr nach dem Risiko, das du zulässt, noch hält; sonst nennt die Antwort das Meiste, was passt, die Maßnahme, mit der alles passt, und wie lange ein flexibler Netzanschluss nach § 17 Abs. 2b EnWG sie begrenzen müsste."

[[extra.faq]]
ask = "Was kostet gridplan?"
answer = "Nichts. gridplan ist Open Source unter MIT oder Apache-2.0."
+++

{{ <shot lang="de" name="report" live="demo.html" loading="eager" alt="Der Bericht einer erfundenen Straße: die Antwort in einem Satz, Schieberegler für den Anteil der Haushalte mit Wärmepumpe, E-Auto und Solaranlage, und eine Tabelle mit vier Maßnahmen über fünf Jahre, in der jeder Punkt eine mögliche Zukunft ist." caption="Der Bericht ist eine einzige HTML-Datei, auf Deutsch. Verschieb einen Regler, und er rechnet in deinem Browser neu." /> }}

<section class="three">

## Eine Frage, drei Antworten {#one-question-three-answers}

<div>

### Bis wann? {#until-when}

> Die Straße hält bis 2030.

Das letzte Jahr, in dem nicht mehr Zukünfte eine Grenze reißen, als du zulässt. Könnten weitere Ziehungen das ändern, sagt die Antwort, dass es knapp ist.

</div><div>

### Was reißt zuerst? {#what-breaks-first}

> Zu niedrige Spannung an Knoten 124, an einem kalten Tag gegen 18:20 Uhr.

Die Grenze, der Ort, die Jahreszeit und die Uhrzeit. Öffne eine beliebige Zukunft und sieh die Spannung entlang der Straße in ihrem schlimmsten Moment.

</div><div>

### Was hilft? {#what-helps}

> Kabel und Trafo, 400 kVA: bis 2045 für 78.000 €.

Zweite Kabel, größere oder regelbare Transformatoren, getauschte Phasen und Steuerung nach § 14a, beurteilt auf denselben Zukünften. Eine teure Maßnahme, die nicht hilft, wird auch so gezeigt.

</div>
</section>

<section>

## So funktioniert es {#how-it-works}

1. **Du sagst, was wahrscheinlich ist.** Das Netz, den Anteil der Haushalte mit Wärmepumpe, E-Auto oder Solaranlage in jedem Jahr, die Grenzen und was gebaut werden könnte. Wachstum und Kosten brauchen eine Quelle.
2. **gridplan zieht Zukünfte.** Welches Haus welches Gerät bekommt, wie groß, auf welcher Phase und wann es läuft. Bekannte Geräte und vorhandene Solaranlagen sind in allen enthalten.
3. **Jede Zukunft wird gerechnet.** Fünf kalte Werktage und ein klarer Sommertag in Schritten von zehn Minuten, dem Intervall, das EN 50160 bewertet, mit dreiphasiger, unsymmetrischer Lastflussrechnung.
4. **Gezählt wird, bis die Antwort feststeht,** nach 100, 200, 500 oder 1.000 Zukünften. Jede Maßnahme wird auf denselben beurteilt.

[Was gerechnet und was angenommen wird](@/docs/model.de.md)

</section>

<section>

## Dann alle anderen {#then-all-the-others}

{{ <shot lang="de" name="area" live="area/area.html" alt="Die Seite eines Gebiets mit zwölf erfundenen Straßen. Die Überschrift sagt, wie viele 2026 und 2045 noch halten. Darunter die Jahre mit einem Punkt für jede Straße und eine Tabelle der Straßen in der Reihenfolge, in der sie reißen." caption="Zwölf erfundene Straßen, die dringendste zuerst." /> }}

Schreib die Annahmen einmal auf, und gridplan beantwortet einen ganzen Ordner voller Netze. Du siehst, welche Straße
zuerst reißt, wie viele in jedem Jahr noch halten und was in jedem Zeitraum gebaut werden muss: Transformatoren, Meter
Kabel und Euro, zu deinen eigenen Preisen, und in welchem Jahr die Arbeit beginnen muss. Eine Liste nennt jede Angabe,
die noch fehlt. Alles als Seite und als CSV-Tabelle für deine Tabellenkalkulation.
[Viele Straßen](@/docs/area.de.md)

Planen mehrere zusammen, hält [gridpland](@/docs/service.de.md) einen solchen Ordner beantwortet und zeigt ihn im
Browser. Dort beschließt du für eine Straße eine Maßnahme, mit Begründung, und siehst, welche Straßen noch offen sind.

{{ <shot lang="de" name="desk" alt="Die Startseite von gridpland mit zwölf erfundenen Straßen: wie viele in welchem Jahr halten und was in welchem Zeitraum gebaut werden muss." caption="Der Dienst: wie viele Straßen halten und was bis wann gebaut werden muss." /> }}

</section>

<section>

## Mit Messungen verglichen {#checked-against-measurements}

| Was | Womit | Ergebnis |
|---|---|---|
| Haushaltsspitzen, Gruppen von 1 bis 30 | 34 gemessene Häuser (WPuQ) | 6 % darunter bis 18 % darüber |
| Wärmepumpenspitzen, Gruppen von 3 bis 28 | die 20 kältesten von 226 Werktagen dort | 7 bis 19 % darüber |
| Ladespitzen, 20 bis 150 E-Autos | die Studie von VDE FNN und BDEW | innerhalb von 15 % |
| Spannung und Auslastung | eine Handrechnung | innerhalb von 0,1 % |
| Echte Exporte lesen | die sechs Niederspannungsnetze von SimBench, aus den Dateien von pandapower und aus den Tabellen von SimBench | dieselben Antworten |
| Überall dasselbe Ergebnis | Linux, macOS und der Browser | bis aufs letzte Bit |

[Wie jede Prüfung gemacht wird und was nicht geprüft ist](@/docs/checks.de.md)

</section>

<section>

## Was gridplan nicht tut {#what-it-does-not-do}

- Es steuert kein Gerät und überwacht kein Netz.
- Es sucht nicht nach der besten Maßnahme. Du sagst, was gebaut werden könnte, als Regel für jede Straße oder für eine,
  und was es kostet.
- Es deckt die Niederspannung ab. Jede Straße wird für sich beurteilt; die Mittelspannung ist eine Vorgabe, die Spannung
  an der Ortsnetzstation.

</section>
