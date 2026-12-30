+++
title = "Hintergrund"
description = "Warum eine Straße reißt: Spannung, Auslastung, Phasen und Neutralleiter, Gleichzeitigkeit, § 14a EnWG, § 9 EEG und VDE-AR-N 4105. Mit Glossar Deutsch–Englisch."
weight = 8
[extra]
search = "Warum Niederspannungsnetze reißen: Spannung, § 14a"
group = "Understand"
+++

## Drei Arten, wie eine Straße reißt {#three-ways-a-street-breaks}

Ein Niederspannungsnetz führt von einer Ortsnetzstation über Kabel zu den Häusern einer oder weniger
Straßen. Gebaut wurde es für Haushalte. Drei Dinge begrenzen, was es tragen kann:

- **Spannung.** Strom durch ein Kabel kostet Spannung, also bekommt das letzte Haus am wenigsten.
  Solaranlagen drücken in die andere Richtung: Mittags bekommt das letzte Haus am meisten. EN 50160 lässt
  10 % um die Nennspannung zu.
- **Auslastung.** Was mehr trägt als seine Bemessung, ob Kabel oder Transformator, wird zu heiß. Kurze
  Überlasten schaden wenig, dauerhafte lassen es altern.
- **Zusammenbruch.** Ab einer gewissen Leistung gibt es keine Spannung mehr, bei der das Kabel sie liefern
  könnte. Eine Sicherung löst lange vorher aus.

Lange Abgänge stoßen meist zuerst an die Spannungsgrenze, kurze mit vielen Häusern an die Auslastung.

## Phasen und Neutralleiter {#phases-and-the-neutral}

Häuser sind an drei Phasen angeschlossen. Eine Wallbox mit 11 kW nutzt alle drei gleich, und die Ströme
heben sich im Neutralleiter auf. Ein einphasiges Gerät mit 3,7 kW nutzt eine, und sein ganzer Strom fließt
über den Neutralleiter zurück. Das kostet zweimal Spannung, auf der Phase und auf dem Neutralleiter, und
nur auf dieser Phase. Deshalb rechnet gridplan jede Phase und lost aus, welche ein Gerät nutzt.

In Netzdaten erscheint der Neutralleiter als Nullimpedanz eines Kabels. Führt der Neutralleiter den ganzen
unsymmetrischen Strom zurück, gibt IEC 60909-2 für einen Neutralleiter so stark wie eine Phase das Vierfache
der Mitimpedanz an, für einen schwächeren `R0 = R1 + 3 RN`. gridplan nutzt das, wenn du die Stärke des
Neutralleiters angibst. In Wirklichkeit fließt ein Teil des Stroms über das Erdreich und die Erder an den
Häusern zurück; bei der Musterstraße verschiebt das die Antwort in beide Richtungen, je nachdem, wie gut die
Häuser geerdet sind. [Ein Neutralleiter, der sich hebt](@/docs/model.de.md#a-neutral-that-rises)

Dieses Modell bezieht jede Spannung auf Erde und hält den Neutralleiter bei null. Ein echter Neutralleiter
hebt sich: Er ist am Transformator und an jedem Haus geerdet (TN-C-S, IEC 60364-1) und führt zwischen diesen
Erdungen den unsymmetrischen Strom. Eine Studie, die die Erdung der Häuser angibt, bekommt die Straße
stattdessen vieradrig. Jedes Kabel hat dann einen Neutralleiter der angegebenen Stärke, Strom fließt über ihn
und das Erdreich zurück, und eine Spannung wird zwischen Phase und Neutralleiter beurteilt, wie es EN 50160
tut. [Vieradrig](@/docs/study.de.md#four-wire)

## Nicht alles läuft gleichzeitig {#not-everything-runs-at-once}

Zehn Wallboxen mit 11 kW ziehen keine 110 kW, weil die Autos zu verschiedenen Zeiten heimkommen und
verschieden lange laden. Planungsregeln nehmen dafür einen Gleichzeitigkeitsfaktor. Ein Faktor gibt eine Zahl
für eine Gruppe und sagt nichts darüber, wo in der Straße die Geräte sind, an welcher Phase, oder wie oft die
Zahl überschritten wird. gridplan lost all das stattdessen aus und zählt.

Solar ist die Ausnahme: An einem klaren Tag speist jedes Dach zur selben Zeit ein.

## § 14a EnWG {#ss-14a-enwg}

Seit 2024 darf ein deutscher Netzbetreiber neue Wärmepumpen, Wallboxen, Speicher und Klimageräte über 4,2 kW
begrenzen, wenn das Netz es braucht, und darf ihren Anschluss nicht wegen fehlender Kapazität ablehnen. Jedes
Gerät behält mindestens 4,2 kW; eine Wärmepumpe über 11 kW, mit ihrem Heizstab gezählt, behält 40 % ihrer
Leistung. Das Netz ausbauen muss der Netzbetreiber trotzdem (BNetzA BK6-22-300, Anlage 1). Im Vergleich ist
Steuern deshalb eine Brücke: Der Vergleich zeigt, wie viele Jahre sie bringt.

## § 9 EEG {#ss-9-eeg}

§ 9 EEG 2027 (BGBl. 2026 I Nr. 426) begrenzt, was eine neue Solaranlage auf dem Dach ins Netz speist, auf 50 %
ihrer Nennleistung: unter 20 kW nur ohne Direktvermarktung und bis ihr Smart Meter eingebaut ist und der
Steuerungstest des Netzbetreibers bestanden ist, von 20 bis unter 100 kW dauerhaft. Über 7 kW ist ein Smart
Meter Pflicht (§ 29 MsbG). Eine Grenze senkt den Spannungsanstieg am Mittag; für den kalten Abend tut sie
nichts.

gridplan begrenzt nur, was eine Studie unter `[feed_in]` angibt: `solar` ist der Anteil der Nennleistung, das
optionale `years`, wie lange eine neue Anlage nach ihrer Ankunft begrenzt bleibt. Anlagen, die es heute schon
gibt, werden nicht begrenzt. [Einspeisung](@/docs/study.de.md#feed-in)

## § 11 Abs. 2 EnWG {#ss-11-2-enwg}

Ab dem 1. Januar 2027 muss jeder Netzbetreiber mit Spitzenkappung planen: Er lässt bis zu 3 % der Jahresenergie jeder
Windanlage an Land und jeder Solaranlage weg, damit kein Netz für die wenigen Stunden ganz oben gebaut wird (BGBl.
2026 I Nr. 425). Für Solaranlagen nennt der VDE FNN 70 % der Modulleistung als Planungsgröße.
gridplan nimmt sie, wenn eine Studie sie angibt. [Spitzenkappung](@/docs/study.de.md#peak-shaving)

## VDE-AR-N 4105 {#vde-ar-n-4105}

Die technische Regel für Erzeugungsanlagen am Niederspannungsnetz. Nach ihrer Ausgabe 2026-03 (§5.7.2.4) werden
neue Wechselrichter mit der Kennlinie Q(U) ausgeliefert: keine Blindleistung von 0,97 bis 1,03 der
Nennspannung, darüber in gerader Linie bezogen bis zur Grenze bei 1,07, unter 0,97 abgegeben. Der Netzbetreiber
kann stattdessen cos φ(P) vorgeben, das ab der halben Nennleistung bezieht. Anlagen bis 4,6 kVA erreichen
cos φ 0,95, größere 0,9. Q(U) wirkt nur, wo die Spannung schon hoch ist; cos φ(P) in jeder sonnigen Stunde, was
Verluste kostet, aber den Anstieg am Mittag stärker senkt. [Blindleistung](@/docs/study.de.md#reactive-power)

## § 19 NAV {#ss-19-nav}

Jede Wallbox wird dem Netzbetreiber gemeldet, bevor sie läuft; über 12 kVA je Anlage braucht sie seine
Zustimmung, und er antwortet innerhalb von zwei Monaten nach der Meldung, bei einer Ablehnung mit Gründen
([§ 19 NAV](https://www.gesetze-im-internet.de/nav/__19.html)). Ob die Straße sie trägt, ist die Frage, die
gridplan beantwortet: Gib sie als [Anschlussanfrage](@/docs/study.de.md#connection-requests) an.

## § 14d EnWG {#ss-14d-enwg}

Deutsche Verteilnetzbetreiber veröffentlichen alle zwei Jahre bis zum 31. Oktober einen Netzausbauplan, den
ersten 2026. Wer weniger als 100.000 angeschlossene Kunden hat, braucht keinen, es sei denn, er musste in jedem
der beiden Jahre davor mehr als 3 % seines Stroms aus Wind an Land oder Solar abregeln. Für jede Maßnahme sagt
der Plan, ob und wann eine Investition beschlossen wurde, wann sie umgesetzt wird, welche Alternativen geprüft
wurden und was sie kostet ([§ 14d EnWG](https://www.gesetze-im-internet.de/enwg_2005/__14d.html)). Die
Niederspannung erscheint meist als Summen je Zeitraum: die Zahl der Ortsnetzstationen (Ebene 6) und die
Kilometer Leitung (Ebene 7). gridplan liefert diese beiden für die Straßen, die du untersuchst. Anschlüsse
neuer Kunden, die Erneuerung alter Anlagen und die Mittelspannung kommen von anderswo.

## Glossar {#glossary}

| Begriff im Bericht | Auf Englisch | Bedeutung |
|---|---|---|
| Zukunft | future | Eine Art, wie sich die Straße entwickeln könnte: welches Haus wann was bekommt, an welcher Phase |
| zugelassener Anteil | accepted share | Der Anteil der Zukünfte, der eine Grenze reißen darf. Du legst ihn fest |
| reißt | breaks | In mindestens einem Moment wird eine Grenze überschritten |
| knapp | close | 1.000 Zukünfte konnten nicht klären, ob der Anteil über oder unter dem zugelassenen liegt |
| Abgang | feeder | Ein Kabel von der Ortsnetzstation und alles dahinter |
| Knoten | node | Eine Stelle im Netz, an der Kabel oder Häuser anschließen |
| Ortsnetzstation | substation | Wo aus Mittelspannung Niederspannung wird |
| Bemessung | rating | Was ein Kabel oder Transformator dauerhaft tragen darf |
| Maßnahme | fix | Was sich für die Straße tun lässt: ein zweites Kabel, ein größerer oder regelbarer Transformator, Begrenzung nach § 14a |
| regelbarer Ortsnetztransformator | regulated transformer | Ändert unter Last seine Übersetzung, um die Spannung an der Station zu halten |
| beschlossen | decided | Jemand hat diese Maßnahme gewählt und gesagt, warum. Sie ersetzt in den Summen die günstigste |
| in Betrieb | in service | Ab diesem Jahr ist die Maßnahme da |
| zweites Kabel | second cable | Eines neben dem bestehenden Kabel; jedes trägt die Hälfte |
| Heizstab | heating element | Elektrische Heizung in einer Wärmepumpe für sehr kalte Stunden und Warmwasser |
| Nullimpedanz | zero-sequence impedance | Wie schwer es unsymmetrischem Strom fällt, zurückzufließen |
| Gleichzeitigkeit | simultaneity | Die Spitze einer Gruppe im Verhältnis zur Summe ihrer Geräte |
