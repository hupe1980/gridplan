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
In 2035 a limit breaks in 3 of 10 futures, in 2045 in 9 of 10 futures.
In 2035 a limit breaks in 151 of 500 futures; 10 % are accepted.
First: too low voltage at node 124, on a cold day around 18:20, in 145 futures.
…
Cheapest that holds until 2045: Kabel und Trafo. To be in service from 2035, start by 2033-01.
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

**Experimental.** Every number can be repeated with the command that made it, but no answer has been compared with
the measured voltage of a real street, and nobody has yet decided a street with it.

- It plans only: it switches nothing and monitors nothing.
- It covers low voltage and judges each street alone. Medium voltage is an input.
- Household, heat pump and charging peaks agree with measurements and a published study within 20 %.
- A report contains the grid, unless it is written with `--result-only`.

[What it assumes](site/content/docs/model.md#what-it-assumes) and [what was checked and what
not](site/content/docs/checks.md) are listed in full.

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
