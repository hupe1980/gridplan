+++
title = "How it calculates"
description = "How gridplan draws futures, picks the moments to calculate, judges a year, settles the verdict and picks a fix, and what it assumes."
weight = 9
[extra]
group = "Understand"
+++

## A future

In a future, every home draws once when its heat pump, car and solar system arrive, how large they are and
which phase they use. A device that has arrived stays: what is there in 2030 is still there in 2035. Devices
you list as known are in every future; the others arrive in homes drawn at random until all homes together
reach the share you state.

The draw depends only on the home, the future's number and the seed. Another fix, another year or another
computer changes none of it, so two fixes are compared on the same futures.

## The days

Each year is examined on five cold working days and one clear summer day, in steps of ten minutes: 864
moments. Ten minutes is the interval over which EN 50160 assesses voltage. A linear model, the derivatives of
the power flow, predicts which moments have the lowest voltage, the highest voltage and the highest loading.
Those are calculated in full, three-phase and unbalanced, by [gridflow](https://hupe1980.github.io/gridflow/).
The linear model only chooses: every number you see comes from the full power flow. That matters, because
linear and full models give materially different limits (de Carvalho et al., arXiv 2605.07989, 2026).

## What breaks

A future breaks in a year if, in one moment,

- the voltage at a low-voltage node leaves the band of the study,
- a cable or the transformer carries more than the study allows: its rating, unless
  [`[loading]`](@/docs/study.md#loading) allows more, or
- the power flow has no solution.

One moment is a strict test: equipment stands short overloads, and EN 50160 allows exceptions. Allowing the
demonstration's transformer 120 % keeps 2035 at 146 instead of 151 broken futures of 500, because there the
voltage breaks first; but "Zweites Kabel" then holds until 2040 instead of 2035. The moments are chosen by
loading relative to each limit, so a stated limit is screened as it is judged.

Medium voltage moves the band more than anything else. The demonstration's grid file feeds at 1.01. With
[`[medium_voltage]`](@/docs/study.md#medium-voltage) at 0.99 on the cold days and 1.03 on the clear day, it
holds only until 2026 instead of 2030; at 1.03 on every day, until 2035, but close.

On the demonstration the cold evening decides, so a cap on solar feed-in changes nothing there. Where the
clear day decides, it does. With the band ending at 104 % instead of 110 %, the demonstration breaks in 2030
from solar systems at noon. [`[feed_in]`](@/docs/study.md#feed-in) at 50 % of the rated power lowers 2035
from 68 % to 46 % of futures, and the longest stretch above the band from 7 h 10 min to 50 min.
[`[reactive]`](@/docs/study.md#reactive-power) with cos φ(P) at cos φ 0.9 does more: the street then holds until
2030, but close; 2035 breaks in 385 of 1,000 futures, and the cold evening decides again. Q(U), the factory
setting, ending at the same cos φ, changes no year's count: it starts at 1.03 of the rated voltage and draws a
quarter of what it can at 1.04, so it only shortens the longest stretch above the band, to 6 h 30 min.

## How long it lasts

A planner judges ten minutes differently from a whole evening. For the first year that does not hold,
gridplan takes up to 20 broken futures, those with the lowest numbers, and calculates all 864 moments of each
in full. The answer then says how long a limit stays broken without a break, in the middle future and at
most, and in how many of them the voltage passes EN 50160's weekly test: 95 % of the 10-minute values within
0.90 to 1.10 of the rated voltage, all of them within 0.85 to 1.10 (EN 50160:2010 §4.2.2.2). The test uses
the norm's band, not the one of your study. The five cold working days stand for a winter week and the clear
day for a summer week; a week without its weekend is the stricter test. The 20 are drawn like any other
futures, so the answer also gives the share of all broken futures that would pass, at 95 % (Clopper and
Pearson 1934): 20 of 20 is 83 to 100 %, not certainty.

```console
$ gridplan demo
…
How long: 10 min at a time in the middle of 20 broken futures, 30 min at most, at every step; all 20 pass EN 50160's weekly test, so 83 to 100 % of all broken futures would.
```

The demonstration's street breaks the strict test in 2035, but briefly, and its voltage stays within what
the norm allows. That is a reason to ask whether control under § 14a EnWG bridges the years until building,
not a reason to stop planning. `gridplan future STUDY N` gives the same for one future, year by year.
Reporting persistence beside probability follows recent work on operating envelopes (Quessongo et al., arXiv
2610.42014, 2026).

## Cars that follow the price

With a [tariff](@/docs/study.md#tariff), a share of the cars waits for a cheap window. Homes that each
minimise their cost can load a transformer more than uncoordinated charging does, and a time-variable grid fee
moves the peak into its window rather than lowering it (Hein et al., arXiv 2610.05916, 2026). Where prices
respond to charging, the rebound mostly disappears unless adoption runs ahead locally (Hirth, arXiv
2610.34133, 2026). A wide `spread` stands for that.

The demonstration with half its cars waiting for 22:00:

| The demonstration | Without | With the tariff |
|---|---|---|
| Futures that break in 2035 | 151 of 500 | 232 of 500 |
| What breaks first | too low voltage at node 124, around 18:20 | overload of transformer 20, around 22:00 |
| Cable and transformer hold until | 2045 | 2040 |

Add the `[tariff]` of the [study page](@/docs/study.md#tariff) to `musterstrasse/study.toml` and run it again.

## A neutral that rises

With [`[earthing]`](@/docs/study.md#four-wire) the street is four-wire. A one-phase car or heat pump then
lifts the neutral at its home, and a voltage is the difference between phase and neutral. The demonstration
with a neutral as large as a phase and 10 Ω at every home:

| The demonstration | Three-wire | Four-wire |
|---|---|---|
| Futures that break in 2035 | 151 of 500 | 131 of 500 |
| A limit broken at a time, longest | 30 min | 40 min |
| Holds until | 2030 | 2030 |
| The neutral against earth, future 3 in 2040 | not seen | 6.3 V at most |

Earthing every home through 10 Ω lets part of the current return through the earth, so fewer futures break.
Through 100 Ω, 316 of 1,000 break in 2035, more than three-wire; with a neutral half as large as a phase as
well, 2026 is already close (105 of 1,000) and 2030 breaks. Earthing the transformer through 2 Ω instead of
solidly moves 2035 from 131 to 139 of 500; earth of 1,000 Ω·m instead of 100 changes nothing visible on
cables this short. The earthing is a figure to ask for, not to guess.

## The verdict

After 100, 200, 500 and 1,000 futures gridplan looks whether the share of broken ones is clearly below or
above what you accept, and stops when it is. Each look may err in at most 5 % ÷ 8 of cases in each
direction (Bonferroni over four looks and two directions), so looking early does not weaken the statement.
If 1,000 futures cannot tell, the answer says "close". The range beside a count is the exact 95 % interval of
Clopper and Pearson (1934).

## Second cables by a rule

With `second_cable = 0.65`, gridplan looks at the first 100 futures of the street with the rest of the fix,
such as the larger transformer, in the last year in which a feeder breaks a limit. The feeder in which a
limit breaks in most of them gets a cable, then the next one, until at most half of the share you accept
breaks a limit in other feeders. A cable ends at the first node that is at least 65 % of the way to the
farthest home of its feeder. Then the street with these cables is judged on all futures like any other fix.
Whether the cables are enough is an answer, not a premise.

A share of half to two thirds follows Arnold, *Planungsgrundsätze für Niederspannungsnetze* (2019); the
choice of feeders is gridplan's own.

## Turning phases

A car on one phase, a small heat pump on one phase, an appliance: which phase each uses is drawn, so in a
future one phase of a feeder can carry much more than the others. That lowers the voltage of that phase
first and lets the neutral carry the difference. An operator can turn a house connection at its fuse box by
one or two positions of the phase sequence (L1→L2→L3→L1), so that what fed L1 feeds L2; the sequence stays, so
three-phase motors keep their direction. That costs a visit, not a trench.

With `balance_phases = true`, in every year examined and every future, gridplan takes each feeder's
three-phase connections, largest unbalance first, and gives each the turn that leaves the feeder's phases most
even so far, judged on the cold days' mean demand and the clear day's mean feed-in. One-phase connections keep
the phase of the grid file and count in the balance. The calculation then runs as for every fix, on the same
futures. The work names the connections turned: the mean over the first 100 futures of the last year, rounded
up, priced at `phase_turn`.

This assumes the operator knows every home's devices when it turns, as smart meters will tell it; in reality
a connection is turned once, with less knowledge, so this is the most a one-time turn can do. Devices that switch
a home's phase from moment to moment reach more: in a thesis on a 91-home feeder, five of them raised the
median solar hosting capacity from 61 % to 83 % of full adoption (Cleenwerck, arXiv 2612.05641, 2026). They are
not modelled.

| The demonstration | As it is | Phases turned |
|---|---|---|
| Futures that break in 2030 | 31 of 500 | 10 of 1,000 |
| Futures that break in 2035 | 151 of 500 | 129 of 1,000 |
| Futures that break in 2040 | 410 of 500 | 608 of 1,000 |
| House connections turned | – | 32 |

Turning alone does not move the year: in 2035, 13 % of futures still break against the 10 % the demonstration
accepts. It does more than § 14a control (122 of 500 in 2035) and builds nothing. Add
`[[fix]]` with `balance_phases = true` to `musterstrasse/study.toml` and run it again.

## The cheapest fix

The cheapest fix is the one with the lowest cost, stated or from your rates, that holds to the last year
with a settled verdict. Control under § 14a EnWG is never among them: it does not end the duty to reinforce
(BNetzA BK6-22-300, Anlage 1, Ziffer 6). If the street holds to the last year without a fix, none is named.

Where no fix holds to the last year, the answer names the one with a cost that holds longest, and longer than
the street without a fix; of two that hold as long, the cheaper. It says until when: the street then needs
more later, and an area counts that fix rather than nothing.

## A connection request

A [request](@/docs/study.md#connection-requests) is a three-phase connection added at its node to the street of
its year. Futures are drawn from their seeds, so future 7 is the same with and without it: it fits when none of
the first 200 futures breaks a limit with it that the future holds without it. That is stricter than the
street's own verdict, which accepts a share of broken futures, and it never contradicts it. If it does not fit,
the most that fits is found by halving between nothing and the power asked, eight times, and rounded down to
0.5 kW. A load drawing its full power at every step is the strictest reading; a heat pump or a charging point
that is controlled fits more. The hours a limit breaks come from every step of the six days of the first 20
futures, with the request at full power and without it: what it adds.

## What it assumes

Every report lists all assumptions. These matter most:

| Assumption | Source |
|---|---|
| A household uses 0.08 to 0.22 kW at all times, 0.05 to 0.25 kW more in the evening, and now and then an appliance of 2 to 4.6 kW on one phase | fitted to [measured houses](@/docs/checks.md#homes) |
| A heat pump draws 2 to 4 kW and runs 70 to 100 % of a cold day, none in summer; its heating element of 3 to 6 kW runs up to 5 % of the time. Every second one up to 4.6 kW uses one phase | fitted to the same houses; the phases are gridplan's own |
| A car charges with 11 kW as soon as it comes home, one in four with 3.7 kW on one phase | VDE FNN and BDEW, simultaneity at private charge points |
| A solar system has 5 to 12 kW and reaches 85 % of it on the clear day, all at once; no storage | gridplan's own |
| Households and heat pumps have cos φ 0.97, cars and solar systems 1 | gridplan's own |
| A regulated transformer has nine positions of 2.5 % | TU Clausthal, project e-home; Arnold 2019 |
| Where the grid file gives no zero-sequence impedance, unbalanced current returns through a neutral of the size you state, not through the earth | IEC 60909-2 |
| Without `[medium_voltage]`, medium voltage stays at the grid file's source voltage at every moment | gridplan's own; [state it](@/docs/study.md#medium-voltage) |
| Without `[earthing]`, grids are three-wire: the neutral is in the zero-sequence impedance, and its own voltage is zero | the grid formats read; [not checked](@/docs/checks.md#not-checked) |
| With `[earthing]`, the street is four-wire, TN-C-S: a neutral in every cable from Carson's equations over earth of 100 Ω·m unless stated, earthed at the transformer (solidly unless stated) and at every home, not at cabinets. Voltages are judged against it, as EN 50160 does | IEC 60364-1; Carson 1926 |
| A car that waits for a tariff starts when its window opens; heat pumps do not follow it | Hein et al. 2026; gridplan's own |
| Without `[feed_in]`, solar systems feed in all they make beyond the home's own use. With it, new systems are capped at their connection, for good or for the stated years after they arrive; those in the grid file or a home today are not | § 9 EEG 2027, cap at the grid connection point; [state it](@/docs/study.md#feed-in) |
| Without `[reactive]`, solar systems draw no reactive power. With it, new systems follow Q(U) by the mean voltage of their connection's phases while they make power, each connection's as one inverter, or cos φ(P) from what they make after a cap | VDE-AR-N 4105:2026-03 §5.7.2.4; [state it](@/docs/study.md#reactive-power) |

Two limits of the heat pump figures: the measured ones use water of 10 to 12 °C, and one that uses outside
air draws more for the same heat. The winters measured were mild. If you plan for air-source heat pumps in
older houses, state a larger range with `growth.heat_pump.kw`.

## The same result everywhere

The same grid, study and version give the same result, to the last bit, with any number of threads, on any
processor and in the browser. Tests hold it there: a fingerprint of the demonstration's findings is pinned and
checked on Linux and macOS, and the browser module must agree with the program on all 7,500 judgements of the
demonstration.
