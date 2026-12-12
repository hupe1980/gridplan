+++
title = "Command line"
description = "Every command, the JSON outcome, the exit codes, and how to use the calculation from Rust."
weight = 7
[extra]
group = "Use"
+++

| Command | What it does |
|---|---|
| `gridplan demo [FOLDER]` | Writes an invented street, answers it and writes its report |
| `gridplan new GRID` | Writes a study beside a grid: a file of pandapower or gridflow, or a folder of SimBench's tables. What only you know stays open |
| `gridplan new GRID… --like STUDY` | Writes a study for each grid that follows another one beside it |
| `gridplan check STUDY` | Says what was read and what looks odd |
| `gridplan run STUDY` | Answers on the terminal; `--json` prints the whole outcome |
| `gridplan report STUDY [PAGE]` | Answers and writes the report; `--result-only` without the grid |
| `gridplan area FOLDER` | Answers every study in a folder, those that changed anew; `--reports` also writes every report |
| `gridplan future STUDY NUMBER` | Opens one future: its devices, its worst moments |

`--threads N` limits the cores `run`, `report` and `area` use. It does not change the answer. `gridplan help
COMMAND` lists every option.

## Check a future with another program

```console
$ gridplan future study.toml 7 --year 2035 --export evening.json
```

This writes the grid with the loads of the moment of the lowest voltage in future 7, in gridflow's format.
`--fix "NAME"` takes the grid with that fix.

## The JSON outcome

`gridplan run study.toml --json` prints one object:

| Field | Holds |
|---|---|
| `verdict` | `until`, `settled`, `first_break`, and for each year the count and its 95 % range |
| `fixes`, `cheapest` | The same for every fix, what it builds and costs, which figure is missing for that, or why it does nothing here (`left_out`), and the name of the cheapest that lasts |
| `findings` | Every future in every year: devices, lowest and highest voltage, highest loading, broken limits |
| `study`, `assumptions`, `versions` | What the answer rests on |
| `hints`, `filled`, `roofs`, `not_judged` | What looked odd, what was filled in, solar systems of the grid, lines without a rating |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Answered, whatever the answer |
| 1 | A file could not be read or written |
| 2 | The input is refused; every problem is listed |

## From Rust

The calculation is the crate `gridplan-core`. It opens no file, reads no clock and builds for WebAssembly.

```rust
let study = gridplan_core::Study::from_toml(&study_text)?;
let street = gridplan_core::Street::new(&grid_text, &study)?;
let outcome = gridplan_core::run(&street, &study, &Default::default())?;
println!("{}", gridplan_core::text::answer(&outcome));
```
