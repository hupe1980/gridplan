+++
title = "gridpland, der Dienst"
description = "Einen Ordner voller Straßen beantwortet halten, ihn im Browser abarbeiten und Programme und Assistenten die Antworten lesen lassen."
weight = 6
[extra]
search = "Netzplanung im Team: Dienst mit REST und MCP"
group = "Use"
+++

Die Kommandozeile antwortet, wenn du fragst. `gridpland` ist für ein Team: Er beobachtet einen Ordner,
beantwortet eine Straße, sobald sich ihre Studie oder ihr Netz ändert, und zeigt alle Straßen im Browser. Er ist
ein Referenzdienst: klein, auf derselben Bibliothek gebaut und mit denselben Antworten.

{{ <shot lang="de" name="desk" loading="eager" alt="Der Überblick von gridpland mit zwölf erfundenen Straßen: eine Leiste mit Überblick, Straßen, Zu klären, Annahmen und einer Suche, eine Überschrift, die sagt, wie viele halten, die Jahre mit einem Punkt für jede Straße und was je Zeitraum gebaut werden muss." caption="Der Arbeitsplatz: Der Überblick sagt, wie viele Straßen halten und was bis wann gebaut werden muss." /> }}

## Starten {#start-it}

`gridpland` steht nicht auf crates.io; installiere ihn aus einem Klon des Repositorys:

```console
$ cargo install --path services/gridpland --locked
$ gridplan demo
$ gridpland musterstrasse
The desk is at http://127.0.0.1:8090
```

Der Ordner ist der einzige Ort, an dem etwas aufbewahrt wird. Es gibt keine Datenbank: Kopierst du den Ordner,
hast du alles kopiert. Du kannst die Dateien weiter mit jedem Editor bearbeiten oder in einer Versionsverwaltung
führen. Der Dienst schreibt dieselben `area.html`, `area.csv` und Berichte wie `gridplan area --reports`, etwa
1 MB je Straße, und kennt die Antworten nach einem Neustart wieder.

## Die Straßen abarbeiten {#work-through-the-streets}

Die Leiste oben hat vier Bereiche und die Suche:

- **Überblick** (`/`): wie viele Straßen in welchem Jahr halten, welche zuerst reißt, was je Zeitraum gebaut
  werden muss und wann die Arbeit beginnen muss.
- **Straßen** (`/streets`): die Liste zum Abarbeiten, die dringendste zuerst, mit der Zahl ihrer Straßen.
- **Zu klären** (`/open`): was ein Mensch klären muss, bevor ein Netz zählt: Netze ohne Studie und Studien ohne
  Antwort, jede mit ihrem Grund. Seine Zahl ist hervorgehoben, solange dort etwas wartet. Darunter steht jede
  [Angabe, die fehlt](@/docs/area.de.md#what-is-missing), mit einem Link zu ihren Straßen.
- **Annahmen** (`/assumptions`): worauf die meisten Antworten beruhen, jede Zahl mit Quelle und Stand; die
  Studien, denen andere folgen und deren Änderung alle erreicht; und die Straßen, die etwas anderes annehmen.

Dann:

- **Zuerst suchen**, wenn nur ein Teil dir gehört. Benenne die Dateien nach Bezirk, etwa
  `Nord 4711 Kirchweg.toml`, und eine Suche nach `Nord` grenzt Überblick und Liste ein: die Überschrift, die
  Jahre, was gebaut werden muss, und die Straßen. Sie bleibt, während du zwischen ihnen wechselst.
- **Wähl ein Jahr** im Überblick, um die Straßen zu sehen, die dann zum ersten Mal reißen, oder einen
  **Zeitraum** in *Was muss gebaut werden?*, um zu sehen, wo dann gebaut wird, oder das Jahr eines **Beginns**
  in *Wann muss es losgehen?*. Jedes öffnet die Liste.
- **Wähl einen Stand:** noch zu entscheiden, beschlossen, Beschluss reicht nicht, ohne bekannte Lösung oder bis
  zum Ende haltend. Er lässt sich mit der Suche und dem Jahr, Zeitraum oder Beginn kombinieren, und die Zahl auf
  jeder Schaltfläche sagt, wie viele Straßen er ergibt.
- **Öffne eine Straße** und geh weiter zur nächsten derselben Auswahl. Der Weg zurück führt dahin, wo du warst.
- **Schick die Adresse** an eine Kollegin oder einen Kollegen: Sie enthält die Auswahl.
- **Nimm sie mit:** Der Link über der Liste gibt genau die ausgewählten Straßen als Datei für deine
  Tabellenkalkulation.

## Beschließen {#decide}

*Beschließen* neben einer Maßnahme oder *Maßnahme beschließen* unter der Tabelle öffnet ein Formular: die
Maßnahme, das Jahr, ab dem sie in Betrieb ist, warum, und wer entschieden hat. Während du wählst, sagt die
Seite, bis wann die Arbeit beginnen müsste und was die Maßnahme nicht erreicht. Der Beschluss kommt als
[`[decision]`](@/docs/study.de.md#the-decision) in die Studiendatei; sonst ändert sich nichts in der Datei. Neu
gerechnet wird nur eine Straße mit Anschlussanfragen, denn die beschlossene Maßnahme zählt für sie. Du kannst
ihn ändern oder zurücknehmen. *Nächste Straße* führt dann zur nächsten in der Liste.

**Viele auf einmal:** Markiere Straßen in der Liste und wähl *Gemeinsam beschließen*. Jede bekommt ihre eigene
günstigste Maßnahme, die hält, mit einem Grund für alle. Ist eine ganze Seite markiert, nimmt *Auch alle anderen
Seiten markieren* den Rest der Auswahl dazu, und das Formular sagt, wie viele Straßen das sind und was sie
zusammen kosten. Ohne Jahr ist jede ab dem Jahr in Betrieb, in dem sie sonst zum ersten Mal reißen würde,
frühestens ab diesem. Eine Straße, die inzwischen jemand anderes geändert oder beschlossen hat oder deren
günstigste Maßnahme inzwischen eine andere ist, bleibt, wie sie ist, und wird genannt. *Anhalten* hört nach der
Straße auf, die gerade gespeichert wird; die übrigen bleiben markiert.

## Eine Anschlussanfrage beantworten {#answer-a-connection-request}

*Anfrage prüfen* bei einer Straße fragt nach einem Namen, dem Knoten, was angeschlossen werden soll, seiner Leistung
und dem Jahr. Lass die Leistung leer, um zu fragen, wie viel passt. Die Anfrage kommt als
[`[[request]]`](@/docs/study.de.md#connection-requests) in die Studiendatei, die Straße wird neu gerechnet, und die
Antwort steht daneben: ob sie passt, wie viel passt, mit welcher Maßnahme, und was ein flexibler Netzanschluss
begrenzen würde. *Entfernen* nimmt sie wieder aus der Datei. In den Namen gehört nichts über eine Person.

## Netze hinzufügen {#add-grids}

Leg neue Netzdateien in den Ordner. *Zu klären* nennt die ohne Studie und schreibt für jede eine, die der
gewählten Studie [folgt](@/docs/area.de.md). Dabei wird nie eine Datei ersetzt.

## Eine Annahme ändern {#change-an-assumption}

{{ <shot lang="de" name="street" alt="Eine Straße im Arbeitsplatz. Die Überschrift sagt, bis wann sie hält und was die günstigste Maßnahme, die hält, kostet. Darunter jede Maßnahme mit dem Anteil gerissener Zukünfte je Jahr und ein Formular mit den Anteilen der Haushalte, ihrer Quelle und ihrem Stand." caption="Eine Straße: die Antwort, die Maßnahmen und die Annahmen als Formular." /> }}

Ändere einen Anteil, seine Quelle und seinen Stand oder den zugelassenen Anteil und wähl *Speichern und neu
rechnen*. Nur diese Zahlen ändern sich in der Datei; Kommentare und alles andere bleiben. Die ganze Studie steht
auch als Text da. Eine Studie mit einem Fehler wird nicht gespeichert; die Felder, die er nennt, sind markiert.
Wer die Seite mit ungespeicherten Änderungen verlässt, wird erst gefragt. Hat jemand anderes die Datei
inzwischen geändert oder ist sie für einen Moment weg, bleibt dein Text in der Seite stehen, und nichts wird
überschrieben. Um eine Zahl
auszuprobieren, ohne sie zu speichern, öffne den Bericht und nimm seine Regler.

[Folgen andere Straßen dieser](@/docs/area.de.md), sagt die Seite, wie viele neu gerechnet werden. Eine Straße,
die einer anderen folgt, zeigt die übernommenen Zahlen und verweist auf die Studie, in der sie geändert werden.
Mit `--read-only` kann hier niemand eine Studie ändern.

## Aus einem Programm lesen {#read-it-from-a-program}

| Adresse | Gibt |
|---|---|
| `GET /api/v1/area` | Die Summen und die Straßen in ihrer Reihenfolge: 100, wenn `limit` nichts anderes sagt, bis zu 1.000 |
| `GET /api/v1/area.csv` | Dieselbe Auswahl als Tabelle, ohne Begrenzung |
| `GET /api/v1/streets/{file}` | Eine Straße: ihre Antwort, ihre Studie und die Straßen davor und danach |
| `GET /api/v1/streets/{file}/report` | Ihren Bericht |
| `PUT /api/v1/streets/{file}/study` | Speichert eine Studie; `If-Match` trägt das gelesene `etag` |
| `POST /api/v1/studies` | Schreibt eine Studie für jedes Netz ohne eine; `{"like": "Kirchweg.toml"}` nennt die, der sie folgen |
| `GET /api/v1/events` | Was sich geändert hat, siehe unten |
| `GET /openapi.json` | Die Beschreibung von alldem |

`find` grenzt Summen und Liste ein; `year`, `build`, `start`, `missing`, `unsolved`, `decided` und `short`
grenzen die Liste ein und lassen sich damit kombinieren; `from` blättert. `year=0` gibt die Straßen, die bis zum
Ende halten, `decided=false` die, die ohne Beschluss reißen, `short=true` die, deren Beschluss zu spät kommt, zu
früh endet, nur eine Brücke ist oder nichts bewirkt, und `build=2035` die, in denen im Zeitraum bis 2035 etwas
zu bauen ist oder die darin ohne bekannte Lösung reißen; `build=0` ist der Zeitraum nach dem letzten
untersuchten Jahr. `start=2031` gibt die Straßen, deren Arbeit 2031 beginnen muss, `start=0` die mit unbekanntem
Beginn und `missing=prices.cable_m` die, denen diese Angabe fehlt; die Antwort nennt die Einträge unter
`missing`. Eine Ablehnung ist ein Problem-Dokument nach RFC 9457. Die Tabelle enthält auch die abgelehnten
Studien, außer du grenzt sie mit etwas anderem als `find` ein.

### Ereignisse {#events}

Jedes Mal, wenn eine Antwort von der letzten abweicht, schreibt der Dienst ein
[CloudEvent](https://cloudevents.io). Er ruft niemanden an; ein Programm holt sie ab:

```console
$ curl 'http://127.0.0.1:8090/api/v1/events?cursor=0'
{"items":[{"type":"de.gridplan.street.answered","subject":"study.toml", …}],"next_cursor":"858"}
```

Behalte `next_cursor` und frag damit wieder: Du bekommst, was danach kam, höchstens `limit` Ereignisse, 100, wenn
du nichts anderes sagst. Eine Straße, die keine Antwort mehr hat, wird als `de.gridplan.street.withdrawn`
gemeldet. Ein Ereignis sagt, welche Maßnahme für wann beschlossen wurde, nicht, wer entschieden hat oder warum.
Kein Ereignis enthält ein Netz. Das Crate `gridplan-events` hat die Typen und die
[Schemas](https://hupe1980.github.io/gridplan/schemas/events/v1/de.gridplan.street.answered.json).

## Aus einem Assistenten lesen {#read-it-from-an-assistant}

`/mcp` spricht das Model Context Protocol über HTTP mit zwei Werkzeugen, `list_streets` und `get_street`. Beide
lesen nur. Damit kann ein Assistent erklären, warum eine Straße vor einer anderen kommt, aus denselben Zahlen,
die du siehst. Eine Studie ändern kann er nicht.

## Andere heranlassen {#let-others-reach-it}

Ohne Angabe hört der Dienst auf `127.0.0.1:8090`, und nur dein eigener Rechner erreicht ihn. Um ihn zu teilen,
stell ihn hinter einen Proxy, der HTTPS bereitstellt, und gib ihm ein Token und die Adresse, die die Leute
öffnen:

```console
$ export GRIDPLAN_TOKEN="$(openssl rand -hex 32)"
$ gridpland grids --origin https://plan.example
```

`GRIDPLAN_TOKEN_FILE` nennt stattdessen eine Datei mit dem Token. Ein Programm sendet es als
`Authorization: Bearer …`. Ein Browser fragt nach einem Passwort: Gib dort das Token ein, mit beliebigem Namen.
Wer das Token hat, darf alles; brauchst du Personen und Rollen, lass den Proxy danach fragen. Läuft der Proxy
auf einem anderen Rechner, nennt `--listen` eine Adresse, die er erreicht; ohne Token und `--origin` weigert
sich der Dienst, über deinen Rechner hinaus zu hören.

## Betreiben {#run-it}

`--ops 127.0.0.1:9464` beantwortet `/livez`, `/readyz` und `/metrics` (Prometheus) unter einer eigenen Adresse,
die kein Token braucht und nicht öffentlich sein sollte. Die Metriken zählen die Studien, die wartenden und die
abgelehnten.

Der Dienst beantwortet eine Straße nach der anderen mit allen Kernen oder so vielen Threads, wie `--threads`
sagt, und beginnt mit dem, was gerade jemand geändert hat. Starte einen Dienst je Ordner.

## Einen eigenen bauen {#build-your-own}

`gridplan-service` hat die Teile rund um die Rechnung: Zugang, Prüfpunkte, den Ereignis-Feed, Ablehnungen,
ein sauberes Beenden. Sein Beispiel `own_service` ist ein ganzer Dienst in unter 100 Zeilen, und
`gridplan-core` rechnet.
