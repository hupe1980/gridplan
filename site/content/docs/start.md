+++
title = "Get started"
description = "Install gridplan, answer an invented street with the demonstration, and change a growth figure. It takes a few minutes."
weight = 1
[extra]
search = "Install gridplan and answer a first street"
group = "Use"
+++

## Install

With Homebrew, on macOS with Apple silicon or on Linux:

```console
$ brew install hupe1980/tap/gridplan
```

Anywhere else, Windows included, from [crates.io](https://crates.io/crates/gridplan) with Rust 1.88 or later:

```console
$ cargo install gridplan --locked
```

Either way you get one program, `gridplan`, that needs nothing else at run time. Binaries for each release are
also on [GitHub](https://github.com/hupe1980/gridplan/releases).

## Run the demonstration

```console
$ gridplan demo
Holds until 2030.
In 2035 a limit breaks in 3 of 10 futures, in 2045 in 9 of 10 futures.
In 2035 a limit breaks in 151 of 500 futures; 10 % are accepted.
First: too low voltage at node 124, on a cold day around 18:20, in 145 futures.
…
Cheapest that holds until 2045: Kabel und Trafo. To be in service from 2035, start by 2033-01.
```

The demonstration writes an invented street, Musterstraße, to the folder `musterstrasse` and answers it:

| File | What it is |
|---|---|
| `street.json` | The grid: 50 connections, 55 homes, one transformer of 250 kVA |
| `study.toml` | What is assumed, with sources, and four fixes |
| `study.html` | The report. Open it in a browser; it needs no connection |

The answer reads: the street holds until 2030. In 2035 more than the accepted 10 % of futures break a limit,
first the voltage at the end of a feeder on a winter evening. Of the four fixes, a second cable together with a
transformer of 400 kVA is the cheapest that holds until 2045. [The study file](@/docs/study.md) explains every line
of `study.toml`.

## Change a figure

Open `study.toml`. Under `[growth.car]` it says `share = { 2026 = 0.10, 2030 = 0.35, 2045 = 0.90 }`: the share of
homes with an electric car in each year. Lower the figure for 2045 and write the report again:

```console
$ gridplan report musterstrasse/study.toml
```

The sliders in the report do the same without touching the file.

Next: [bring your own grid](@/docs/own-grid.md).
