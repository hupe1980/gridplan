+++
title = "The report"
description = "How to read the report, change an assumption in it, and send it on without giving the grid away."
weight = 5
[extra]
search = "Read and share a grid planning report"
group = "Use"
+++

`gridplan report study.toml` writes `study.html` beside the study. It is one file for any browser from
2024 on and needs no server and no network. Its text is German. A bar at the top leads to every section,
*Antwort*, *Was wäre, wenn*, *Maßnahmen*, *Warum*, *Eine Zukunft* and *Grundlagen*, and stays in reach while
you read.

## The answer

{{ <shot name="report" live="demo.html" loading="eager" alt="The answer: the street holds until 2030 without a fix. Below it sliders for the share of homes with a heat pump, a car and solar, for what new solar systems feed in and their cos φ, and for the accepted share of futures." caption="The sentence, and the assumptions it depends on most." /> }}

The sentence says until when the street holds and which fix is the cheapest that lasts, or, if none does, which
lasts longest. Below it: until when it would hold if 5, 10 or 20 % of the futures were accepted, since no
official figure exists; and for the first year that breaks: how long a limit stays broken at a time, and whether
the voltage passes the weekly test of EN 50160. Both are worked out step by step for up to 20 broken futures,
and estimated from them for all.

The sliders under *Was wäre, wenn* change the share of homes with each device in the last year, the share of
cars that wait for a cheap tariff window if the study states one, what new solar systems feed in at most, the
characteristic of their reactive power and its cos φ, and the accepted share of futures. Move one, and the page calculates again in the browser, in a
few seconds; the old answer stays dimmed until then. *Andere Zukünfte ziehen* draws other futures with the
next seed. The page shows what differs from the file, and the count of the year that matters against the
file's. *So steht es in der Studiendatei* gives the lines to copy into the study; *Wie in der Datei* goes back.

If the study holds a [decision](@/docs/study.md#the-decision), it stands below the sentence with its reason, the
month by which work has to begin if the study states [lead times](@/docs/study.md#lead-times), and what it does
not achieve. It is held against the futures you see, so a slider shows whether it would still be right with more
cars.

## The comparison

{{ <shot name="compare" live="demo.html#compare-title" alt="A table with a row per fix and a column per year. Each cell has 100 dots: filled ones hold, rings break a limit." caption="A row per fix, a column per year, a dot per future." /> }}

A filled dot holds, a ring breaks a limit. The same future is at the same place in every cell, so you see
which ones a fix saves. The page shows the first 100; the counts are of all that were drawn.

## Why

{{ <shot name="why" live="demo.html#why-title" alt="Three plots: the lowest voltage, the highest loading and the highest voltage of every future against their limits." caption="How far every future is from the limits." /> }}

For the selected cell: how many futures break, the range in which the true share lies, and the worst moment of
every future against each limit.

## One future

{{ <shot name="future" live="demo.html#future-title" alt="One future in words, and the voltage along the street at its worst moment, drawn over the resistance of the cables." caption="One future, and the voltage along the street at its worst moment." /> }}

Select a dot, type a number, or take *Die schlechteste*; a click between dots keeps the future and changes only
the cell. The worst place is ringed and named. The horizontal axis is the distance from the substation. If the
grid does not say how long every line is, it is the resistance of the cable instead.

## What it rests on

The last part lists what looked odd in the grid, every figure of the study and every assumption of the
model with its source, the seed and the versions. A cost shows how it comes about: metres times rate, and the
transformer. *Zum Nachrechnen* gives the [peaks and their simultaneity](@/docs/model.md#peaks-and-simultaneity) and the
fixed loads, *Alle Zahlen* every count by fix and year.

## Sending it on

A report contains the grid and says so at the top. Opening it sends nothing anywhere: its content security
policy forbids every connection. `--result-only` leaves the grid, the names of its elements and the sliders out.

gridplan replaces an older report, never another file. A report written by `gridplan area --reports` links
back to the area.
