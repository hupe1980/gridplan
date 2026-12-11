+++
title = "Get started"
description = "Install gridplan, answer an invented street and change a figure. It takes a few minutes."
weight = 1
[extra]
group = "Use"
+++

## Install

With Homebrew, on macOS with Apple silicon or on Linux:

```console
$ brew install hupe1980/tap/gridplan
```

Anywhere else, from [crates.io](https://crates.io/crates/gridplan) with Rust 1.88 or later:

```console
$ cargo install gridplan --locked
```

Either way it is one program, `gridplan`, that needs nothing else at run time. Binaries for each release are
also on [GitHub](https://github.com/hupe1980/gridplan/releases).

## Run the demonstration

```console
$ gridplan demo
Holds until 2030.
In 2035 a limit breaks in 151 of 500 futures; 10 % are accepted.
First: too low voltage at node 124, on a cold day around 18:20, in 145 futures.
…
Cheapest that holds until 2045: Kabel und Trafo.
```

The folder `musterstrasse` now holds three files:

| File | What it is |
|---|---|
| `street.json` | The grid: 50 connections, 55 homes, one transformer of 250 kVA |
| `study.toml` | What is assumed, with sources, and four fixes |
| `study.html` | The report. Open it in a browser |

## Change a figure

Open `study.toml`, set `share = { 2026 = 0.10, 2030 = 0.35, 2045 = 0.90 }` of the cars to a lower
figure for 2045, and write the report again:

```console
$ gridplan report musterstrasse/study.toml
```

The sliders in the report do the same without touching the file.

Next: [bring your own grid](@/docs/own-grid.md).
