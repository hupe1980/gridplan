+++
title = "gridpland, the service"
description = "Keep a folder of streets answered, work through it in the browser, and let programs and assistants read the answers."
weight = 6
[extra]
group = "Use"
+++

The command line answers when you ask. `gridpland` is for a team: it watches a folder, answers a street as
soon as its study or grid changes, and shows all streets in the browser. It is a reference service: small,
built on the same library, and with the same answers.

{{ <shot name="desk" loading="eager" alt="The start page of gridpland with twelve invented streets: a search, a headline that says how many hold, the years with a dot for every street, and what has to be built by period." caption="The desk, in German: how many streets hold, and what has to be built by when. The list of streets follows below." /> }}

## Start it

`gridpland` is not on crates.io; install it from a clone of the repository:

```console
$ cargo install --path services/gridpland --locked
$ gridplan demo
$ gridpland musterstrasse
The desk is at http://127.0.0.1:8090
```

The folder is the only place where anything is kept. There is no database: copy the folder and you have
copied everything. You can go on editing files with any editor, or keep them in version control. The service
writes the same `area.html`, `area.csv` and reports as `gridplan area --reports`, about 1 MB per street, and
knows the answers again after a restart.

## Work through the streets

- **Search first** if only a part is yours. Name the files by district, such as `Nord 4711 Kirchweg.toml`,
  and a search for `Nord` narrows the whole page: the headline, the years, what has to be built, and the list.
- **Select a year** to see the streets that break for the first time then, or a **period** in *Was muss gebaut
  werden?* to see where something is built then.
- **Select a state:** still to decide, decided, without a known solution, or holding to the end. It combines with the
  search and the period, and the number on each button says how many streets it gives.
- **Open a street** and go on to the next one of the same selection. The way back leads to where you were.
- **Send the address** to a colleague: it contains the selection.
- **Take it along:** the link above the list gives exactly the selected streets as a file for your spreadsheet.

## Decide

*Beschließen* beside a fix asks for the year it is in service, the reason, and who decided. While you choose, the page says what the fix does not achieve. The decision goes into the study file as
[`[decision]`](@/docs/study.md#the-decision); nothing else in the file changes and nothing is calculated again. You
can change it or take it back. *Nächste Straße* then leads to the next one that is still open.

**Many at once:** mark streets in the list and select *Gemeinsam beschließen*. Each gets its own cheapest lasting
fix, with one reason for all. Once a whole page is marked, *Auch alle anderen Seiten markieren* takes the rest of the
selection, and the form says how many streets that are and what they cost together. Without a year, each is in service by the year in which it would first break. A street
that somebody else has changed or decided in the meantime is left as it is and named. *Anhalten* stops after the street
that is being saved; the others stay marked.

## Add grids

Put new grid files into the folder. The desk names those without a study and writes one for each, which
[follows](@/docs/area.md) the street you select. It never replaces a file.

## Change an assumption

{{ <shot name="street" alt="A street in the desk. The headline says until when it holds and what the cheapest lasting fix costs. Below it every fix with the share of broken futures by year, and a form with the shares of homes, their source and date." caption="One street: the answer, the fixes, and the assumptions as a form." /> }}

Change a share, its source or the accepted share and select *Speichern und neu rechnen*. Only those figures
change in the file; comments and everything else stay. The whole study is there as text too. A study with a
mistake is not saved. If someone else changed the file in the meantime, your text stays in the page and nothing
is overwritten.

If other streets [follow this one](@/docs/area.md), the page says how many will be calculated again. With
`--read-only` nobody can change a study here.

## Read it from a program

| Address | Gives |
|---|---|
| `GET /api/v1/area` | The totals, and the streets in their order: 100 unless `limit` says more, up to 1,000 |
| `GET /api/v1/area.csv` | The same selection as a table, without a limit |
| `GET /api/v1/streets/{file}` | One street: its answer, its study, and the ones before and after it |
| `GET /api/v1/streets/{file}/report` | Its report |
| `PUT /api/v1/streets/{file}/study` | Saves a study; `If-Match` carries the `etag` you read |
| `POST /api/v1/studies` | Writes a study for every grid without one; `{"like": "Kirchweg.toml"}` names the one to follow |
| `GET /api/v1/events` | What changed, see below |
| `GET /openapi.json` | The description of all of these |

`find` narrows the totals and the list; `year`, `build`, `unsolved` and `decided` narrow the list and combine with
it; `from` turns the page. `year=0` gives the streets that hold to
the end, `decided=false` those that break without a decision, and `build=2035` those with something to build in the
period that ends in 2035.

### Events

Each time an answer differs from the last one, the service writes a
[CloudEvent](https://cloudevents.io). It calls nobody; a program fetches them:

```console
$ curl 'http://127.0.0.1:8090/api/v1/events?cursor=0'
{"items":[{"type":"de.gridplan.street.answered","subject":"study.toml", …}],"next_cursor":"858"}
```

Keep `next_cursor` and ask again with it: you get what came after. A street that has no answer any more is
reported as `de.gridplan.street.withdrawn`. An event says which fix was decided and for when, not who
decided or why. No event contains a grid. The crate `gridplan-events` has the types
and the [schemas](https://hupe1980.github.io/gridplan/schemas/events/v1/de.gridplan.street.answered.json).

## Read it from an assistant

`/mcp` speaks the Model Context Protocol over HTTP with two tools, `list_streets` and `get_street`. Both only
read. With them an assistant can explain why a street comes before another, from the same figures you see. It
cannot change a study.

## Let others reach it

By default only your own machine reaches the service. To share it, put it behind a proxy that provides
HTTPS, and give it a token and the address people open:

```console
$ export GRIDPLAN_TOKEN="$(openssl rand -hex 32)"
$ gridpland grids --origin https://plan.example
```

`GRIDPLAN_TOKEN_FILE` names a file with the token instead. A program sends it as `Authorization: Bearer …`. A
browser asks for a password: enter the token there, with any name. Everyone with the token may do everything; if
you need persons and roles, let the proxy ask for them. The service refuses to listen beyond your machine without
both settings.

## Run it

`--ops 127.0.0.1:9464` answers `/livez`, `/readyz` and `/metrics` (Prometheus) on an address of its own, which
needs no token and should not be public. Metrics count streets, those waiting and those refused.

The service answers one street at a time with all cores and starts with what somebody just changed. Start one
service per folder.

## Build your own

`gridplan-service` has the parts around the calculation: access, probes, the event feed, a clean stop. Its
example `own_service` is a whole service in under 100 lines, and `gridplan-core` does the calculating.
