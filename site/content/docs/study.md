+++
title = "The study file"
description = "Every field of a gridplan study: years, limits, homes, growth, caps, fixes, prices, lead times, connection requests and the decision, with ranges and defaults."
weight = 3
[extra]
search = "Study file: growth, limits, fixes and costs"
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

# How many months before a part is in service the work on it has to begin: planning, permits, delivery
# and building. Replace these with your own.
[lead_time]
cable = 18
transformer = 24
source = "erfunden, nur zur Vorführung"
date = "2026-12"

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
| `name` | What you call the street, up to 60 characters; the report's title. Optional |
| `grid` | The grid, relative to the study: a file of pandapower or gridflow, or a folder of SimBench's tables |
| `like` | A study in the same folder. `years`, `accept`, `seed`, `voltage`, `medium_voltage`, `loading`, `tariff`, `feed_in`, `peak_shaving`, `reactive`, `prices`, `lead_time`, the growth of each device and the fixes that are [rules](#fixes) come from it unless stated here. [Many streets](@/docs/area.md) |
| `years` | The years examined, rising, each once, 1 to 12 |
| `accept` | The share of futures that may break a limit, above 0 and up to 0.5. Your decision: no official figure exists |
| `seed` | Where the random draws start. Optional, 1 |
| `voltage.min`, `voltage.max` | The band at every low-voltage node, relative to the rated voltage: `min` from 0.5 to below 1, `max` above 1 up to 1.5. EN 50160 sets 0.90 to 1.10 for 10-minute means; without `medium_voltage`, leave room in it for what medium voltage uses up |
| `medium_voltage` | Medium voltage by season, see below. Optional, the grid file's source voltage |
| `loading` | The highest loading of transformers and cables, see below. Optional, 100 % of the rating |
| `cable.neutral` | The neutral's cross-section relative to a phase, 0.2 to 1.5. Needed if cables have no zero-sequence values, or with `earthing`; with `source` and `date` |
| `earthing` | The street four-wire, see below. Optional |
| `homes.count` | Homes behind a load, by load id, at least 1. Every other load is one home |
| `homes.fixed` | Loads that are no homes and generators that are no solar systems. They keep the power of the grid file at all times, and the answer lists them with it |
| `homes.known` | Homes that have a `heat_pump`, `car` or `solar` system today, as lists of load ids. An id stands there once for every such home behind it |
| `growth.heat_pump`, `.car`, `.solar` | How a device spreads, see below |
| `tariff` | Cars that wait for a cheap window, see below. Optional |
| `feed_in` | A cap on what new solar systems feed in, see below. Optional, no cap |
| `peak_shaving` | The most a solar system counts with in planning, see below. Optional, all it makes |
| `reactive` | The reactive power new solar systems draw, Q(U) or cos φ(P), see below. Optional, none |
| `fix` | What could be done, up to eight times |
| `prices` | What cable and transformers cost, see below. Optional |
| `lead_time` | How long before service work has to begin, see below. Optional |
| `decision` | What you decided to do, see below. Optional |

### Growth

| Field | Meaning |
|---|---|
| `share` | The share of all homes that have the device in stated years, 0 to 1, at least one year. It changes evenly between them, is constant outside, and never falls: a device does not leave a home. A device that plays no part has a share of 0 |
| `source`, `date` | Where the figures come from, and the month they were published |
| `kw` | Smallest and largest rated power, such as `[2.0, 4.0]`, up to 100 kW, in place of the built-in range. For a heat pump: the compressor without its heating element. Optional |

Growth figures are yours to find. If your operator files a network expansion plan under § 14d EnWG, its
regional scenario is a place to look.

### Medium voltage

The voltage band of a low-voltage node is what is left after medium voltage. Medium voltage is not constant: on
a cold evening the whole region draws and it sinks, on a sunny noon solar systems feed it and it rises. Without
this section, the grid file's source voltage holds at every moment, and the answer says so.

```toml
[medium_voltage]
winter = 1.00        # on the cold days, relative to the rated medium voltage
summer = 1.03        # on the clear day
source = "control centre, 2025 measurements at the substation"
date = "2026-12"
```

| Field | Meaning |
|---|---|
| `winter`, `summer` | Medium voltage where it feeds the street, relative to its rated voltage, 0.9 to 1.1 |
| `source`, `date` | Where the figures come from, and their month |

It sets the grid's source voltage at every moment of its season, in the screening as in the power flow. A
regulated transformer still regulates against it. It is taken over with `like`.
[What it does to the demonstration](@/docs/model.md#what-breaks)

### Loading

Without it, a transformer or cable breaks a limit when one 10-minute mean exceeds its rating. A transformer
stands more than that for hours, more so on a cold day (cyclic loading, IEC 60076-7), and many operators allow
it. State what yours allows:

```toml
[loading]
transformer = 1.2    # 120 % of the rating for ten minutes
cable = 1.0
source = "planning guideline 2026"
date = "2026-12"
```

| Field | Meaning |
|---|---|
| `transformer`, `cable` | The highest loading relative to the rating, 0.5 to 2 |
| `source`, `date` | Where the limits come from, and their month |

The limits hold on every day examined, cold or clear; state the one that holds when the street is loaded most.
They are taken over with `like`. [What they do to the demonstration](@/docs/model.md#what-breaks)

### Feed-in

Without it, a solar system sends into the street all it makes beyond the home's own use, and the answer
says so among its assumptions. § 9 EEG 2027 (BGBl. 2026 I Nr. 426) caps new rooftop systems at 50 % of their
rated power: below 20 kW only without direct marketing, and until their smart meter is installed and the
operator's control test has passed; from 20 to under 100 kW for good.
State the cap, and how long it lasts:

```toml
[feed_in]
solar = 0.5          # a 10 kW system sends at most 5 kW into the street
years = 2            # until its smart meter is installed and tested
source = "EEG 2027"
date = "2027-01"
```

| Field | Meaning |
|---|---|
| `solar` | What a new system may feed in at its connection, relative to its rated power, 0 to 1 |
| `years` | For how many years after it arrives a system stays capped, 1 to 50; without it, for good |
| `source`, `date` | Where the cap comes from, and its month |

The cap holds at the connection, after the home's own use, as the EEG sets it at the grid connection point;
what lies above it is not generated. It applies to systems that arrive in the years examined. Those in the
grid file or in a home today, and those whose cap has ended, feed in all they make. The homes gridplan draws
have 5 to 12 kW, so the EEG's cap ends for them; how many years that takes depends on the operator's smart
meter rollout, and is yours to state. Systems of up to 7 kW need no smart meter (§ 29 MsbG), so some keep the
cap: state the years for the larger ones, or no years where few get a meter. Systems that are there by the first
year examined count as arriving in it. The report has a slider for the cap, also when the study states none; it
keeps the study's `years`, and without them the cap lasts for good. It is taken over with `like`.

### Peak shaving

An operator need not build a grid for the last kilowatt of solar. From 1 January 2027 it must plan with peak
shaving: per plant and year, up to 3 % of the energy may be left out (§ 11 (2) EnWG, BGBl. 2026 I Nr. 425). For
solar the VDE FNN note *Spitzenkappung* (February 2017, table 1) turns that into a figure to plan with: 70 % of the
module power, on every voltage level and for new and existing systems.

```toml
[peak_shaving]
solar = 0.7
source = "VDE FNN, Hinweis Spitzenkappung, Tabelle 1"
date = "2017-02"
```

| Field | Meaning |
|---|---|
| `solar` | The most a solar system counts with, relative to its module power, above 0 and up to 1 |
| `source`, `date` | Where the figure comes from, and its month |

It applies to every solar system, those of the grid file included, at the system itself. A cap from `[feed_in]`
holds at the connection, after the home's own use. With both, the smaller counts, never their product: a system
that is capped already loses less energy to shaving. The figure is a permission to plan so; it presumes that the
operator can see and control the systems. Without the section, solar systems count with all they make, up to 85 % of
their power, and the answer says so. It is taken over with `like`.
[What it does to the demonstration](@/docs/model.md#what-breaks)

### Reactive power

A solar inverter that draws reactive power while it feeds in lowers the voltage it raises. VDE-AR-N 4105:2026-03
§5.7.2.4 gives two characteristics. New systems leave the factory with Q(U); the operator may ask for cos φ(P)
instead. Without this section, solar systems draw none, and the answer says so among its assumptions. State it:

```toml
[reactive]
curve = "q_u"        # q_u from the voltage, cos_phi_p from what the system makes
solar = 0.9          # cos φ at rated power: 0.95 up to 4.6 kVA, 0.9 above
source = "VDE-AR-N 4105:2026-03"
date = "2026-03"
```

| Field | Meaning |
|---|---|
| `curve` | `q_u` or `cos_phi_p` |
| `solar` | cos φ of a new system at rated power, under-excited, 0.8 to 1: the end of either characteristic |
| `source`, `date` | Where the characteristic comes from, such as the operator's technical connection rules, and its month |

**Q(U)** follows the voltage at the connection, the mean of its phases. It draws nothing from 0.97 to 1.03 of
the rated voltage, then more in a straight line up to the reactive power of `solar` at rated power from 1.07 on.
Below 0.97 it gives reactive power instead. A system acts on it only while it makes power, so the cold evenings
are not touched. Each connection's new systems are calculated as one inverter of their summed rated power.

**cos φ(P)** follows what the system makes. It draws nothing up to half the rated power; above that, cos φ falls
in a straight line to `solar` at rated power. What it makes counts after a cap from `[feed_in]`.

Q(U) does nothing in the dead band, and little just above it: at 104 % it draws a quarter of what it can. On a
street whose band ends there it barely helps, while cos φ(P) draws at every sunny hour
([what the demonstration shows](@/docs/model.md#what-breaks)). Either applies to systems that arrive in the
years examined; those in the grid file or in a home today draw none. The report lets you choose the
characteristic and set its cos φ, also when the study states none. It is taken over with `like`.

### Tariff

Without it, every car charges as soon as it comes home, and the evening's arrivals spread the peak. With a
dynamic tariff or a time-variable grid fee (§ 14a EnWG, module 3), many cars wait for the cheap hours and start
together. That is a scenario to compare, not a forecast:

```toml
[tariff]
share = 0.5          # of cars, waiting for the window
from = "22:00"       # when it opens; it closes at 06:00
spread = 0           # minutes over which their starts spread
source = "Szenario Netzentgelt Modul 3"
date = "2026-12"
```

| Field | Meaning |
|---|---|
| `share` | The share of cars, 0 to 1, that wait for the window. Which ones is drawn for each home |
| `from` | When the window opens, `HH:MM` on a 10-minute step. It closes at 06:00; a car that comes home within it starts at once |
| `spread` | Minutes, 0 to 480, over which the starts of waiting cars spread. 0 is one price that everybody sees; a wider spread stands for prices that respond to charging |
| `source`, `date` | Where the scenario comes from, and its month |

Heat pumps keep their pattern. Which cars wait is drawn apart from everything else, so a study without a tariff
gives the futures it gave before. [What it does to the demonstration](@/docs/model.md#cars-that-follow-the-price)

### Four-wire

Without it, a grid is read as its file gives it: phases against earth, the neutral folded into the cables'
zero-sequence impedance, its own voltage zero. With it, gridplan builds the street four-wire, TN-C-S, through
gridflow:

```toml
[cable]
neutral = 1.0        # the neutral relative to a phase: 1.0 for NAYY 4x150
source = "cable register"
date = "2026-12"

[earthing]
customer_ohm = 10    # earthing resistance at every home
transformer_ohm = 2  # at the transformer's star point; without it, solid
earth_ohm_m = 100    # resistivity of the earth; without it, 100
source = "foundation earth electrodes"
date = "2026-12"
```

| Field | Meaning |
|---|---|
| `customer_ohm` | The earthing resistance at every home in Ω, 0 to 1000. A foundation earth electrode has a few to some tens of ohms; ask whoever measures them |
| `transformer_ohm` | The earthing resistance at the transformer's star point in Ω, 0 to 100. Optional: solid without it, and the answer says so. The operator measures it |
| `earth_ohm_m` | The resistivity of the earth in Ω·m, 1 to 10,000: about 100 for loam, 1,000 for dry sand. Optional: 100 without it, and the answer says so |
| `source`, `date` | Where the figures come from, and their month |

Every low-voltage cable then carries a neutral of the size `cable.neutral` states. Its impedances follow from the
cable's positive sequence by Carson's equations over earth of `earth_ohm_m`; zero-sequence values of the grid file
are not used. The neutral is earthed at the transformer through `transformer_ohm`, whose low-voltage winding needs
an earthed star point (Dyn5 has one), and through `customer_ohm` at every home; cabinets are not earthed. A voltage is judged
between phase and neutral, and `gridplan future` and the report say how far the neutral rises against earth.

### Fixes

A fix is one measure or several together, judged on the same futures as the street as it is.

| Field | Meaning |
|---|---|
| `name` | What you call it, unique, up to 60 characters |
| `second_cable` | A second cable like the existing one beside every feeder that breaks, over this share of the way from the substation to its farthest home, 0.1 to 1 |
| `transformer_steps` | A transformer so many sizes larger, 1 to 5, by the sizes in your [prices](#prices) |
| `second_cable_to` | A second cable to this node, if you know better than the rule |
| `transformer_kva` | A transformer of this size, if you know better |
| `regulated_voltage` | A transformer that holds this voltage at the substation, relative to the rated one, 0.9 to 1.1, such as 1.02 |
| `balance_phases` | House connections are turned onto other phases once, in the first year that breaks, as few as it takes. [How](@/docs/model.md#turning-phases) |
| `limit_14a` | Chargers and heat pumps are held at what § 14a EnWG guarantees them, 4.2 kW (BNetzA BK6-22-300). A bridge: the duty to reinforce stays |
| `cost` | `{ eur, source, date }`, such as an offer. It counts in place of the prices |

`second_cable`, `transformer_steps` and `balance_phases` are rules: they fit any street, so streets that [follow](@/docs/area.md) this one have them too.
Half to two thirds of a feeder are usual for a second cable. The answer names the nodes, the metres and the size a
rule came to, and [how gridplan chooses the feeders](@/docs/model.md#second-cables-by-a-rule). To keep exactly these
whatever you change later, state them as node and size. A fix that names a node, a size or a cost belongs to its
street and is not taken over. A fix states the cable as a rule or as a node, the transformer in steps or in kVA,
not both.

A fix without a cost is judged, but never called the cheapest. One that does nothing in a street stays in the
comparison with the reason.

### Prices

gridplan multiplies what a fix builds by your rates. It knows the quantities: the metres of second cable from
the grid, the size of the transformer from the fix, and the house connections a fix turns from the futures.

| Field | Meaning |
|---|---|
| `cable_m` | Euros for a metre of second cable, laid |
| `transformer` | Euros for a transformer, fitted, by its size in kVA: `{ 400 = 30000, 630 = 37000 }`. List all sizes you use; `transformer_steps` counts along them |
| `regulated` | What a regulated transformer costs more than another one of its size |
| `phase_turn` | Euros for turning one house connection onto other phases: an electrician's visit, no trench |
| `source`, `date` | Where the rates come from, and their month |

Each rate is optional, but the section states at least one. If a figure is missing, the cost is unknown and
the answer names the figure: the rate, or the length of the cable if the grid does not say it. No rate of a similar size is used instead.

### Lead times

Months between the start of work and the day a part is in service: planning, permits, delivery and building
together.

| Field | Meaning |
|---|---|
| `cable` | Months for a second cable, 0 to 240 |
| `transformer` | Months for a transformer, regulated or not |
| `phase_turn` | Months for turning house connections |
| `source`, `date` | Where the figures come from, such as your framework contract, and their month |

A fix takes as long as its slowest part, and service begins in January: a cable of 18 and a transformer of 30
months, in service from 2033, start by July 2030. If one part has no lead time, the start is unknown and the
answer names the missing figure. gridplan ships no lead times: they differ by supplier, contract and road.

### Connection requests

```toml
[[request]]
name = "Wallbox Birkenweg 4"
node = 124
kw = 22
kind = "load"
year = 2030
```

| Field | Meaning |
|---|---|
| `name` | What you call it, up to 60 characters, unique in the study |
| `node` | The low-voltage node it connects to |
| `kw` | Its power in kW, above 0 and at most 10 000: drawn, or fed in at its peak. Optional: without it, the answer is how much fits |
| `kind` | `load` draws its power at every step, the strictest reading of a connection power; `solar` feeds in on the clear day like the systems of the grid file |
| `year` | The year from which it is connected, one of the years examined |

Up to eight requests. Each is answered alone, in its year, on the first 500 futures. It **fits** if the street with
it breaks a limit in no more of them than `accept`. Where the street breaks too often without it already, no load
fits; solar still does if it breaks no limit further, so it is not refused for a winter evening's low voltage. A
[decided](#the-decision) fix that is in service by then counts.

If it does not fit, the answer names

- the most that does, in steps of 0.5 kW,
- the fixes of the study with which it fits, from which year, and what they cost,
- how many hours of the six days examined it adds in which a limit breaks at full power, the middle and the longest
  over 20 futures. That is what a flexible connection agreement would limit, which an operator has to offer before it
  refuses (§ 17 (2) S. 2 and (2b) EnWG, BGBl. 2026 I Nr. 425, from 1 January 2027).

Leave `kw` out to ask how much fits. Requests do not change the verdict of the street and are not taken over with
`like`. [How it is judged](@/docs/model.md#a-connection-request)

### The decision

| Field | Meaning |
|---|---|
| `fix` | The name of one of the fixes |
| `year` | The year from which it is in service, 2000 to 2100 |
| `reason` | Why this one, up to 300 characters |
| `by` | Who decided, a person or a team, up to 60 characters |
| `date` | The month of the decision |

All five are needed. The decision stands in every report. It says so if the street breaks before that year, if it
does not hold to the last year even then, if the fix is a bridge only, or if it does nothing in that street. The decision belongs to one street and
is not taken over with `like`.

§ 14d (4) EnWG asks operators for the state of each measure: whether an investment was decided, when, and
when it is carried out. `year`, `date` and `reason` are kept for that.

## What is refused

All problems are listed at once, each with its field and what would be right. An unknown field is an
error, so a typing mistake never becomes a silent default. The program then ends with code 2.
