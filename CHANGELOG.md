# Changelog

## [0.2.0] - 2026-12-12

Grids as they are exported, and the same result to the last bit everywhere.

- A grid is the JSON `pandapower.to_json` writes, a folder of SimBench's CSV tables or gridflow's JSON, in
  `gridplan new`, a study's `grid`, `gridplan area` and `gridpland`. No Python step. `gridplan check` names
  the format. What an export holds that cannot be represented is refused by table, row and field, in English
  and German; a changed table is a changed grid.
- What an import fills in where an export leaves a value open is named with every answer, one hint for each
  kind: a vector group (Dyn5), the short-circuit power upstream, zero-sequence values.
- Results are the same to the last bit on every processor and in the browser. A test pins the
  demonstration's findings; clippy refuses the platform's elementary functions.
- gridflow 0.13; the unmaintained `paste` is gone.
- `gridplan_core::import` reads exports. Changed: `gridplan::files::grid` returns a `GridFile`, and
  `files::open` also returns the format.
- `gridplan check` counts "1 transformer".
- `just grids` answers the six SimBench grids from both exports.

## [0.1.1] - 2026-12-12

- Install with `brew install hupe1980/tap/gridplan` or `cargo install gridplan --locked`; each release carries binaries
  for macOS on Apple silicon and Linux.
- `gridplan-events` and `gridplan-service` are on crates.io; a tag publishes every crate in `crates/`.
- Crates link the repository, the documentation site and, for `gridplan-core`, docs.rs.
- The documentation site is published to GitHub Pages by `pages.yml`.
- Help and doc comments corrected where they no longer matched the code.

## [0.1.0] - 2026-12-11

The first version that answers.

- **One street:** `demo`, `new`, `check`, `run`, `report` and `future`. The answer is the year until which the street
  holds, what breaks first, where and when, drawn until the verdict is settled or said to be close.
- **Fixes on the same futures:** second cable, larger or regulated transformer, and § 14a EnWG control as a bridge;
  each with its cost, and the cheapest that lasts. `second_cable` and `transformer_steps` are rules that fit any street.
- **The report:** one offline HTML file that calculates again in the browser; `--result-only` leaves the grid out.
- **Your own grid:** solar systems, known devices, blocks of flats, fixed loads and the neutral can be stated;
  implausible figures are named with every answer.
- **Homes as measured:** household and heat pump peaks fitted to the 34 houses of WPuQ.
- **Many streets:** `like`, `gridplan new --like` and `gridplan area`: the order in which streets break, and what has to
  be built by period, at your `[prices]`. Answers are kept and calculated again only when their inputs change.
- **Decisions:** `[decision]` records fix, year, reason, who and when.
- **The service `gridpland`:** desk, REST, CloudEvents, read-only MCP tools, probes and metrics; search, filters and
  decisions for many streets at once.
- **Languages:** German in the report, area and desk; English on the command line; both in JSON.
- **Crates:** `gridplan-core` (the calculation, also for WebAssembly), `gridplan-events` and `gridplan-service`; only
  `gridplan` and `gridplan-core` are on crates.io. Power flows by gridflow 0.10.

## [0.0.1] - 2026-12-10

The workspace, its CI and the release workflow. Reserves the crate name; no code yet.
