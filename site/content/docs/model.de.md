+++
title = "Wie es rechnet"
description = "Wie gridplan Zukünfte zieht, die Momente zum Rechnen wählt, ein Jahr bewertet, das Urteil fällt und eine Maßnahme wählt, und was es annimmt."
weight = 9
[extra]
search = "Aufnahmefähigkeit nach Monte Carlo: So rechnet es"
group = "Understand"
+++

## Eine Zukunft {#a-future}

In einer Zukunft wird für jeden Haushalt einmal ausgelost, wann Wärmepumpe, E-Auto und Solaranlage kommen,
wie groß sie sind und an welcher Phase sie hängen. Ein Gerät, das da ist, bleibt: Was 2030 da ist, ist 2035
noch da. Geräte, die du als bekannt angibst, sind in jeder Zukunft da; die übrigen kommen in ausgeloste
Haushalte, bis alle Haushalte zusammen den Anteil erreichen, den du angibst.

Die Ziehung hängt nur vom Haushalt, der Nummer der Zukunft und dem Seed ab. Eine andere Maßnahme, ein anderes
Jahr oder ein anderer Rechner ändert nichts daran; zwei Maßnahmen werden also an denselben Zukünften
verglichen.

## Die Tage {#the-days}

Jedes Jahr wird an fünf kalten Werktagen und einem klaren Sommertag in Schritten von zehn Minuten betrachtet:
864 Momente. Zehn Minuten sind das Intervall, über das die EN 50160 die Spannung bewertet. Ein lineares Modell,
die Ableitungen der Lastflussrechnung, sagt voraus, welche Momente die niedrigste Spannung, die höchste
Spannung und die höchste Auslastung haben. Diese werden vollständig gerechnet, dreiphasig und unsymmetrisch,
von [gridflow](https://hupe1980.github.io/gridflow/). Das lineare Modell wählt nur aus: Jede Zahl, die du
siehst, stammt aus der vollständigen Lastflussrechnung. Das zählt, denn lineare und vollständige Modelle
ergeben deutlich verschiedene Grenzen (de Carvalho et al., arXiv 2605.07989, 2026).

## Was reißt {#what-breaks}

Eine Zukunft reißt in einem Jahr, wenn in einem einzigen Moment

- die Spannung an einem Knoten der Niederspannung das Spannungsband der Studie verlässt,
- ein Kabel oder der Trafo mehr trägt, als die Studie erlaubt: seine Bemessung, wenn
  [`[loading]`](@/docs/study.de.md#loading) nicht mehr zulässt, oder
- die Lastflussrechnung keine Lösung hat.

Ein einziger Moment ist eine strenge Prüfung: Betriebsmittel halten kurze Überlast aus, und die EN 50160 lässt
Ausnahmen zu. Die Momente werden nach der Auslastung im Verhältnis zur jeweiligen Grenze gewählt; eine angegebene
Grenze wird also so vorausgewählt, wie sie bewertet wird.

Was andere Annahmen in der Vorführung bewirken:

| Angegeben | Wirkung |
|---|---|
| `[loading]`: Trafo 120 % | 2035 reißen 146 statt 151 von 500 Zukünften, denn dort reißt zuerst die Spannung; „Zweites Kabel“ hält bis 2040 statt 2035 |
| [`[medium_voltage]`](@/docs/study.de.md#medium-voltage): 0,99 an kalten Tagen, 1,03 am klaren Tag | Hält bis 2026 statt 2030 |
| Dasselbe: 1,03 an jedem Tag | Hält bis 2035, aber knapp |

Dort entscheidet der kalte Abend, also ändern Regeln für Solaranlagen nichts. Endet das Spannungsband bei 104 % statt
110 %, entscheiden Solaranlagen am Mittag:

| Angegeben | 2035 reißen | Längste Zeit über dem Band |
|---|---|---|
| Nichts | 68 % | 7 h 10 min |
| [`[feed_in]`](@/docs/study.de.md#feed-in): 50 % der Nennleistung | 46 % | 50 min |
| [`[peak_shaving]`](@/docs/study.de.md#peak-shaving): 70 % der Modulleistung | 57 % | 2 h 20 min |
| [`[reactive]`](@/docs/study.de.md#reactive-power): Q(U), cos φ 0,9 | 68 % | 6 h 30 min |
| Dasselbe: cos φ(P), cos φ 0,9 | 39 % | wieder entscheidet der kalte Abend |

Q(U) bewirkt hier wenig: Es beginnt bei 1,03 der Nennspannung und bezieht bei 1,04 ein Viertel dessen, was es kann.

## Spitzen und Gleichzeitigkeit {#peaks-and-simultaneity}

Zum Vergleich mit deinen eigenen Planungswerten nennt die Antwort die höchsten zehn Minuten der kalten Tage für jede
Gruppe: Haushalte ohne Geräte, Wärmepumpen mit Heizstab, E-Autos und alle zusammen. Es ist die mittlere der ersten 100
Zukünfte, an der Straße, wie sie ist, und ohne Steuerung nach § 14a. Die Gleichzeitigkeit ist diese Spitze durch die
Summe der Nennleistungen.

```console
Highest ten minutes of the cold days in 2035, middle of 100 futures:
    55 homes without devices      50 kW
    25 heat pumps                 90 kW, simultaneity 0.47
    30 cars                       59 kW, simultaneity 0.23
    55 homes with all devices    166 kW
```

## Wie lange es dauert {#how-long-it-lasts}

Wer plant, bewertet zehn Minuten anders als einen ganzen Abend. Für das erste Jahr, das nicht hält, nimmt
gridplan bis zu 20 gerissene Zukünfte, die mit den niedrigsten Nummern, und rechnet jede in allen 864 Momenten
vollständig. Die Antwort sagt dann, wie lange eine Grenze am Stück gerissen bleibt, in der mittleren Zukunft und
höchstens, und in wie vielen davon die Spannung die Wochenprüfung der EN 50160 besteht: 95 % der
10-Minuten-Werte zwischen 0,90 und 1,10 der Nennspannung, alle zwischen 0,85 und 1,10 (EN 50160:2010
§4.2.2.2). Die Prüfung nutzt das Band der Norm, nicht das deiner Studie. Die fünf kalten Werktage stehen für
eine Winterwoche, der klare Tag für eine Sommerwoche; eine Woche ohne Wochenende ist die strengere Prüfung. Die
20 sind gezogen wie alle anderen Zukünfte; die Antwort nennt also auch den Anteil aller gerissenen Zukünfte, der
bestehen würde, zu 95 % (Clopper und Pearson 1934): 20 von 20 heißt 83 bis 100 %, nicht Gewissheit.

```console
$ gridplan demo
…
How long: 10 min at a time in the middle of 20 broken futures, 30 min at most, at every step; all 20 pass EN 50160's weekly test, so 83 to 100 % of all broken futures would.
```

Die Straße der Vorführung reißt die strenge Prüfung 2035, aber kurz und in dem, was die Norm zulässt. Das ist ein Grund
zu fragen, ob Steuerung nach § 14a EnWG die Jahre bis zum Bau überbrückt, kein Grund, mit dem Planen aufzuhören.
`gridplan future STUDY N` sagt dasselbe für eine Zukunft, Jahr für Jahr.

## E-Autos, die dem Preis folgen {#cars-that-follow-the-price}

Mit einem [Tarif](@/docs/study.de.md#tariff) wartet ein Teil der E-Autos auf ein günstiges Zeitfenster.
Haushalte, die jeder für sich ihre Kosten senken, können einen Trafo stärker belasten als ungesteuertes Laden,
und ein zeitvariables Netzentgelt verschiebt die Spitze in sein Fenster, statt sie zu senken (Hein et al.,
arXiv 2610.05916, 2026). Wo Preise auf das Laden reagieren, verschwindet dieser Rückprall großteils, außer der
Zubau läuft örtlich voraus (Hirth, arXiv 2610.34133, 2026). Eine breite `spread` steht dafür.

Die Vorführung, wenn die Hälfte ihrer E-Autos auf 22:00 wartet:

| Die Vorführung | Ohne | Mit dem Tarif |
|---|---|---|
| Zukünfte, die 2035 reißen | 151 von 500 | 232 von 500 |
| Was zuerst reißt | zu niedrige Spannung an Knoten 124, gegen 18:20 | Überlast an Trafo 20, gegen 22:00 |
| Kabel und Trafo halten bis | 2045 | 2040 |

Füge den `[tariff]` von der [Seite zur Studie](@/docs/study.de.md#tariff) in `musterstrasse/study.toml` ein und
rechne erneut.

## Ein Neutralleiter, der sich hebt {#a-neutral-that-rises}

Mit [`[earthing]`](@/docs/study.de.md#four-wire) ist die Straße vieradrig. Ein einphasiges E-Auto oder eine
einphasige Wärmepumpe hebt dann den Neutralleiter an ihrem Haus an, und eine Spannung ist die Differenz zwischen
Phase und Neutralleiter. Die Vorführung mit einem Neutralleiter so stark wie eine Phase und 10 Ω an jedem
Haus:

| Die Vorführung | Dreiadrig | Vieradrig |
|---|---|---|
| Zukünfte, die 2035 reißen | 151 von 500 | 131 von 500 |
| Eine Grenze am Stück gerissen, höchstens | 30 min | 40 min |
| Hält bis | 2030 | 2030 |
| Der Neutralleiter gegen Erde, Zukunft 3 im Jahr 2040 | nicht sichtbar | höchstens 6,3 V |

Wird jedes Haus über 10 Ω geerdet, fließt ein Teil des Stroms über die Erde zurück, und weniger Zukünfte
reißen. Über 100 Ω reißen 2035 316 von 1.000, mehr als dreiadrig; ist der Neutralleiter zudem nur halb so stark
wie eine Phase, ist schon 2026 knapp (105 von 1.000), und 2030 reißt. Den Trafo über 2 Ω statt fest zu erden,
verschiebt 2035 von 131 auf 139 von 500; Erde mit 1.000 Ω·m statt 100 ändert bei so kurzen Kabeln nichts
Sichtbares. Die Erdung ist ein Wert, nach dem du fragst, nicht einer, den du rätst.

## Das Urteil {#the-verdict}

Nach 100, 200, 500 und 1.000 Zukünften prüft gridplan, ob der Anteil der gerissenen klar unter oder über dem
liegt, was du zulässt, und hört auf, sobald das der Fall ist. Jede Prüfung darf sich in jede Richtung in
höchstens 5 % ÷ 8 der Fälle irren (Bonferroni über vier Prüfungen und zwei Richtungen); früh zu prüfen schwächt
die Aussage also nicht. Können 1.000 Zukünfte es nicht entscheiden, sagt die Antwort „knapp“. Der Bereich neben
einer Anzahl ist ein Intervall nach Clopper und Pearson (1934) mit demselben Fehler: Es gilt zu 95 %, wann immer
gridplan aufhört, und enthält den zugelassenen Anteil genau dort, wo die Antwort knapp ist.

## Zweite Kabel nach Regel {#second-cables-by-a-rule}

Mit `second_cable = 0.65` betrachtet gridplan die ersten 100 Zukünfte der Straße mit dem Rest der Maßnahme,
etwa dem größeren Trafo, im letzten Jahr, in dem ein Abgang eine Grenze reißt. Der Abgang, in dem in den
meisten davon eine Grenze reißt, bekommt ein Kabel, dann der nächste, bis in anderen Abgängen höchstens in der
Hälfte des zugelassenen Anteils eine Grenze reißt. Ein Kabel endet am ersten Knoten, der mindestens 65 % des
Wegs zum fernsten Haus seines Abgangs liegt. Dann wird die Straße mit diesen Kabeln an allen Zukünften bewertet
wie jede andere Maßnahme. Ob die Kabel reichen, ist eine Antwort, keine Voraussetzung.

Ein Anteil von der Hälfte bis zwei Dritteln folgt Arnold, *Planungsgrundsätze für Niederspannungsnetze*
(2019); die Wahl der Abgänge ist eine eigene Annahme von gridplan.

## Phasen tauschen {#turning-phases}

Ein E-Auto an einer Phase, eine kleine Wärmepumpe an einer Phase, ein Haushaltsgerät: Welche Phase jedes nutzt,
wird ausgelost, also kann in einer Zukunft eine Phase eines Abgangs viel mehr tragen als die anderen. Das senkt
die Spannung dieser Phase zuerst und lässt den Neutralleiter den Unterschied tragen. Ein Netzbetreiber kann einen
Hausanschluss am Hausanschlusskasten um eine oder zwei Stellen der Phasenfolge drehen (L1→L2→L3→L1), sodass, was
L1 speiste, L2 speist; die Drehrichtung bleibt, Drehstrommotoren laufen weiter richtig herum. Das kostet einen
Einsatz, keinen Graben.

Mit `balance_phases = true` dreht gridplan einmal: im ersten Jahr, in dem die Straße mit dem Rest der Maßnahme zu oft
eine Grenze reißt. In jeder Zukunft nimmt es die Drehung, die die Phasen eines Abgangs am meisten ausgleicht, dann
die nächste, gemessen am mittleren Bedarf der kalten Tage und an der mittleren Einspeisung des klaren Tages, bis
keine mehr 5 % der Schieflast des Abgangs nimmt. Die Jahre davor bleiben, wie sie sind, und was später kommt, findet
die Phasen so vor. Einphasige Anschlüsse behalten die Phase der Netzdatei und zählen in der Bilanz mit. Dann wird
gerechnet wie bei jeder Maßnahme, an denselben Zukünften. Die Arbeit nennt die gedrehten Anschlüsse: den Mittelwert
über die ersten 100 Zukünfte, aufgerundet, bewertet mit `phase_turn`.

Angenommen ist, dass der Netzbetreiber die Geräte kennt, die jedes Haus dann hat, wie Smart Meter es ihm sagen
werden. Mit weniger Wissen leistet das Drehen weniger. Geräte, die die Phase eines Hauses von Moment zu Moment
wechseln, erreichen mehr (Cleenwerck, arXiv 2612.05641, 2026); sie sind nicht abgebildet.

| Die Vorführung, von denselben 500 Zukünften | Wie sie ist | Phasen 2035 getauscht | Steuerung nach § 14a |
|---|---|---|---|
| Reißen 2030 | 31 | 31 | 23 |
| Reißen 2035 | 151 | 79 | 122 |
| Reißen 2040 | 410 | 351 | 336 |
| Gedrehte Hausanschlüsse | – | 5 | – |

Fünf Einsätze halbieren die Zukünfte, die 2035 reißen, aber es sind noch 16 %, und die Vorführung lässt 10 % zu:
Drehen allein verschiebt das Jahr nicht. Füge `[[fix]]` mit `balance_phases = true` zu
`musterstrasse/study.toml` hinzu und rechne noch einmal.

## Die günstigste Maßnahme {#the-cheapest-fix}

Die günstigste Maßnahme ist die mit den niedrigsten Kosten, angegeben oder aus deinen Preisen, die mit einem
feststehenden Urteil bis zum letzten Jahr hält. Steuerung nach § 14a EnWG ist nie darunter: Sie beendet die
Pflicht zum Ausbau nicht (BNetzA BK6-22-300, Anlage 1, Ziffer 6). Hält die Straße ohne Maßnahme bis zum letzten
Jahr, wird keine genannt.

Hält keine Maßnahme bis zum letzten Jahr, nennt die Antwort die mit Kosten, die am längsten hält, und länger als
die Straße ohne Maßnahme; von zweien, die gleich lange halten, die günstigere. Sie sagt, bis wann: Die Straße
braucht dann später mehr, und ein Gebiet zählt diese Maßnahme statt gar keiner.

## Eine Anschlussanfrage {#a-connection-request}

Eine [Anfrage](@/docs/study.de.md#connection-requests) ist ein dreiphasiger Anschluss, der an seinem Knoten zur
Straße seines Jahres kommt, mit einer beschlossenen Maßnahme, die dann in Betrieb ist. Sie wird an den ersten 500
Zukünften beurteilt, nach derselben Regel wie die Straße: Sie passt, wenn die Straße mit ihr in höchstens so vielen
davon eine Grenze reißt, wie die Studie zulässt. Eine Straße, die schon ohne sie zu oft reißt, kann einer Last
nichts versprechen. Eine Anfrage, die daran nichts ändert, etwa eine Solaranlage, wo die Winterabende das Problem
sind, passt trotzdem: Jede Grenze, die reißt, reißt mit ihr in keiner der 500 Zukünfte weiter, Stelle für Stelle
und in denselben Momenten.

Das Meiste, was passt, wird durch Halbieren gesucht, in Schritten von 0,5 kW. Für eine Anfrage, die nicht passt,
wird jede Maßnahme der Studie im Jahr der Anfrage geprüft, eine beschlossene im ersten Jahr ihres Betriebs; die,
mit denen sie passt, nennt die Antwort mit ihren Kosten. Eine Last, die zu jeder Zeit ihre volle Leistung zieht, ist
die strengste Lesart; eine gesteuerte Wärmepumpe oder Ladestelle passt mit mehr. Die Stunden, in denen eine Grenze
reißt, kommen aus jedem Schritt der sechs Tage der ersten 20 Zukünfte, mit der Anfrage bei voller Leistung und ohne
sie: was sie hinzufügt.

In der Vorführung passen am Knoten 124 im Jahr 2026 34,5 kW, 2030 3,5 kW und ab 2035 nichts mehr.

## Was es annimmt {#what-it-assumes}

Jeder Bericht nennt alle Annahmen. Diese zählen am meisten:

| Annahme | Quelle |
|---|---|
| Ein Haushalt braucht ständig 0,08 bis 0,22 kW, abends 0,05 bis 0,25 kW mehr und ab und zu ein Gerät mit 2 bis 4,6 kW auf einer Phase | angepasst an [gemessene Häuser](@/docs/checks.de.md#homes) |
| Eine Wärmepumpe zieht 2 bis 4 kW und läuft 70 bis 100 % eines kalten Tages, im Sommer gar nicht; ihr Heizstab mit 3 bis 6 kW läuft bis zu 5 % der Zeit. Bis 4,6 kW hängt jede zweite an einer Phase | angepasst an dieselben Häuser; die Phasen sind eigene Annahme von gridplan |
| Ein E-Auto lädt mit 11 kW, sobald es heimkommt, jedes vierte mit 3,7 kW auf einer Phase | VDE FNN und BDEW, Gleichzeitigkeit an privaten Ladepunkten |
| Eine Solaranlage hat 5 bis 12 kW und erreicht am klaren Tag 85 % davon, alle zugleich; kein Speicher | eigene Annahme von gridplan |
| Haushalte und Wärmepumpen haben cos φ 0,97, E-Autos und Solaranlagen 1 | eigene Annahme von gridplan |
| Ein regelbarer Trafo hat neun Stufen zu 2,5 % | TU Clausthal, Projekt e-home; Arnold 2019 |
| Wo die Netzdatei keine Nullimpedanz nennt, fließt unsymmetrischer Strom durch einen Neutralleiter der angegebenen Stärke zurück, nicht durch die Erde | IEC 60909-2 |
| Ohne `[medium_voltage]` bleibt die Mittelspannung in jedem Moment bei der Spannung der Einspeisung aus der Netzdatei | eigene Annahme von gridplan; [angeben](@/docs/study.de.md#medium-voltage) |
| Ohne `[earthing]` sind Netze dreiadrig: Der Neutralleiter steckt in der Nullimpedanz, seine eigene Spannung ist null | die gelesenen Netzformate; [nicht geprüft](@/docs/checks.de.md#not-checked) |
| Mit `[earthing]` ist die Straße vieradrig, TN-C-S: ein Neutralleiter in jedem Kabel nach Carsons Gleichungen über Erde von 100 Ω·m, wenn nichts anderes angegeben ist, geerdet am Trafo (fest, wenn nichts anderes angegeben ist) und an jedem Haus, nicht an Kabelverteilern. Spannungen werden gegen ihn bewertet, wie es die EN 50160 tut | IEC 60364-1; Carson 1926 |
| Ein E-Auto, das auf einen Tarif wartet, beginnt, wenn sein Fenster öffnet; Wärmepumpen folgen ihm nicht | Hein et al. 2026; eigene Annahme von gridplan |
| Ohne `[feed_in]` speisen Solaranlagen alles ein, was der Haushalt nicht selbst braucht. Mit ihm werden neue Anlagen an ihrem Anschluss begrenzt, dauerhaft oder für die angegebenen Jahre nach ihrem Kommen; Anlagen aus der Netzdatei oder heute schon in einem Haus nicht | § 9 EEG 2027, Begrenzung am Netzverknüpfungspunkt; [angeben](@/docs/study.de.md#feed-in) |
| Ohne `[peak_shaving]` zählen Solaranlagen mit allem, was sie am klaren Tag erzeugen. Mit ihm zählt jede, auch die von heute, mit höchstens dem angegebenen Anteil ihrer Modulleistung; gibt es dazu eine Begrenzung der Einspeisung, gilt das Kleinere, nicht das Produkt | § 11 Abs. 2 EnWG; VDE FNN, *Spitzenkappung*, 2017; [angeben](@/docs/study.de.md#peak-shaving) |
| Ohne `[reactive]` beziehen Solaranlagen keine Blindleistung. Mit ihm folgen neue Anlagen Q(U) nach der mittleren Spannung der Außenleiter ihres Anschlusses, solange sie Leistung erzeugen, die eines Anschlusses als ein Wechselrichter, oder cos φ(P) nach dem, was sie nach einer Begrenzung erzeugen | VDE-AR-N 4105:2026-03 §5.7.2.4; [angeben](@/docs/study.de.md#reactive-power) |

Zwei Grenzen der Werte für Wärmepumpen: Die gemessenen nutzen Wasser von 10 bis 12 °C, und eine mit Außenluft
zieht für dieselbe Wärme mehr. Die gemessenen Winter waren mild. Planst du Luft-Wärmepumpen in älteren Häusern,
gib mit `growth.heat_pump.kw` einen größeren Bereich an.

## Überall dasselbe Ergebnis {#the-same-result-everywhere}

Dasselbe Netz, dieselbe Studie und dieselbe Version ergeben dasselbe Ergebnis, bis aufs letzte Bit, mit jeder
Zahl von Threads, auf jedem Prozessor und im Browser. [Tests](@/docs/checks.de.md#the-calculation) halten es dort.
