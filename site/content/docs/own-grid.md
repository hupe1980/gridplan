+++
title = "Your own grid"
description = "Export a grid from pandapower or SimBench, let gridplan write its study, and check that it was read as you meant it."
weight = 2
[extra]
group = "Use"
+++

## 1. Export the grid

gridplan reads three formats as they are:

- a file that pandapower writes with `pandapower.to_json`,
- a folder of [SimBench's](https://simbench.de/en/) tables (`Node.csv`, `Line.csv` and the others), and
- [gridflow's JSON format](https://hupe1980.github.io/gridflow/).

pandapower converts from PowerFactory, CIM (CGMES), OpenDSS and others, so most grids reach one of
them. What a format can say that gridplan cannot represent, such as a switch with an impedance or a
second tap changer, is refused with its table, row and field. Nothing is left out unsaid.

The lengths of the lines come along. With them a report draws the voltage over metres and says how long a
second cable is. Take the low-voltage grid behind
one substation, with the transformer, and give every connection a load. Its power does not matter for
homes.

## 2. Let gridplan write the study

```console
$ gridplan new street.json
Fill in street.toml, then run:
  gridplan check street.toml
```

For a folder of SimBench's tables, `gridplan new street` writes `street.toml` beside the folder.

Where an export leaves a value open, the import fills it in and every answer says so, one hint for
each kind: the vector group of a SimBench transformer (Dyn5, as German distribution transformers
are wound), the short-circuit power of the grid upstream, and zero-sequence values. Unbalanced
voltages depend on them; if you know better, put the value in the export.

`street.toml` contains what the grid tells. What only you can know is empty, and the study is refused
until it is filled in: the share of futures you accept, and for each device its growth and a source.

## 3. Say what the grid file does not

**Zero-sequence values.** Most exports have none. One-phase loads need them, because their current
returns through the neutral. State how large the neutral is:

```toml
[cable]
neutral = 1.0   # relative to a phase: 1.0 for NAYY 4x150, 0.5 for half of it
source = "cable register"
date = "2026-12"
```

Values in the grid file are kept. [What follows from the neutral](@/docs/background.md#phases-and-the-neutral)

**Loads that are no single home.** Every load is one home unless you say otherwise:

```toml
[homes]
count = { 2124 = 6 }   # six flats behind load 2124
fixed = [2130]         # a shop: keeps the power of the grid file at all times
```

**What is there today.** Generators in low voltage are read as solar systems. List the heat pumps and
chargers you know from registrations by the id of their load. They are in every future and count
towards the share you state:

```toml
[homes.known]
heat_pump = [2101, 2117]
car = [2104]
```

## 4. Check it

```console
$ gridplan check street.toml
```

This says how many homes, feeders and devices were read, and names figures that are possible but odd:

| Named | Often the cause |
|---|---|
| A cable of more than 0.5 ohm | milliohm, or ohm per km |
| Far more reactance than resistance | r and x swapped |
| Zero-sequence resistance hardly above the positive one | a default of the export |
| A rating below 30 A or above 1,000 A | kA read as A |
| An unusual transformer size or short-circuit voltage | percent read as a share |
| 95 % or less, or 107 % or more, without any load | source voltage, ratio or tap |
| A load of three times the usual power counted as one home | a block of flats, a farm, a shop |
| Nearly all one-phase homes on one phase | a default of the export |
| More known devices than the study states | growth too low |

Nothing is corrected for you, and an answer from such a grid repeats the hint.

## 5. Write the report

```console
$ gridplan report street.toml
```

Next: [the streets after the first](@/docs/area.md) take one command.

## Limits

At most 1,000 homes, 5,000 grid elements, 12 years, 8 fixes and 64 MiB per file.
