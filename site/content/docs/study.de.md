+++
title = "Die Studiendatei"
description = "Jedes Feld einer gridplan-Studie: Jahre, Grenzen, Haushalte, Zuwachs, Begrenzungen, Maßnahmen, Preise, Vorlaufzeiten, Anschlussanfragen und Entscheidung."
weight = 3
[extra]
search = "Studiendatei: Zuwachs, Grenzen, Maßnahmen, Kosten"
group = "Use"
+++

Eine Studie ist eine TOML-Datei. Zusammen mit dem Netz enthält sie alles, wovon eine Antwort abhängt. Diese
hier ist die der Vorführung:

```toml
# Musterstraße: eine erfundene Straße. Ändere eine Zahl und rechne neu.
name = "Musterstraße"
grid = "street.json"
years = [2026, 2030, 2035, 2040, 2045]

# Eine Zukunft von zehn darf eine Grenze reißen. Deine Entscheidung: Eine amtliche Zahl gibt es nicht.
accept = 0.10
seed = 1

# Bezogen auf die Nennspannung, an jedem Haus und Kabelverteiler.
[voltage]
min = 0.90
max = 1.10

# Jede Last des Netzes ist ein Haushalt. Im letzten Haus des ersten Abgangs wohnen sechs.
[homes]
count = { 2124 = 6 }

# Der Anteil der Haushalte mit einem Gerät. Ersetze ihn durch dein regionales Szenario.
[growth.heat_pump]
share = { 2026 = 0.10, 2030 = 0.30, 2045 = 0.80 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

[growth.car]
share = { 2026 = 0.10, 2030 = 0.35, 2045 = 0.90 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

[growth.solar]
share = { 2026 = 0.12, 2030 = 0.22, 2045 = 0.45 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

# Was gebaut wird, kostet deine Sätze, verlegt und eingebaut. Das sind Sätze für 2030; ersetze sie durch deine.
[prices]
cable_m = 150                   # Euro je Meter zweites Kabel: 25 für das Kabel, 125 für den Graben
transformer = { 400 = 30000 }   # Euro nach Größe in kVA, davon 10000 für den Einbau; ergänze deine Größen
regulated = 7500                # was ein regelbarer Trafo mehr kostet
source = "Agora Energiewende, Kosteneffizienter Ausbau des Verteilnetzes, Tabelle 4"
date = "2026-10"

# How many months before a part is in service the work on it has to begin: planning, permits, delivery
# and building. Replace these with your own.
[lead_time]
cable = 18
transformer = 24
source = "erfunden, nur zur Vorführung"
date = "2026-12"

# Was man tun könnte. Jede Maßnahme wird an denselben Zukünften gemessen, und diese Regeln passen zu jeder Straße:
# ein zweites Kabel neben jedem Abgang, der reißt, über 65 % des Wegs bis zu seinem letzten Haus, und ein
# Trafo eine Größe größer aus deiner Preisliste. Nenn stattdessen einen Knoten oder eine Größe, wenn du es besser weißt:
# second_cable_to = 116, transformer_kva = 400.
[[fix]]
name = "Zweites Kabel"
second_cable = 0.65

[[fix]]
name = "Regelbarer Trafo"
transformer_steps = 1
regulated_voltage = 1.02

[[fix]]
name = "Kabel und Trafo"
second_cable = 0.65
transformer_steps = 1

[[fix]]
name = "Steuerung nach § 14a"
limit_14a = true

# Was du entschieden hast, und warum. Jeder, der die Straße öffnet, sieht es dann:
# [decision]
# fix = "Kabel und Trafo"
# year = 2033                   # in Betrieb ab
# reason = "Der Trafo wird ohnehin erneuert"
# by = "Netzplanung"            # eine Person oder ein Team
# date = "2026-12"
```

## Felder {#fields}

| Feld | Bedeutung |
|---|---|
| `name` | Wie du die Straße nennst, höchstens 60 Zeichen; der Titel des Berichts. Optional |
| `grid` | Das Netz, relativ zur Studie: eine Datei von pandapower oder gridflow oder ein Ordner mit den Tabellen von SimBench |
| `like` | Eine Studie im selben Ordner. `years`, `accept`, `seed`, `voltage`, `medium_voltage`, `loading`, `tariff`, `feed_in`, `peak_shaving`, `reactive`, `prices`, `lead_time`, der Zuwachs jedes Geräts und die Maßnahmen, die [Regeln](#fixes) sind, kommen aus ihr, wenn sie hier nicht stehen. [Viele Straßen](@/docs/area.de.md) |
| `years` | Die untersuchten Jahre, aufsteigend, jedes einmal, 1 bis 12 |
| `accept` | Der Anteil der Zukünfte, die eine Grenze reißen dürfen, über 0 und höchstens 0.5. Deine Entscheidung: Eine amtliche Zahl gibt es nicht |
| `seed` | Der Startwert der Zufallsziehungen. Optional, 1 |
| `voltage.min`, `voltage.max` | Das Spannungsband an jedem Knoten der Niederspannung, bezogen auf die Nennspannung: `min` ab 0.5 und unter 1, `max` über 1 und höchstens 1.5. Die EN 50160 setzt 0.90 bis 1.10 für 10-Minuten-Mittelwerte; ohne `medium_voltage` lass darin Platz für das, was die Mittelspannung verbraucht |
| `medium_voltage` | Die Mittelspannung nach Jahreszeit, siehe unten. Optional, die Quellspannung der Netzdatei |
| `loading` | Die höchste Auslastung von Trafos und Kabeln, siehe unten. Optional, 100 % der Bemessung |
| `cable.neutral` | Der Querschnitt des Neutralleiters im Verhältnis zum Außenleiter, 0.2 bis 1.5. Nötig, wenn Kabel keine Nullimpedanz haben, oder mit `earthing`; mit `source` und `date` |
| `earthing` | Die Straße vieradrig, siehe unten. Optional |
| `homes.count` | Haushalte hinter einer Last, nach Nummer der Last, mindestens 1. Jede andere Last ist ein Haushalt |
| `homes.fixed` | Lasten, die keine Haushalte sind, und Erzeuger, die keine Solaranlagen sind. Sie behalten jederzeit die Leistung der Netzdatei, und die Antwort nennt sie mit ihr |
| `homes.known` | Haushalte, die heute eine Wärmepumpe (`heat_pump`), ein E-Auto (`car`) oder eine Solaranlage (`solar`) haben, als Listen von Nummern der Lasten. Eine Nummer steht dort einmal für jeden solchen Haushalt dahinter |
| `growth.heat_pump`, `.car`, `.solar` | Wie sich ein Gerät verbreitet, siehe unten |
| `tariff` | E-Autos, die auf ein günstiges Zeitfenster warten, siehe unten. Optional |
| `feed_in` | Eine Begrenzung dessen, was neue Solaranlagen einspeisen, siehe unten. Optional, keine Begrenzung |
| `reactive` | Die Blindleistung, die neue Solaranlagen beziehen, Q(U) oder cos φ(P), siehe unten. Optional, keine |
| `peak_shaving` | Womit eine Solaranlage in der Planung höchstens zählt, siehe unten. Optional, mit allem, was sie erzeugt |
| `fix` | Was man tun könnte, bis zu achtmal |
| `prices` | Was Kabel und Trafos kosten, siehe unten. Optional |
| `lead_time` | Wie lange vor der Inbetriebnahme die Arbeit beginnen muss, siehe unten. Optional |
| `decision` | Was du entschieden hast, siehe unten. Optional |

### Zuwachs {#growth}

| Feld | Bedeutung |
|---|---|
| `share` | Der Anteil aller Haushalte, die das Gerät in den genannten Jahren haben, 0 bis 1, mindestens ein Jahr. Er ändert sich gleichmäßig zwischen ihnen, bleibt außerhalb gleich und sinkt nie: Ein Gerät verschwindet nicht wieder aus einem Haushalt. Ein Gerät, das keine Rolle spielt, hat den Anteil 0 |
| `source`, `date` | Woher die Zahlen stammen, und der Monat ihrer Veröffentlichung |
| `kw` | Kleinste und größte Nennleistung, etwa `[2.0, 4.0]`, höchstens 100 kW, anstelle des eingebauten Bereichs. Bei einer Wärmepumpe: der Verdichter ohne Heizstab. Optional |

Die Zahlen für den Zuwachs musst du selbst finden. Wenn dein Netzbetreiber einen Netzausbauplan nach § 14d EnWG
vorlegt, ist dessen Regionalszenario ein guter Ort zum Suchen.

### Mittelspannung {#medium-voltage}

Das Spannungsband eines Knotens der Niederspannung ist das, was nach der Mittelspannung übrig bleibt. Die
Mittelspannung ist nicht konstant: An einem kalten Abend zieht die ganze Region, und sie sinkt; an einem sonnigen
Mittag speisen Solaranlagen ein, und sie steigt. Ohne diesen Abschnitt gilt die Quellspannung der Netzdatei in
jedem Moment, und die Antwort sagt es.

```toml
[medium_voltage]
winter = 1.00        # an den kalten Tagen, bezogen auf die Nennspannung der Mittelspannung
summer = 1.03        # am klaren Tag
source = "control centre, 2025 measurements at the substation"
date = "2026-12"
```

| Feld | Bedeutung |
|---|---|
| `winter`, `summer` | Die Mittelspannung dort, wo sie die Straße speist, bezogen auf ihre Nennspannung, 0.9 bis 1.1 |
| `source`, `date` | Woher die Zahlen stammen, und ihr Monat |

Sie setzt die Quellspannung des Netzes in jedem Moment ihrer Jahreszeit, in der Vorauswahl wie im Lastfluss. Ein
regelbarer Trafo regelt weiterhin gegen sie. Sie wird mit `like` übernommen.
[Was sie in der Vorführung bewirkt](@/docs/model.de.md#what-breaks)

### Auslastung {#loading}

Ohne diesen Abschnitt reißt ein Trafo oder Kabel eine Grenze, sobald ein 10-Minuten-Mittelwert seine Bemessung
übersteigt. Ein Trafo verträgt stundenlang mehr, an einem kalten Tag erst recht (zyklische Belastung, IEC 60076-7),
und viele Netzbetreiber lassen das zu. Gib an, was deiner zulässt:

```toml
[loading]
transformer = 1.2    # 120 % der Bemessung für zehn Minuten
cable = 1.0
source = "planning guideline 2026"
date = "2026-12"
```

| Feld | Bedeutung |
|---|---|
| `transformer`, `cable` | Die höchste Auslastung bezogen auf die Bemessung, 0.5 bis 2 |
| `source`, `date` | Woher die Grenzen stammen, und ihr Monat |

Die Grenzen gelten an jedem untersuchten Tag, kalt oder klar; gib die an, die gilt, wenn die Straße am stärksten
belastet ist. Sie werden mit `like` übernommen. [Was sie in der Vorführung bewirken](@/docs/model.de.md#what-breaks)

### Einspeisung {#feed-in}

Ohne diesen Abschnitt schickt eine Solaranlage alles in die Straße, was sie über den Eigenverbrauch des Haushalts
hinaus erzeugt, und die Antwort sagt es unter ihren Annahmen. § 9 EEG 2027 (BGBl. 2026 I
Nr. 426) begrenzt neue Dachanlagen auf 50 % ihrer Nennleistung: unter 20 kW nur ohne Direktvermarktung und bis ihr
Smart Meter eingebaut ist und den Steuerungstest des Netzbetreibers bestanden hat, von 20 bis unter 100 kW
dauerhaft. Gib die Begrenzung an, und wie lange sie gilt:

```toml
[feed_in]
solar = 0.5          # eine Anlage mit 10 kW schickt höchstens 5 kW in die Straße
years = 2            # bis ihr Smart Meter eingebaut und geprüft ist
source = "EEG 2027"
date = "2027-01"
```

| Feld | Bedeutung |
|---|---|
| `solar` | Was eine neue Anlage an ihrem Anschluss einspeisen darf, bezogen auf ihre Nennleistung, 0 bis 1 |
| `years` | Wie viele Jahre nach ihrer Ankunft eine Anlage begrenzt bleibt, 1 bis 50; ohne das Feld dauerhaft |
| `source`, `date` | Woher die Begrenzung stammt, und ihr Monat |

Die Begrenzung gilt am Anschluss, nach dem Eigenverbrauch des Haushalts, so wie das EEG sie am Netzverknüpfungspunkt
setzt; was darüber liegt, wird nicht erzeugt. Sie gilt für Anlagen, die in den untersuchten Jahren hinzukommen.
Anlagen aus der Netzdatei oder heute schon in einem Haushalt und solche, deren Begrenzung abgelaufen ist, speisen
alles ein, was sie erzeugen. Die Haushalte, die gridplan zieht, haben 5 bis 12 kW, also endet die Begrenzung des
EEG für sie; wie viele Jahre das dauert, hängt vom Smart-Meter-Rollout des Netzbetreibers ab und ist deine Angabe.
Anlagen bis 7 kW brauchen kein Smart Meter (§ 29 MsbG), also bleiben manche begrenzt: Gib die Jahre für die
größeren an, oder keine Jahre, wo wenige ein Smart Meter bekommen. Anlagen, die im ersten untersuchten Jahr schon
da sind, zählen, als kämen sie in diesem Jahr. Der Bericht hat einen Regler für die Begrenzung, auch wenn die Studie
keine nennt; er behält die `years` der Studie, und ohne sie gilt die Begrenzung dauerhaft. Sie wird mit `like`
übernommen.

### Spitzenkappung {#peak-shaving}

Ein Netzbetreiber muss ein Netz nicht für das letzte Kilowatt Solar bauen. Ab dem 1. Januar 2027 muss er mit
Spitzenkappung planen: Je Anlage und Jahr dürfen bis zu 3 % der Energie entfallen (§ 11 Abs. 2 EnWG, BGBl. 2026 I
Nr. 425). Für Solaranlagen macht der VDE-FNN-Hinweis *Spitzenkappung* (Februar 2017, Tabelle 1) daraus eine
Planungsgröße: 70 % der Modulleistung, in jeder Spannungsebene, für neue und bestehende Anlagen.

```toml
[peak_shaving]
solar = 0.7
source = "VDE FNN, Hinweis Spitzenkappung, Tabelle 1"
date = "2017-02"
```

| Feld | Bedeutung |
|---|---|
| `solar` | Womit eine Solaranlage höchstens zählt, im Verhältnis zu ihrer Modulleistung, über 0 und höchstens 1 |
| `source`, `date` | Woher die Zahl kommt, und ihr Monat |

Das gilt für jede Solaranlage, auch für die der Netzdatei, an der Anlage selbst. Eine Begrenzung aus `[feed_in]`
gilt am Anschluss, nach dem Eigenverbrauch. Mit beiden zählt das Kleinere, nie das Produkt: Einer Anlage, die schon
begrenzt ist, nimmt die Kappung weniger Energie. Die Zahl erlaubt, so zu planen; sie setzt voraus, dass der
Netzbetreiber die Anlagen sehen und steuern kann. Ohne diesen Abschnitt zählen Solaranlagen mit allem, was sie
erzeugen, bis 85 % ihrer Leistung, und die Antwort sagt es. Sie wird mit `like` übernommen.
[Was sie in der Vorführung bewirkt](@/docs/model.de.md#what-breaks)

### Blindleistung {#reactive-power}

Ein Wechselrichter, der beim Einspeisen Blindleistung bezieht, senkt die Spannung, die er hebt. Die VDE-AR-N
4105:2026-03 §5.7.2.4 kennt zwei Kennlinien. Neue Anlagen werden mit Q(U) ausgeliefert; der Netzbetreiber kann
stattdessen cos φ(P) verlangen. Ohne diesen Abschnitt beziehen Solaranlagen keine, und die Antwort sagt es unter
ihren Annahmen. Gib sie an:

```toml
[reactive]
curve = "q_u"        # q_u nach der Spannung, cos_phi_p nach dem, was die Anlage erzeugt
solar = 0.9          # cos φ bei Nennleistung: 0.95 bis 4,6 kVA, darüber 0.9
source = "VDE-AR-N 4105:2026-03"
date = "2026-03"
```

| Feld | Bedeutung |
|---|---|
| `curve` | `q_u` oder `cos_phi_p` |
| `solar` | cos φ einer neuen Anlage bei Nennleistung, untererregt, 0.8 bis 1: das Ende beider Kennlinien |
| `source`, `date` | Woher die Kennlinie stammt, etwa aus den Technischen Anschlussbedingungen des Netzbetreibers, und ihr Monat |

**Q(U)** folgt der Spannung am Anschluss, dem Mittel seiner Außenleiter. Von 0,97 bis 1,03 der Nennspannung
bezieht sie nichts, darüber in gerader Linie mehr bis zur Blindleistung von `solar` bei Nennleistung ab 1,07.
Unter 0,97 gibt sie stattdessen Blindleistung ab. Eine Anlage regelt nur, solange sie Leistung erzeugt; die
kalten Abende berührt das nicht. Die neuen Anlagen eines Anschlusses rechnet gridplan als einen Wechselrichter
ihrer summierten Nennleistung.

**cos φ(P)** folgt dem, was die Anlage erzeugt. Bis zur halben Nennleistung bezieht sie nichts; darüber fällt
cos φ geradlinig auf `solar` bei Nennleistung. Was sie erzeugt, zählt nach einer Begrenzung aus `[feed_in]`.

Im Totband tut Q(U) nichts, knapp darüber wenig: Bei 104 % bezieht es ein Viertel dessen, was es kann. Auf
einer Straße, deren Band dort endet, hilft es kaum, cos φ(P) dagegen in jeder sonnigen Stunde
([was die Vorführung zeigt](@/docs/model.de.md#what-breaks)). Beide gelten für Anlagen, die in den untersuchten
Jahren hinzukommen; Anlagen aus der Netzdatei oder heute schon in einem Haushalt beziehen keine. Im Bericht
wählst du die Kennlinie und stellst ihren cos φ ein, auch wenn die Studie keine nennt. Sie wird mit `like`
übernommen.

### Tarif {#tariff}

Ohne diesen Abschnitt lädt jedes E-Auto, sobald es nach Hause kommt, und die Ankünfte des Abends verteilen die
Spitze. Mit einem dynamischen Tarif oder einem zeitvariablen Netzentgelt (§ 14a EnWG, Modul 3) warten viele Autos
auf die günstigen Stunden und starten gemeinsam. Das ist ein Szenario zum Vergleichen, keine Prognose:

```toml
[tariff]
share = 0.5          # der E-Autos, die auf das Zeitfenster warten
from = "22:00"       # wann es beginnt; es endet um 06:00
spread = 0           # Minuten, über die sich ihre Ladebeginne verteilen
source = "Szenario Netzentgelt Modul 3"
date = "2026-12"
```

| Feld | Bedeutung |
|---|---|
| `share` | Der Anteil der E-Autos, 0 bis 1, die auf das Zeitfenster warten. Welche, wird für jeden Haushalt gezogen |
| `from` | Wann das Zeitfenster beginnt, `HH:MM` auf zehn Minuten genau. Es endet um 06:00; ein Auto, das darin nach Hause kommt, startet sofort |
| `spread` | Minuten, 0 bis 480, über die sich die Ladebeginne wartender Autos verteilen. 0 ist ein Preis, den alle sehen; eine breitere Verteilung steht für Preise, die auf das Laden reagieren |
| `source`, `date` | Woher das Szenario stammt, und sein Monat |

Wärmepumpen behalten ihr Muster. Welche Autos warten, wird getrennt von allem anderen gezogen, also gibt eine
Studie ohne Tarif dieselben Zukünfte wie zuvor. [Was er in der Vorführung bewirkt](@/docs/model.de.md#cars-that-follow-the-price)

### Vieradrig {#four-wire}

Ohne diesen Abschnitt wird ein Netz so gelesen, wie seine Datei es angibt: Außenleiter gegen Erde, der
Neutralleiter in die Nullimpedanz der Kabel eingerechnet, seine eigene Spannung null. Mit ihm baut gridplan die
Straße vieradrig auf, als TN-C-S, über gridflow:

```toml
[cable]
neutral = 1.0        # der Neutralleiter bezogen auf einen Außenleiter: 1.0 für NAYY 4x150
source = "cable register"
date = "2026-12"

[earthing]
customer_ohm = 10    # Erdungswiderstand an jedem Haus
transformer_ohm = 2  # am Sternpunkt des Trafos; ohne ihn starr geerdet
earth_ohm_m = 100    # spezifischer Erdwiderstand; ohne ihn 100
source = "foundation earth electrodes"
date = "2026-12"
```

| Feld | Bedeutung |
|---|---|
| `customer_ohm` | Der Erdungswiderstand an jedem Haus in Ω, 0 bis 1000. Ein Fundamenterder hat einige bis einige zehn Ohm; frag, wer sie misst |
| `transformer_ohm` | Der Erdungswiderstand am Sternpunkt des Trafos in Ω, 0 bis 100. Optional: ohne ihn starr geerdet, und die Antwort sagt es. Der Netzbetreiber misst ihn |
| `earth_ohm_m` | Der spezifische Erdwiderstand in Ω·m, 1 bis 10.000: etwa 100 für Lehm, 1.000 für trockenen Sand. Optional: ohne ihn 100, und die Antwort sagt es |
| `source`, `date` | Woher die Zahlen stammen, und ihr Monat |

Jedes Kabel der Niederspannung führt dann einen Neutralleiter der Stärke, die `cable.neutral` angibt. Seine
Impedanzen folgen aus der Mitimpedanz des Kabels nach den Carson-Gleichungen über Erde mit `earth_ohm_m`;
Nullimpedanzen der Netzdatei werden nicht benutzt. Der Neutralleiter ist am Trafo über `transformer_ohm` geerdet,
dessen Unterspannungswicklung dafür einen geerdeten Sternpunkt braucht (Dyn5 hat einen), und an jedem Haus über
`customer_ohm`; Kabelverteiler sind nicht geerdet. Eine Spannung wird zwischen Außenleiter und Neutralleiter
bewertet, und `gridplan future` und der Bericht sagen, wie weit der Neutralleiter gegen Erde steigt.

### Maßnahmen {#fixes}

Eine Maßnahme ist eine einzelne oder mehrere zusammen, gemessen an denselben Zukünften wie die Straße, wie sie ist.

| Feld | Bedeutung |
|---|---|
| `name` | Wie du sie nennst, eindeutig, höchstens 60 Zeichen |
| `second_cable` | Ein zweites Kabel wie das vorhandene neben jedem Abgang, der reißt, über diesen Anteil des Wegs von der Station bis zu seinem fernsten Haus, 0.1 bis 1 |
| `transformer_steps` | Ein Trafo so viele Größen größer, 1 bis 5, nach den Größen in deinen [Preisen](#prices) |
| `second_cable_to` | Ein zweites Kabel bis zu diesem Knoten, wenn du es besser weißt als die Regel |
| `transformer_kva` | Ein Trafo dieser Größe, wenn du es besser weißt |
| `regulated_voltage` | Ein Trafo, der diese Spannung an der Station hält, bezogen auf die Nennspannung, 0.9 bis 1.1, etwa 1.02 |
| `balance_phases` | Hausanschlüsse werden einmal auf andere Phasen gedreht, im ersten Jahr, das reißt, so wenige wie nötig. [Wie](@/docs/model.de.md#turning-phases) |
| `limit_14a` | Wallboxen und Wärmepumpen werden auf das gehalten, was § 14a EnWG ihnen garantiert, 4,2 kW (BNetzA BK6-22-300). Eine Brücke: Die Ausbaupflicht bleibt |
| `cost` | `{ eur, source, date }`, etwa ein Angebot. Er zählt anstelle der Preise |

`second_cable`, `transformer_steps` und `balance_phases` sind Regeln: Sie passen zu jeder Straße, also haben Straßen, die dieser [folgen](@/docs/area.de.md),
sie auch. Die Hälfte bis zwei Drittel eines Abgangs sind für ein zweites Kabel üblich. Die Antwort nennt die Knoten,
die Meter und die Größe, zu denen eine Regel kam, und
[wie gridplan die Abgänge wählt](@/docs/model.de.md#second-cables-by-a-rule). Um genau diese zu behalten, was immer
du später änderst, gib sie als Knoten und Größe an. Eine Maßnahme, die einen Knoten, eine Größe oder Kosten nennt,
gehört zu ihrer Straße und wird nicht übernommen. Eine Maßnahme gibt das Kabel als Regel oder als Knoten an, den
Trafo in Größen oder in kVA, nicht beides.

Eine Maßnahme ohne Kosten wird bewertet, aber nie die günstigste genannt. Eine, die in einer Straße nichts bewirkt,
bleibt mit dem Grund im Vergleich.

### Preise {#prices}

gridplan multipliziert, was eine Maßnahme baut, mit deinen Sätzen. Die Mengen kennt es: die Meter zweites Kabel aus
dem Netz, die Größe des Trafos aus der Maßnahme und die Hausanschlüsse, die eine Maßnahme dreht, aus den Zukünften.

| Feld | Bedeutung |
|---|---|
| `cable_m` | Euro für einen Meter zweites Kabel, verlegt |
| `transformer` | Euro für einen Trafo, eingebaut, nach seiner Größe in kVA: `{ 400 = 30000, 630 = 37000 }`. Nenn alle Größen, die du verwendest; `transformer_steps` zählt an ihnen entlang |
| `regulated` | Was ein regelbarer Trafo mehr kostet als ein anderer seiner Größe |
| `phase_turn` | Euro für das Drehen eines Hausanschlusses auf andere Phasen: ein Einsatz einer Elektrofachkraft, kein Graben |
| `source`, `date` | Woher die Sätze stammen, und ihr Monat |

Jeder Satz ist optional, aber der Abschnitt nennt mindestens einen. Fehlt eine Zahl, sind die Kosten unbekannt,
und die Antwort nennt die Zahl: den Satz oder die Länge des Kabels, wenn das Netz sie nicht angibt. Ein Satz für
eine ähnliche Größe wird nicht stattdessen verwendet.

### Vorlaufzeiten {#lead-times}

Monate zwischen dem Beginn der Arbeit und der Inbetriebnahme: Planung, Genehmigung, Lieferung und Bau zusammen.

| Feld | Bedeutung |
|---|---|
| `cable` | Monate für ein zweites Kabel, 0 bis 240 |
| `transformer` | Monate für einen Trafo, regelbar oder nicht |
| `phase_turn` | Monate für das Drehen von Hausanschlüssen |
| `source`, `date` | Woher die Zahlen stammen, etwa aus deinem Rahmenvertrag, und ihr Monat |

Eine Maßnahme dauert so lange wie ihr langsamster Teil, und die Inbetriebnahme zählt ab Januar: Ein Kabel mit 18
und ein Trafo mit 30 Monaten, in Betrieb ab 2033, beginnen spätestens im Juli 2030. Fehlt für einen Teil die
Vorlaufzeit, ist der Beginn unbekannt, und die Antwort nennt die fehlende Zahl. gridplan bringt keine
Vorlaufzeiten mit: Sie hängen von Lieferant, Vertrag und Straße ab.

### Anschlussanfragen {#connection-requests}

```toml
[[request]]
name = "Wallbox Birkenweg 4"
node = 124
kw = 22
kind = "load"
year = 2030
```

| Feld | Bedeutung |
|---|---|
| `name` | Wie du sie nennst, höchstens 60 Zeichen, eindeutig in der Studie |
| `node` | Der Niederspannungsknoten, an den sie angeschlossen wird |
| `kw` | Ihre Leistung in kW, über 0 und höchstens 10 000: bezogen, oder in der Spitze eingespeist. Optional: Ohne sie sagt die Antwort, wie viel passt |
| `kind` | `load` zieht ihre Leistung zu jeder Zeit, die strengste Lesart einer Anschlussleistung; `solar` speist am klaren Tag ein wie die Anlagen der Netzdatei |
| `year` | Das Jahr, ab dem sie angeschlossen ist, eines der betrachteten Jahre |

Höchstens acht Anfragen. Jede wird allein beantwortet, in ihrem Jahr, an den ersten 500 Zukünften. Sie **passt**,
wenn die Straße mit ihr in höchstens so vielen davon eine Grenze reißt, wie `accept` zulässt. Wo die Straße schon
ohne sie zu oft reißt, passt keine Last; eine Solaranlage passt, wenn sie keine Grenze weiter reißen lässt, und wird
so nicht für die niedrige Spannung eines Winterabends abgelehnt. Eine [beschlossene](#the-decision) Maßnahme, die
dann in Betrieb ist, zählt mit.

Passt sie nicht, nennt die Antwort

- das Meiste, was passt, in Schritten von 0,5 kW,
- die Maßnahmen der Studie, mit denen sie passt, ab welchem Jahr und was sie kosten,
- wie viele Stunden der sechs betrachteten Tage sie bei voller Leistung hinzufügt, in denen eine Grenze reißt, in
  der mittleren und in der schlimmsten von 20 Zukünften. So viel würde ein flexibler Netzanschluss begrenzen, den ein
  Netzbetreiber vor einer Ablehnung anbieten muss (§ 17 Abs. 2 S. 2 und Abs. 2b EnWG, BGBl. 2026 I Nr. 425, ab
  1. Januar 2027).

Lass `kw` weg, um zu fragen, wie viel passt. Anfragen ändern das Urteil der Straße nicht und werden nicht mit `like`
übernommen. [Wie sie beurteilt werden](@/docs/model.de.md#a-connection-request)

### Die Entscheidung {#the-decision}

| Feld | Bedeutung |
|---|---|
| `fix` | Der Name einer der Maßnahmen |
| `year` | Das Jahr, ab dem sie in Betrieb ist, 2000 bis 2100 |
| `reason` | Warum diese, höchstens 300 Zeichen |
| `by` | Wer entschieden hat, eine Person oder ein Team, höchstens 60 Zeichen |
| `date` | Der Monat der Entscheidung |

Alle fünf sind nötig. Die Entscheidung steht in jedem Bericht. Er sagt es, wenn die Straße vor diesem Jahr reißt,
wenn sie auch dann nicht bis zum letzten Jahr hält, wenn die Maßnahme nur eine Brücke ist oder wenn sie in dieser
Straße nichts bewirkt. Die Entscheidung gehört zu einer Straße und wird nicht mit `like` übernommen.

§ 14d Abs. 4 EnWG verlangt von Netzbetreibern den Stand jeder Maßnahme: ob eine Investition beschlossen wurde, wann,
und wann sie umgesetzt wird. Dafür werden `year`, `date` und `reason` festgehalten.

## Was abgelehnt wird {#what-is-refused}

Alle Probleme werden auf einmal aufgeführt, jedes mit seinem Feld und dem, was richtig wäre. Ein unbekanntes Feld
ist ein Fehler, damit ein Tippfehler nie zu einer stillen Vorgabe wird. Das Programm endet dann mit Code 2.
