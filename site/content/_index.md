+++
title = "gridplan"
template = "index.html"

[[extra.faq]]
ask = "Who is it for?"
answer = "Planners at distribution system operators, municipal utilities and engineering consultancies who have to say which streets need a stronger cable or transformer, and when. The reports and the desk are in German, the command line is in English, and this documentation is in English and German."

[[extra.faq]]
ask = "Why does gridplan answer with a year?"
answer = "Because a planner decides when to build. Devices arrive over time, so a probability for one fixed state of the street leaves open what to do. gridplan examines each year of your study and names the last one in which no more futures break a limit than you accept."

[[extra.faq]]
ask = "How is this different from a worst-case calculation or a simultaneity factor?"
answer = "A worst case assumes that everything runs at once, at the worst place and on the worst phase, and builds too much. gridplan draws which home gets which device, on which phase and when it runs, and calculates the grid for each draw. The result is a count: in how many possible futures a limit breaks. In other words, a probabilistic (Monte Carlo) hosting capacity analysis with three-phase, unbalanced power flows."

[[extra.faq]]
ask = "Which grid data does it need?"
answer = "The low-voltage grid behind one substation: nodes, cables with resistance, reactance and rating, the transformer, and a load for every connection. gridplan reads pandapower's JSON, SimBench's CSV tables and gridflow's JSON without Python, and so any grid that pandapower can import. What an export leaves open, such as the vector group, is filled in and named with the answer. If the zero-sequence values are missing, as in most exports, you state the size of the neutral instead."

[[extra.faq]]
ask = "Does my grid leave my computer?"
answer = "No. The command line opens no connection, and the browser forbids the report to open one. The optional service, gridpland, listens on your machine only until you decide otherwise, and calls nobody. A report contains the grid so that it can calculate again; if it must not be passed on, write it with gridplan report --result-only."

[[extra.faq]]
ask = "Can I rely on the result?"
answer = "It is a planning aid with stated assumptions. Voltages agree with a hand calculation, home loads with measurements of 34 houses, and charging peaks with the study of VDE FNN and BDEW. No answer has been compared with the measured voltage of a real street. Every report lists what it assumes and where that comes from."

[[extra.faq]]
ask = "What about control under § 14a EnWG?"
answer = "You can compare it as a fix. gridplan then holds chargers and heat pumps at the power the Bundesnetzagentur's ruling BK6-22-300 guarantees them, 4.2 kW, and shows how many years that buys. It is marked as a bridge and never named the cheapest fix, because the duty to reinforce the grid stays."

[[extra.faq]]
ask = "Can it plan all streets of a grid operator?"
answer = "Yes, a folder at a time. You state the assumptions once and every street follows them. gridplan area says which street breaks first, how many hold in each year, and what has to be built by when: transformers, metres of cable and euros. A hundred streets with two fixes each take about four minutes on 14 cores, so ten thousand take about seven hours, once. After that only the streets whose grid or calculation changed are calculated again."

[[extra.faq]]
ask = "Can it answer a connection request?"
answer = "Yes: a load or solar system of some kW at a node from a year. It fits if it breaks no limit that would hold without it; otherwise the answer gives the most that fits and how long a flexible connection under § 17 (2b) EnWG would limit it."

[[extra.faq]]
ask = "What does it cost?"
answer = "Nothing. gridplan is open source under MIT or Apache-2.0."
+++

{{ <shot name="report" live="demo.html" loading="eager" alt="The report of an invented street: the answer in one sentence, sliders for the share of homes with a heat pump, a car and solar, and a table of four fixes over five years in which every dot is one possible future." caption="The report is one HTML file, in German. Move a slider and it calculates again in your browser." /> }}

<section class="three">

## One question, three answers

<div>

### Until when?

> Holds until 2030.

The last year in which no more futures break a limit than you accept. If more draws could change it, the answer says that it is close.

</div><div>

### What breaks first?

> Too low voltage at node 124, on a cold day around 18:20.

The limit, the place, the season and the time of day. Open any future and see the voltage along the street at its worst moment.

</div><div>

### What helps?

> Cable and transformer, 400 kVA: until 2045 for € 78,000.

Second cables, larger or regulated transformers, turned phases and control under § 14a, judged on the same futures. An expensive fix that does not help is shown as such.

</div>
</section>

<section>

## How it works

1. **You state what is likely.** The grid, the share of homes with a heat pump, a car or solar in each year, the limits, and what could be built. Growth and costs need a source.
2. **gridplan draws futures.** Which home gets which device, how large, on which phase, and when it runs. Known devices and existing solar systems are in all of them.
3. **Each future is calculated.** Five cold working days and one clear summer day in steps of ten minutes, the interval EN 50160 assesses, with three-phase, unbalanced power flows.
4. **It counts until the answer is settled,** after 100, 200, 500 or 1,000 futures. Every fix is judged on the same ones.

[What is calculated and what is assumed](@/docs/model.md)

</section>

<section>

## Then all the others

{{ <shot name="area" live="area/area.html" alt="The page of an area with twelve invented streets. The headline says how many still hold in 2026 and in 2045. Below it the years with a dot for every street, and a table of the streets in the order in which they break." caption="Twelve invented streets, the most urgent first." /> }}

Write the assumptions once and gridplan answers a whole folder of grids. You see which street breaks
first, how many still hold in each year, and what has to be built in each period: transformers, metres of cable and
euros, at your own rates. All of it as a page and as a CSV table for your spreadsheet. [Many streets](@/docs/area.md)

If several people plan together, [gridpland](@/docs/service.md) keeps such a folder answered and shows it
in the browser. There you decide on a fix for a street, with the reason, and see which streets are still open.

{{ <shot name="desk" alt="The start page of gridpland with twelve invented streets: how many hold in which year, and what has to be built by period." caption="The service: how many streets hold, and what has to be built by when." /> }}

</section>

<section>

## Checked against measurements

| What | Against what | Result |
|---|---|---|
| Household peaks, groups of 1 to 30 | 34 measured houses (WPuQ) | 6 % below to 18 % above |
| Heat pump peaks, groups of 3 to 28 | the 20 coldest of 226 working days there | 7 to 19 % above |
| Charging peaks, 20 to 150 cars | the study of VDE FNN and BDEW | within 15 % |
| Voltage and loading | a calculation by hand | within 0.1 % |
| Reading real exports | the six low-voltage grids of SimBench, from pandapower's files and from SimBench's tables | the same answers |
| The same result everywhere | Linux, macOS and the browser | to the last bit |

[How each check is done, and what has not been checked](@/docs/checks.md)

</section>

<section>

## What it does not do

- It controls no device and monitors no grid.
- It does not search for the best fix. You state what could be built, as a rule for every street or for one, and what it
  costs.
- It covers low voltage. Each street is judged alone; medium voltage is an input, the voltage at the substation.

</section>
