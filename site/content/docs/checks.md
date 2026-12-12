+++
title = "How it was checked"
description = "Measured homes, a published charging study, SimBench grids, hand calculations and repeated seeds, and what has not been checked."
weight = 10
[extra]
group = "Understand"
+++

Each check names the command that repeats it. Those marked with a star run on every change.

## Homes

What breaks a limit is the peak of a group of homes, in total and on its worst phase. The table compares
the highest 30-minute mean within five working days, per home, as the median over many random groups. The
measurements are of 34 houses in Lower Saxony, 2018 to 2020 (WPuQ: Schlemminger et al.,
[Scientific Data 9:56](https://doi.org/10.1038/s41597-022-01156-1), 2022, CC BY 4.0).

| Homes | Peak | Measured, kW | gridplan, kW | Ratio |
|---|---|---|---|---|
| 1 | households, total | 2.25 | 2.52 | 1.12 |
| 1 | worst phase | 1.73 | 1.63 | 0.94 |
| 3 | households, total | 1.33 | 1.49 | 1.12 |
| 3 | worst phase | 0.89 | 1.00 | 1.12 |
| 10 | households, total | 0.89 | 0.99 | 1.11 |
| 10 | worst phase | 0.47 | 0.55 | 1.18 |
| 20 | households, total | 0.76 | 0.86 | 1.13 |
| 20 | worst phase | 0.36 | 0.42 | 1.17 |
| 30 | households, total | 0.74 | 0.80 | 1.09 |
| 30 | worst phase | 0.32 | 0.37 | 1.16 |
| 3 | heat pumps, total | 4.10 | 4.87 | 1.19 |
| 10 | heat pumps, total | 3.29 | 3.78 | 1.15 |
| 20 | heat pumps, total | 3.07 | 3.38 | 1.10 |
| 28 | heat pumps, total | 3.03 | 3.25 | 1.07 |

`just homes` downloads the data and prints the measured columns. The tests* in
`crates/gridplan-core/src/home.rs` hold the model to them: households from 10 % below to 20 % above, heat
pumps from 5 % below to 20 % above.

A single heat pump is drawn with a higher peak than the typical measured one (5.79 kW), because
every drawn one has a heating element that runs. All measured heat pumps use three phases; gridplan puts
every second small one on a single phase, so its worst phase is higher than the measured one.

## Cars

The peak that 20, 50 and 150 chargers of 11 kW exceed once a year lies within 15 % of the 77, 143 and
286 kW in the study of VDE FNN and BDEW on simultaneity at private charge points.*

## Grids

`just grids` exports the six low-voltage grids of
[SimBench](https://simbench.de/en/) (Meinecke et al., Energies 13(12):3290, 2020) as SimBench's tables and as
pandapower's file, writes their studies with `gridplan new` and answers them with invented growth. Both
exports give each grid the same verdict:

| Grid | Homes | Solar systems | Cables filled in |
|---|---|---|---|
| rural1 | 13 | 4 | 13 |
| rural2 | 99 | 8 | 95 |
| rural3 | 118 | 17 | 127 |
| semiurb4 | 41 | 1 | 42 |
| semiurb5 | 104 | 9 | 109 |
| urban6 | 111 | 5 | 57 |

Each is also answered with the same three rules: a second cable, a transformer one size up, and both. In rural2 and rural3,
where a limit breaks, the rule lays one cable; in the four that hold, it says that none is needed.

This shows that exported grids are read and solved. It says nothing about the answers being right.

## The calculation

- Voltage and loading of a street with one cable and one load agree with the formula within 0.1 %.*
- Judging only the worst moments gives the same broken limits as calculating all 864, for the demonstration
  with every fix, a ring with one-phase homes, and a street with solar systems and fixed loads.*
- Twenty seeds give the demonstration the same year or say "close".*
- The module in the report judges every future of the demonstration, with every fix, as the program does, bit
  for bit.*

## Not checked

- No answer has been compared with the measured voltage or loading of a real street.
- No planner has used gridplan for a decision.
- Solar output and the phases of heat pumps are gridplan's own assumptions.
