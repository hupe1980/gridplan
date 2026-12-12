+++
title = "The study file"
description = "Every field of a study: years, limits, homes, growth, fixes, prices and the decision, and what is refused."
weight = 3
[extra]
group = "Use"
+++

A study is a TOML file. Together with the grid it holds everything an answer depends on. This one is
the demonstration's:

```toml
# Musterstraße: an invented street. Change a figure and run it again.
name = "Musterstraße"
grid = "street.json"
years = [2026, 2030, 2035, 2040, 2045]

# One future in ten may break a limit. Your decision: there is no official figure.
accept = 0.10
seed = 1

# Relative to the rated voltage, at every home and cabinet.
[voltage]
min = 0.90
max = 1.10

# Every load of the grid is one home. The last house of the first feeder has six flats.
[homes]
count = { 2124 = 6 }

# The share of homes with a device. Replace these with your regional scenario.
[growth.heat_pump]
share = { 2026 = 0.10, 2030 = 0.30, 2045 = 0.80 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

[growth.car]
share = { 2026 = 0.10, 2030 = 0.35, 2045 = 0.90 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

[growth.solar]
share = { 2026 = 0.12, 2030 = 0.22, 2045 = 0.45 }
source = "erfunden, nur zur Vorführung"
date = "2026-12"

# What is built costs your rates, laid and fitted. These are rates for 2030; replace them with yours.
[prices]
cable_m = 150                   # euros per metre of second cable: 25 for the cable, 125 for the trench
transformer = { 400 = 30000 }   # euros by size in kVA, 10000 of them for fitting it; add your sizes
regulated = 7500                # what a regulated transformer costs more
source = "Agora Energiewende, Kosteneffizienter Ausbau des Verteilnetzes, Tabelle 4"
date = "2026-10"

# What could be done. Every fix is judged on the same futures, and these rules fit any street:
# a second cable beside every feeder that breaks, over 65 % of the way to its last house, and a
# transformer one size up in your price list. Name a node or a size instead if you know better:
# second_cable_to = 116, transformer_kva = 400.
[[fix]]
name = "Zweites Kabel"
second_cable = 0.65

[[fix]]
name = "Regelbarer Trafo"
transformer_steps = 1
regulated_voltage = 1.02

[[fix]]
name = "Kabel und Trafo"
second_cable = 0.65
transformer_steps = 1

[[fix]]
name = "Steuerung nach § 14a"
limit_14a = true

# What you decided, and why. Everybody who opens the street then sees it:
# [decision]
# fix = "Kabel und Trafo"
# year = 2033                   # in service from
# reason = "Der Trafo wird ohnehin erneuert"
# by = "Netzplanung"            # a person or a team
# date = "2026-12"
```

## Fields

| Field | Meaning |
|---|---|
| `name` | What you call the street; the report's title. Optional |
| `grid` | The grid, relative to the study: a file of pandapower or gridflow, or a folder of SimBench's tables |
| `like` | A study in the same folder. `years`, `accept`, `seed`, `voltage`, `prices` and the growth of each device come from it unless stated here. [Many streets](@/docs/area.md) |
| `years` | The years examined, rising, at most 12 |
| `accept` | The share of futures that may break a limit, above 0 and up to 0.5. Your decision: no official figure exists |
| `seed` | Where the random draws start. Optional, 1 |
| `voltage.min`, `voltage.max` | The band at every low-voltage node, relative to the rated voltage. Leave room for what medium voltage uses up |
| `cable.neutral` | The neutral's cross-section relative to a phase, 0.2 to 1.5. Needed if cables have no zero-sequence values, with `source` and `date` |
| `homes.count` | Homes behind a load, by load id. Every other load is one home |
| `homes.fixed` | Loads that are no homes and generators that are no solar systems. They keep the power of the grid file at all times |
| `homes.known` | Homes that have a `heat_pump`, `car` or `solar` system today, as lists of load ids. An id stands there once for every such home behind it |
| `growth.heat_pump`, `.car`, `.solar` | How a device spreads, see below |
| `fix` | What could be done, up to eight times |
| `prices` | What cable and transformers cost, see below. Optional |
| `decision` | What you decided to do, see below. Optional |

### Growth

| Field | Meaning |
|---|---|
| `share` | The share of all homes that have the device in stated years, 0 to 1. It rises evenly between them and is constant outside. A device that plays no part has a share of 0 |
| `source`, `date` | Where the figures come from, and the month they were published |
| `kw` | Smallest and largest rated power, such as `[2.0, 4.0]`, in place of the built-in range. For a heat pump: the compressor without its heating element. Optional |

Growth figures are yours to find. If your operator files a network expansion plan under § 14d EnWG, its
regional scenario is a place to look.

### Fixes

A fix is one measure or several together, judged on the same futures as the street as it is.

| Field | Meaning |
|---|---|
| `name` | What you call it |
| `second_cable` | A second cable like the existing one beside every feeder that breaks, over this share of the way from the substation to its farthest home, 0.1 to 1 |
| `transformer_steps` | A transformer so many sizes larger, 1 to 5, by the sizes in your [prices](#prices) |
| `second_cable_to` | A second cable to this node, if you know better than the rule |
| `transformer_kva` | A transformer of this size, if you know better |
| `regulated_voltage` | A transformer that holds this voltage at the substation, such as 1.02 |
| `limit_14a` | Chargers and heat pumps are held at what § 14a EnWG guarantees them. A bridge: the duty to reinforce stays |
| `cost` | `{ eur, source, date }`, such as an offer. It counts in place of the prices |

The first two are rules: they fit any street, so streets that [follow](@/docs/area.md) this one have them too. Half to two
thirds of a feeder are usual for a second cable. The answer names the nodes, the metres and the size a rule came to, and
[how gridplan chooses the feeders](@/docs/model.md#second-cables-by-a-rule). To keep exactly these whatever you
change later, state them as node and size.

A fix without a cost is judged, but never called the cheapest. One that does nothing in a street stays in the
comparison with the reason.

### Prices

gridplan multiplies what a fix builds by your rates. It knows the quantities: the metres of second cable from
the grid, and the size of the transformer from the fix.

| Field | Meaning |
|---|---|
| `cable_m` | Euros for a metre of second cable, laid |
| `transformer` | Euros for a transformer, fitted, by its size in kVA: `{ 400 = 30000, 630 = 37000 }`. List all sizes you use; `transformer_steps` counts along them |
| `regulated` | What a regulated transformer costs more than another one of its size |
| `source`, `date` | Where the rates come from, and their month |

If a figure is missing, the cost is unknown and the answer names the figure: the rate, or the length of the
cable if the grid does not say it. No rate of a similar size is used instead.

### The decision

| Field | Meaning |
|---|---|
| `fix` | The name of one of the fixes |
| `year` | The year from which it is in service |
| `reason` | Why this one |
| `by` | Who decided, a person or a team |
| `date` | The month of the decision |

All five are needed. The decision stands in every report. It says so if the street breaks before that year, if it
does not hold to the last year even then, or if the fix is a bridge only. The decision belongs to one street and
is not taken over with `like`.

§ 14d (4) EnWG asks operators for the state of each measure: whether an investment was decided, when, and
when it is carried out. `year`, `date` and `reason` are kept for that.

## What is refused

All problems are listed at once, each with its field and what would be right. An unknown field is an
error, so a typing mistake never becomes a silent default. The program then ends with code 2.
