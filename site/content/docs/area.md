+++
title = "Many streets"
description = "Apply one set of assumptions to every grid in a folder, and see which street breaks first and what has to be built by when."
weight = 4
[extra]
group = "Use"
+++

{{ <shot name="area" live="area/area.html" loading="eager" alt="The page of an area with twelve invented streets. The headline says how many still hold in 2026 and in 2045. Below it the years with a dot for every street, and a table of the streets in the order in which they break." caption="Twelve invented streets, the most urgent first." /> }}

## One study, every grid

Put the grids in one folder and fill in the study of one street. Then let the others follow it:

```console
$ gridplan new grids/*.json --like grids/kirchweg.toml
```

Every grid gets a short study that names the one it follows:

```toml
name = "Ahornweg"
grid = "ahornweg.json"
like = "kirchweg.toml"
```

Years, accepted share, seed, limits, growth, [prices](@/docs/study.md#prices) and fixes are now stated once. Change them
in `kirchweg.toml`, and every street follows. If one street is different, state the figure in its own study, such as no
heat pumps where district heating comes: it counts there, and only there. A street that follows another cannot be
followed itself. Known devices and blocks of flats are yours to add.

### Fixes that fit every street

State fixes as [rules](@/docs/study.md#fixes), and every street is compared with them, each with its own cable and its own
size:

```toml
[[fix]]
name = "Cable and transformer"
second_cable = 0.65      # beside every feeder that breaks, over 65 % of the way
transformer_steps = 1    # one size up in your price list
```

A fix that names a node, a size or a cost belongs to its street and is not followed. A fix in a street's own study
counts in place of a followed one of the same name. If a rule does nothing in a street, such as a cable where no feeder
breaks, its row says why.

A decision names its fix. If you rename or remove a fix that streets have decided for, each of them is listed with
that reason until you decide again.

## Answer the folder

```console
$ gridplan area grids --reports
```

This writes `area.html`, `area.csv` and, with `--reports`, the report of every street. A hundred streets with
two fixes each take about four minutes on 14 cores.

Answers are kept in the folder `.gridplan`, and a street is calculated again only if its grid, gridplan or
something the calculation depends on has changed. Another name, source, price or decision is put into the
answers and reports at once. Ten thousand known answers are put in order in about two seconds. You can delete
`.gridplan` at any time.

## How to read it

- **The order** is the year in which a street first breaks, then the share of futures that break in it.
- **The cost of a year** is the sum of the measures for the streets that break for the first time in it: the
  one you decided, otherwise the cheapest that lasts. Measures without a known cost and streets without a
  known solution are counted beside the sum, never left out silently.
- **Streets with other assumptions** are named. Comparing a street judged with 30 % heat pumps to one
  with 60 % says little.
- **A refused street** is listed with its reason. It does not stop the others.

## What has to be built

The table *Was muss gebaut werden?* adds up the same measures by period: transformers by size, metres of
second cable, and what both cost. A period ends with a year you examine. A decided measure counts in the
period of its `year`, any other in the one in which its street first breaks. With `years = [2030, 2035, 2045]`
you get the periods many published network expansion plans use: until 2030, 2031 to 2035, 2036 to 2045.

Transformers and lines are listed apart, as in the tables of such plans: level 6, between medium and low voltage,
and level 7, low voltage. This is not a plan under § 14d EnWG, but its quantities for low voltage can go into one.
What is missing from the sums stands beside them: cables of unknown length, measures of unknown cost, and
streets without a known solution.

`area.csv` has a row per street and semicolons between the columns, as a German spreadsheet expects.

The page contains no grid, only answers. The reports it links to do contain theirs, unless written with
`gridplan report --result-only`.

## What it leaves out

Every street is judged alone, with the substation voltage its study states. What the streets do together to
the medium voltage is not calculated. The costs follow your studies; nothing is added for planning,
price increases, house connections, the renewal of old assets or work done at the same time.
