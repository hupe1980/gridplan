+++
title = "How it calculates"
description = "Futures, days, power flows and the verdict, and every assumption with its source."
weight = 9
[extra]
group = "Understand"
+++

## A future

Every home draws once when its heat pump, car and solar system arrive, how large they are and which phase
they use. What is there in 2030 is still there in 2035. Devices you know are in every future; the others
arrive so that all homes together have the share you state.

The draw belongs to the home and the seed. Another fix, another year or another computer changes none of
them, so two fixes are compared on the same futures.

## The days

Each year is examined on five cold working days and one clear summer day, in steps of ten minutes, the
interval EN 50160 uses: 864 moments. Derivatives of the power flow predict which moments are the worst.
Those are calculated in full, three-phase and unbalanced, by
[gridflow](https://hupe1980.github.io/gridflow/).

## What breaks

A future breaks in a year if in one moment

- the voltage at a low-voltage node leaves the band of the study,
- a cable or the transformer carries more than its rating, or
- the power flow has no solution.

Equipment stands short overloads, and EN 50160 allows exceptions. One moment is a strict test.

## The verdict

After 100, 200, 500 and 1,000 futures gridplan looks whether the share of broken ones is clearly below or
above what you accept, and stops when it is. Each look may be wrong in at most 5 % ÷ 8 of cases, so
looking early does not weaken the statement. If 1,000 futures cannot tell, the answer says "close". The
range beside a count is the exact 95 % interval of Clopper and Pearson (1934).

## Second cables by a rule

With `second_cable = 0.65`, gridplan looks at the last year of the first 100 futures of the street with the rest of the
fix, such as the larger transformer. The feeder in which a limit breaks in most of them gets a cable, then the next one,
until at most half of the share you accept breaks a limit in other feeders. A cable ends at the first node that is at
least 65 % of the way to the farthest home of its feeder. Then the street with these cables is judged on all futures like
any other fix. Whether the cables are enough is an answer, not a premise.

A share of half to two thirds follows Arnold, *Planungsgrundsätze für Niederspannungsnetze* (2019); the choice of
feeders is gridplan's own.

## The cheapest fix

The cheapest fix is the one with the lowest cost, stated or from your rates, that holds to the last year, if its verdict is
settled. Control under § 14a is never among them.

## What it assumes

Every report lists all assumptions. These matter most:

| Assumption | Source |
|---|---|
| A household uses 0.08 to 0.22 kW at all times, a little more in the evening, and now and then an appliance of 2 to 4.6 kW on one phase | fitted to [measured houses](@/docs/checks.md#homes) |
| A heat pump draws 2 to 4 kW and runs 70 to 100 % of a cold day; a heating element of 3 to 6 kW runs up to 5 % of the time. Every second small one uses one phase | fitted to the same houses; the phases are gridplan's own |
| A car charges with 11 kW as soon as it comes home, one in four with 3.7 kW on one phase | VDE FNN and BDEW, simultaneity at private charge points |
| A solar system has 5 to 12 kW and reaches 85 % of it on the clear day, all at once | gridplan's own |
| A regulated transformer has nine positions of 2.5 % | TU Clausthal, project e-home; Arnold 2019 |
| A neutral you state returns all unbalanced current | IEC 60909-2 |

Two limits of the heat pump figures: the measured ones use water of 10 to 12 °C, and one that uses outside
air draws more for the same heat. The winters measured were mild. If you plan for air-source heat pumps in
older houses, state a larger range with `growth.heat_pump.kw`.

## The same result everywhere

The same grid, study and version give the same result, to the last bit, with any number of threads, on
any processor and in the browser. Tests hold it there: a fingerprint of the demonstration's findings is
pinned and checked on Linux and macOS, and the browser module must agree with the program on all 7,500
judgements of the demonstration.
