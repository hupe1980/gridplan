# gridplan

Until which year does a street's low-voltage grid hold as heat pumps, electric cars and solar arrive, what
breaks first, and which fix is the cheapest that lasts?

```console
$ brew install hupe1980/tap/gridplan       # or: cargo install gridplan --locked
$ gridplan demo                            # an invented street, its answer and its report
$ gridplan new street.json                 # a study for your own grid, open where you decide
$ gridplan new *.json --like street.toml   # studies that follow the first one
$ gridplan check street.toml               # what was read, and what looks wrong
$ gridplan report street.toml              # the answer as one HTML file that calculates again
$ gridplan area .                          # every street in the folder: which first, what to build by when
```

A grid is a file that pandapower writes, a folder of SimBench's tables or gridflow's JSON. A study is a TOML
file with the grid, the years, the share of broken futures you accept, how heat pumps, cars
and solar spread, and what could be built. Growth and costs need a source; without one the study is refused.

The report works offline and opens no connection. It contains the grid unless it is written with
`--result-only`. Its text is German.

gridplan is for planning only: it reads files and switches nothing. The calculation is the crate
`gridplan-core`, the power flow is [gridflow](https://crates.io/crates/gridflow). The
[documentation](https://hupe1980.github.io/gridplan/docs/) explains every field, what is assumed, and how it
was checked.

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
