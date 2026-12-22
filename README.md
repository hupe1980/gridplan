# gridplan

**Until which year does a street's low-voltage grid hold as heat pumps, electric cars and solar arrive? What breaks first, and which fix is the cheapest that lasts?**

[![crates.io](https://img.shields.io/crates/v/gridplan.svg)](https://crates.io/crates/gridplan)
[![docs.rs](https://img.shields.io/docsrs/gridplan-core)](https://docs.rs/gridplan-core)
[![CI](https://github.com/hupe1980/gridplan/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/gridplan/actions/workflows/ci.yml)
![MSRV 1.88](https://img.shields.io/badge/rust-1.88%2B-blue)
[![License](https://img.shields.io/crates/l/gridplan.svg)](#license)

<a href="site/static/shots/report-light.webp"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/shots/report-dark.webp"><img src="site/static/shots/report-light.webp" alt="The report of an invented street: the answer in one sentence, sliders for the share of homes with a heat pump, a car and solar, and four fixes over five years in which every dot is one possible future"></picture></a>

Nobody knows which home gets which device, and when. gridplan draws hundreds of possible futures of a street,
calculates each one with three-phase, unbalanced power flows
([gridflow](https://github.com/hupe1980/gridflow)), and counts those in which a limit breaks. It stops when the
answer is settled, and says so when it stays close. It is made for planners at distribution system operators,
municipal utilities and engineering consultancies.

| One future | Many streets | Together in the browser |
|---|---|---|
| <a href="site/static/shots/future-light.webp"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/shots/future-dark.webp"><img src="site/static/shots/future-light.webp" alt="One future in words, and the voltage along the street at its worst moment"></picture></a> | <a href="site/static/shots/area-light.webp"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/shots/area-dark.webp"><img src="site/static/shots/area-light.webp" alt="Twelve streets in the order in which they break, with costs by year"></picture></a> | <a href="site/static/shots/desk-light.webp"><picture><source media="(prefers-color-scheme: dark)" srcset="site/static/shots/desk-dark.webp"><img src="site/static/shots/desk-light.webp" alt="The start page of gridpland: how many streets hold in which year, and what has to be built by period"></picture></a> |
| Where the voltage falls, and at what time | Which street first, and what has to be built by when | Your district, one street or many, decided with a reason |

Select a picture to enlarge it. The report and the desk are in German, the command line in English, and the
documentation in [English](https://hupe1980.github.io/gridplan/docs/) and [German](https://hupe1980.github.io/gridplan/de/docs/).

## Try it

```console
$ brew install hupe1980/tap/gridplan    # macOS on Apple silicon, Linux
$ cargo install gridplan --locked       # anywhere with Rust 1.88 or later
$ gridplan demo
Holds until 2030.
In 2035 a limit breaks in 151 of 500 futures; 10 % are accepted.
First: too low voltage at node 124, on a cold day around 18:20, in 145 futures.
…
Cheapest that holds until 2045: Kabel und Trafo.
```

Open `musterstrasse/study.html` and move a slider: the page calculates again, without a network. For a service
that watches a folder and shows it to a team, from a clone of this repository:

```console
$ cargo install --path services/gridpland --locked
$ gridpland musterstrasse
```

## Read on

The [documentation](https://hupe1980.github.io/gridplan/) ([auf Deutsch](https://hupe1980.github.io/gridplan/de/)) is also in
[site/content/docs](site/content/docs):

- [Get started](site/content/docs/start.md), then [your own grid](site/content/docs/own-grid.md) from pandapower or SimBench
- [Many streets](site/content/docs/area.md): write assumptions and fixes once, answer a folder of grids
- [The service](site/content/docs/service.md): desk, REST, events, and tools for assistants
- [How it calculates](site/content/docs/model.md) and [how it was checked](site/content/docs/checks.md)

## Status

**Experimental.** It answers, and every number can be repeated with the command that made it, but nobody has
yet decided a street with it. [How it was checked](site/content/docs/checks.md) lists what is shown and what not.

- It plans only: it switches nothing and monitors nothing.
- Household, heat pump and charging peaks were compared with measurements and a published study. No answer has
  been compared with the measured voltage of a real street.
- A limit breaks if one 10-minute moment breaks it: the voltage band, or the loading the study allows, 100 % of
  the rating unless stated. How long it stays broken, and whether EN 50160's weekly test
  still holds, is calculated at every step for 20 of the futures that break; the answer says how sure 20 can be.
- Grids are read three-wire unless the study states how homes are earthed. Then the street is built four-wire
  (TN-C-S): voltages are judged against a neutral that rises under one-phase loads, and the answer says how far
  it rises. The earthing resistance is yours to state; no answer has been compared with a measured neutral.
- Solar systems feed in all they make unless the study caps new ones, such as by § 9 EEG 2027's cap for rooftop systems
  (for as many years as the study states: below 20 kW it ends with the smart meter's control test),
  and draw no reactive power unless the study states Q(U) or cos φ(P) of VDE-AR-N 4105:2026 for new ones.
  The 3 % peak shaving of § 11(2) EnWG is not modelled.
- Turning house connections onto other phases is judged as if the operator knew every home's devices: an upper
  bound for a one-time turn. Phases switched while running are not modelled.
- A connection request is answered on the street as it is in its year, against the same futures without it: a
  load draws its full power at every step, so a controlled one fits more than the answer says.
- Each street is judged alone. Medium voltage enters as the voltage you state for cold days and the clear day,
  or else as the grid file's source voltage at every moment, which the answer names.
- Elements are named as the export names them (pandapower, SimBench), so a finding can be found again in a GIS.
- A report contains the grid and those names, unless it is written with `--result-only`.

## In this repository

| Folder | What it is |
|---|---|
| [crates/gridplan-core](crates/gridplan-core) | The calculation: no files, no clock, builds for WebAssembly |
| [crates/gridplan](crates/gridplan) | The command line and the pages it writes |
| [crates/gridplan-events](crates/gridplan-events) | What an event says when an answer changes |
| [crates/gridplan-service](crates/gridplan-service) | What a service needs: access, probes, events, a clean stop |
| [services/gridpland](services/gridpland) | The reference service |
| [web](web) | The desk of the service, and the browser tests |
| [site](site) | The documentation, in English and German |
| [packaging](packaging) | The Homebrew formula of a release |
| [tools](tools) | The calculation as a browser module, and the comparisons with public data |

`just doctor` names missing tools, and `just ci` runs everything the CI checks.

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
