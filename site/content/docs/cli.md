+++
title = "Command line"
description = "Every command, the JSON outcome, the exit codes, and how to use the calculation from Rust."
weight = 7
[extra]
search = "Command line, JSON outcome and Rust library"
group = "Use"
+++

| Command | What it does |
|---|---|
| `gridplan demo [FOLDER]` | Writes an invented street to `musterstrasse` or FOLDER, answers it and writes its report |
| `gridplan new GRID` | Writes a study beside a grid: a file of pandapower or gridflow, or a folder of SimBench's tables. What only you know stays open |
| `gridplan new GRID… --like STUDY` | Writes a study for each grid that follows STUDY, which lies beside the grids |
| `gridplan check STUDY` | Says what was read and what looks odd |
| `gridplan run STUDY` | Answers on the terminal; `--json` prints the whole outcome |
| `gridplan report STUDY [PAGE]` | Answers and writes the report, by default beside the study; `--result-only` without the grid |
| `gridplan area FOLDER` | Answers every study in a folder, anew only those that changed, and writes `area.html` and `area.csv`; `--reports` also writes every report |
| `gridplan future STUDY NUMBER` | Opens one future: its devices, its worst moments, and every step calculated: how long each limit stays broken and EN 50160's weekly test. `--year` for one year |

`--threads N` limits the cores `run`, `report` and `area` use; without it, all. It does not change the answer.
`gridplan help COMMAND` lists every option.

## Check a future with another program

```console
$ gridplan future study.toml 7 --year 2035 --export evening.json
```

This writes the grid with the loads of the moment of the lowest voltage in future 7, in gridflow's format.
`--export` needs `--year`. `--fix "NAME"` takes the grid with that fix of the study.

## The JSON outcome

`gridplan run study.toml --json` prints one object:

| Field | Holds |
|---|---|
| `verdict` | `until`, `settled`, `first_break`, and for each year the futures drawn and broken, the 95 % range of the broken share, and whether it holds; `said` puts the shares in one sentence |
| `fixes`, `cheapest`, `longest` | The same for every fix, what it builds and costs, which figure is missing for that (`missing`, with its `entry`), how many `months` before service work has to begin, or why it does nothing here (`left_out`); the name of the cheapest that lasts, and where none lasts, of the one with a cost that holds longest |
| `offers` | The answer to every [connection request](@/docs/study.md#connection-requests): whether it fits, the most that does, broken futures without and with it, the fixes with which it fits, the minutes a flexible connection would limit, and the answer in words, `said` |
| `shares` | Until when the street holds at 5, 10 and 20 % accepted futures, without the share the study accepts, and whether that is settled |
| `lasting` | For the first year that does not hold: the year, the futures calculated at every step (at most 20), the longest time a limit stays broken in the middle one and at most, in minutes, how many pass EN 50160's weekly test, and the share of all broken futures that would pass it, at 95 %. `null` if every year holds |
| `peaks`, `fixed` | The [highest ten minutes](@/docs/model.md#peaks-and-simultaneity) of households, heat pumps, cars and all together by year, with their number and simultaneity; loads and generators that never change, in kW |
| `findings` | Every future in every year: devices, lowest and highest voltage, highest loading, broken limits |
| `study`, `assumptions`, `versions` | What the answer rests on |
| `homes`, `roofs`, `transformers`, `names` | Homes in the street, solar systems of the grid, the transformers' ids, the export's names by id |
| `hints`, `filled`, `not_judged` | What looked odd, lines whose zero-sequence impedance was filled in, lines without a rating |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Answered, whatever the answer |
| 1 | A file could not be read or written, or the command could not finish, such as `area` when no study was answered |
| 2 | The input is refused; every problem is listed with its file, line and field, such as `study.toml, line 7, accept: give a number, not text "ten"` |

## From Rust

The calculation is the crate `gridplan-core`. It opens no file, reads no clock and builds for WebAssembly.
`Street::new` reads gridflow's JSON; `import::grid` and `import::simbench` convert pandapower's file and
SimBench's tables to it.

```rust
let study = gridplan_core::Study::from_toml(&study_text)?;
let street = gridplan_core::Street::new(&grid_text, &study)?;
let outcome = gridplan_core::run(&street, &study, &Default::default())?;
println!("{}", gridplan_core::text::answer(&outcome));
```
