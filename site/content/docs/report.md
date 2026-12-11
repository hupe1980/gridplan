+++
title = "The report"
description = "How to read the report, change an assumption in it, and send it on without giving the grid away."
weight = 5
[extra]
group = "Use"
+++

`gridplan report study.toml` writes `study.html` beside the study. It is one file for any browser from
2024 on and needs no server and no network. Its text is German.

## The answer

{{ <shot name="report" live="demo.html" loading="eager" alt="The answer: the street holds until 2030 without a fix. Below it sliders for the share of homes with a heat pump, a car and solar, and for the accepted share of futures." caption="The sentence, and the assumptions it depends on most." /> }}

The sentence says until when the street holds and which fix is the cheapest that lasts. Move a slider and
the page draws new futures and answers again, in a few seconds. It shows what differs from the file.
*So steht es in der Studiendatei* gives the lines to copy into the study.

If the study holds a [decision](@/docs/study.md#the-decision), it stands below the sentence with its reason, and
with what it does not achieve. It is held against the futures you see, so a slider shows whether it would still
be right with more cars.

## The comparison

{{ <shot name="compare" live="demo.html#compare-title" alt="A table with a row per fix and a column per year. Each cell has 100 dots: filled ones hold, rings break a limit." caption="A row per fix, a column per year, a dot per future." /> }}

A filled dot holds, a ring breaks a limit. The same future is at the same place in every cell, so you see
which ones a fix saves. The page shows the first 100; the counts are of all that were drawn.

## Why

{{ <shot name="why" live="demo.html#why-title" alt="Two plots: the lowest voltage and the highest loading of every future against their limits." caption="How far every future is from the limits." /> }}

## One future

{{ <shot name="future" live="demo.html#future-title" alt="One future in words, and the voltage along the street at its worst moment, drawn over the resistance of the cables." caption="One future, and the voltage along the street at its worst moment." /> }}

Select a dot or type a number. The horizontal axis is the distance from the substation. If the
grid does not say how long every line is, it is the resistance of the cable instead.

## What it rests on

The last part lists what looked odd in the grid, every figure of the study and every assumption of the
model with its source, the seed and the versions. A cost shows how it comes about: metres times rate, and the
transformer.

## Sending it on

A report contains the grid and says so at the top. Opening it sends nothing anywhere: its content security
policy forbids every connection. `--result-only` leaves the grid and the sliders out.

gridplan replaces an older report, never another file.
